//! Desktop sign-in through a loopback redirect (RFC 8252 section 7.3).
//!
//! [`sign_in`] binds `127.0.0.1` on the first free port of a fixed list,
//! opens the authorize URL in the system browser, waits for the browser to
//! be sent to `http://127.0.0.1:<port>/callback`, and finishes the sign-in
//! with [`NativeAuthClient::complete_login`].
//!
//! The ports are a fixed list because Auth0 doesn't accept a wildcard port
//! in Allowed Callback URLs, so every port in [`LoopbackConfig::ports`] must
//! be registered on the provider's native application.
//!
//! ```no_run
//! # async fn example() -> Result<(), auth_sdk::provider::AuthError> {
//! use auth_sdk::native::loopback::{LoopbackConfig, sign_in};
//! use auth_sdk::provider::ProviderConfig;
//!
//! let signed_in = sign_in(
//!     ProviderConfig {
//!         client_id: "public-client-id".to_string(),
//!         auth_url: String::new(),
//!         token_url: String::new(),
//!         // Replaced with the loopback address of the port that was free.
//!         redirect_url: String::new(),
//!         issuer_url: Some("https://example.us.auth0.com/".to_string()),
//!     },
//!     &LoopbackConfig::default(),
//! )
//! .await?;
//! println!("signed in as {}", signed_in.user.sub);
//! # Ok(())
//! # }
//! ```

use std::time::Duration;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::task::JoinSet;
use tokio::time::{Instant, sleep_until, timeout};

use super::{Ask, NativeAuthClient, SignedIn};
use crate::provider::{AuthError, ProviderConfig};
use crate::redirect::browser_logout_url;

/// The ports the listener tries, in order. Each must be an Allowed Callback
/// URL (`http://127.0.0.1:<port>/callback`) of the native application.
pub const DEFAULT_PORTS: [u16; 4] = [53682, 53683, 53684, 53685];

/// The path the provider redirects the browser to.
pub const CALLBACK_PATH: &str = "/callback";

/// The path the browser comes back to once it is signed out of the provider
/// ([`LoopbackConfig::sign_out_browser`]).
pub const SIGNED_IN_PATH: &str = "/signed-in";

/// How long a browser may take to come back from signing out of the
/// provider. The app is signed in either way.
const SIGN_OUT_TIMEOUT: Duration = Duration::from_secs(30);

/// How long [`sign_in`] waits for the browser by default.
pub const DEFAULT_TIMEOUT: Duration = Duration::from_mins(5);

/// How long one browser connection may take to send its request line, so a
/// connection that never sends (a browser's speculative preconnect) can't
/// hold anything up.
const REQUEST_TIMEOUT: Duration = Duration::from_secs(10);

/// The most of a request the listener reads; the request line is all it
/// needs.
const MAX_REQUEST_BYTES: usize = 16 * 1024;

const CLOSE_PAGE: &str = "<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\">\
<title>Signed in</title></head><body style=\"font-family: system-ui, sans-serif; \
text-align: center; margin-top: 4rem\"><h1>Sign-in received</h1>\
<p>You can close this tab and go back to the app.</p></body></html>";

/// How a desktop sign-in goes: what it asks for, and where the loopback
/// listener listens and for how long.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoopbackConfig {
    /// Ports to try in order; the first free one is used. Port `0` lets the
    /// OS choose, which only works with a provider that accepts any port.
    pub ports: Vec<u16>,
    /// How long to wait for the callback after opening the browser.
    pub timeout: Duration,
    /// What the sign-in asks the provider for.
    pub ask: Ask,
    /// Whether the browser is signed out of Auth0 as soon as the app has
    /// its tokens. Otherwise it stays signed in there after the app signs
    /// out, for whoever uses the browser next. The browser then ends up at
    /// `http://127.0.0.1:<port>/signed-in`, so that address must be an
    /// Allowed Logout URL for each port.
    pub sign_out_browser: bool,
}

impl Default for LoopbackConfig {
    fn default() -> Self {
        Self {
            ports: DEFAULT_PORTS.to_vec(),
            timeout: DEFAULT_TIMEOUT,
            ask: Ask::default(),
            sign_out_browser: false,
        }
    }
}

/// A listener on `127.0.0.1` waiting for one callback.
#[derive(Debug)]
pub struct Loopback {
    listener: TcpListener,
    port: u16,
}

impl Loopback {
    /// Bind `127.0.0.1` (never all interfaces) on the first port of `ports`
    /// that is free.
    ///
    /// # Errors
    ///
    /// [`AuthError::ConfigError`] for an empty list, and
    /// [`AuthError::LoopbackError`] when no port in it can be bound.
    pub async fn bind(ports: &[u16]) -> Result<Self, AuthError> {
        if ports.is_empty() {
            return Err(AuthError::ConfigError(
                "no loopback ports configured".to_string(),
            ));
        }
        let mut last_error = String::new();
        for &port in ports {
            match TcpListener::bind(("127.0.0.1", port)).await {
                Ok(listener) => {
                    let port = listener
                        .local_addr()
                        .map_err(|e| AuthError::LoopbackError(e.to_string()))?
                        .port();
                    return Ok(Self { listener, port });
                }
                Err(e) => {
                    tracing::debug!("loopback port {port} is taken: {e}");
                    last_error = format!("port {port}: {e}");
                }
            }
        }
        Err(AuthError::LoopbackError(format!(
            "no free port in {ports:?} ({last_error})"
        )))
    }

    /// The port this listener is on.
    #[must_use]
    pub fn port(&self) -> u16 {
        self.port
    }

    /// The redirect URI to sign in with: `http://127.0.0.1:<port>/callback`.
    #[must_use]
    pub fn redirect_url(&self) -> String {
        format!("http://127.0.0.1:{}{CALLBACK_PATH}", self.port)
    }

    /// Wait for one `GET /callback` and return its full URL.
    ///
    /// That request is answered with a short "you can close this tab" page;
    /// any other request gets a 404 and the listener keeps waiting. The
    /// listener closes when this returns.
    ///
    /// # Errors
    ///
    /// [`AuthError::SignInTimedOut`] when no callback arrives within
    /// `wait`, and [`AuthError::LoopbackError`] when accepting a connection
    /// fails.
    pub async fn wait_for_callback(self, wait: Duration) -> Result<String, AuthError> {
        let (target, mut stream) = self.wait_for(CALLBACK_PATH, wait).await?;
        reply(&mut stream, &response("200 OK", CLOSE_PAGE)).await;
        Ok(self.url(&target))
    }

    /// The address of `target`, a path here.
    fn url(&self, target: &str) -> String {
        format!("http://127.0.0.1:{}{target}", self.port)
    }

    /// Wait for one `GET` of `path`, and return its target and the
    /// connection to answer it on. Any other request gets a 404.
    async fn wait_for(
        &self,
        path: &'static str,
        wait: Duration,
    ) -> Result<(String, TcpStream), AuthError> {
        let deadline = Instant::now() + wait;
        let mut connections = JoinSet::new();
        loop {
            tokio::select! {
                accepted = self.listener.accept() => {
                    let (stream, _) =
                        accepted.map_err(|e| AuthError::LoopbackError(e.to_string()))?;
                    connections.spawn(receive(stream, path));
                }
                Some(answered) = connections.join_next(), if !connections.is_empty() => {
                    if let Ok(Some(received)) = answered {
                        return Ok(received);
                    }
                }
                () = sleep_until(deadline) => {
                    return Err(AuthError::SignInTimedOut(format!(
                        "no callback within {} seconds",
                        wait.as_secs()
                    )));
                }
            }
        }
    }

    /// Send the browser waiting on `stream` through `sign_out`, the
    /// provider's address that forgets it, and close it with the page that
    /// says to go back to the app.
    async fn sign_out(self, mut stream: TcpStream, sign_out: String) {
        reply(&mut stream, &redirect(&sign_out)).await;
        drop(stream);
        match self.wait_for(SIGNED_IN_PATH, SIGN_OUT_TIMEOUT).await {
            Ok((_, mut stream)) => reply(&mut stream, &response("200 OK", CLOSE_PAGE)).await,
            Err(e) => tracing::warn!("the browser never came back from signing out: {e}"),
        }
    }
}

/// Sign in on desktop: open the system browser and receive the callback on
/// a loopback port.
///
/// `config.redirect_url` is replaced with the loopback address of the port
/// that was free.
///
/// # Errors
///
/// Any error of [`Loopback::bind`], [`NativeAuthClient::new`],
/// [`Loopback::wait_for_callback`] or [`NativeAuthClient::complete_login`],
/// and [`AuthError::BrowserApiError`] when the system browser can't be
/// opened.
pub async fn sign_in(
    config: ProviderConfig,
    loopback: &LoopbackConfig,
) -> Result<SignedIn, AuthError> {
    sign_in_with(config, loopback, open_system_browser).await
}

/// [`sign_in`] with another way to open the authorize URL, for tests or an
/// app that wants to show the URL as well.
///
/// # Errors
///
/// As [`sign_in`], plus whatever `open` returns.
pub async fn sign_in_with(
    mut config: ProviderConfig,
    loopback: &LoopbackConfig,
    open: impl FnOnce(&str) -> Result<(), AuthError>,
) -> Result<SignedIn, AuthError> {
    let listener = Loopback::bind(&loopback.ports).await?;
    config.redirect_url = listener.redirect_url();
    let sign_out = match &config.issuer_url {
        Some(issuer) if loopback.sign_out_browser => Some(browser_logout_url(
            issuer,
            &config.client_id,
            &listener.url(SIGNED_IN_PATH),
        )?),
        _ => None,
    };
    let client = NativeAuthClient::new(config).await?;
    let request = client.begin_login_for(&loopback.ask);
    open(&request.authorize_url)?;
    let Some(sign_out) = sign_out else {
        let callback_url = listener.wait_for_callback(loopback.timeout).await?;
        return client.complete_login(request.pending, &callback_url).await;
    };
    let (target, stream) = listener.wait_for(CALLBACK_PATH, loopback.timeout).await?;
    // The code is used first, while the provider still knows the browser.
    // One that was refused is signed out too: it may be signed in there.
    let signed_in = client
        .complete_login(request.pending, &listener.url(&target))
        .await;
    tokio::spawn(listener.sign_out(stream, sign_out));
    signed_in
}

/// Open `url` in the system browser (never an embedded web view).
///
/// # Errors
///
/// [`AuthError::BrowserApiError`] when no browser can be opened, and for
/// anything but an `http` or `https` address.
pub fn open_system_browser(url: &str) -> Result<(), AuthError> {
    // Not `webbrowser`'s own `hardened` feature: it would also stop the
    // app's `mailto:` links.
    if !is_web_address(url) {
        let refused = "only http and https addresses open in the browser";
        return Err(AuthError::BrowserApiError(refused.to_string()));
    }
    webbrowser::open(url).map_err(|e| AuthError::BrowserApiError(e.to_string()))
}

fn is_web_address(url: &str) -> bool {
    oauth2::url::Url::parse(url).is_ok_and(|url| matches!(url.scheme(), "http" | "https"))
}

/// Read one request. Returns its target and the connection to answer it on
/// when it was a `GET` of `path`, and answers anything else with a 404.
async fn receive(mut stream: TcpStream, path: &str) -> Option<(String, TcpStream)> {
    let request_line = timeout(REQUEST_TIMEOUT, read_request_line(&mut stream))
        .await
        .ok()??;
    let Some(target) = target_of(&request_line, path) else {
        reply(&mut stream, &response("404 Not Found", "Not found")).await;
        return None;
    };
    Some((target, stream))
}

/// Send `response` and close the connection. The request is already
/// received; a browser that hung up early doesn't change that.
async fn reply(stream: &mut TcpStream, response: &str) {
    let _ = stream.write_all(response.as_bytes()).await;
    let _ = stream.shutdown().await;
}

/// Read until the end of the headers (or [`MAX_REQUEST_BYTES`]) and return
/// the request line.
async fn read_request_line(stream: &mut TcpStream) -> Option<String> {
    let mut buf = Vec::with_capacity(1024);
    let mut chunk = [0; 1024];
    while !buf.windows(4).any(|w| w == b"\r\n\r\n") && buf.len() < MAX_REQUEST_BYTES {
        let n = stream.read(&mut chunk).await.ok()?;
        if n == 0 {
            break;
        }
        buf.extend_from_slice(&chunk[..n]);
    }
    let text = String::from_utf8_lossy(&buf);
    text.lines().next().map(str::to_string)
}

/// The target of a request line that is a `GET` of `path`, with or without a
/// query, or `None` for anything else.
fn target_of(request_line: &str, path: &str) -> Option<String> {
    let mut parts = request_line.split_whitespace();
    let (method, target) = (parts.next()?, parts.next()?);
    let asked = target.split_once('?').map_or(target, |(path, _)| path);
    (method == "GET" && asked == path).then(|| target.to_string())
}

fn response(status: &str, body: &str) -> String {
    format!(
        "HTTP/1.1 {status}\r\n\
         content-type: text/html; charset=utf-8\r\n\
         content-length: {}\r\n\
         cache-control: no-store\r\n\
         referrer-policy: no-referrer\r\n\
         content-security-policy: default-src 'none'; style-src 'unsafe-inline'\r\n\
         connection: close\r\n\r\n{body}",
        body.len()
    )
}

/// Sends the browser on to `url`.
fn redirect(url: &str) -> String {
    format!(
        "HTTP/1.1 302 Found\r\n\
         location: {url}\r\n\
         content-length: 0\r\n\
         cache-control: no-store\r\n\
         referrer-policy: no-referrer\r\n\
         connection: close\r\n\r\n"
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::native::tests::{config, fake_provider};

    /// Send `request` to the listener and return the response.
    async fn send(port: u16, request: &str) -> String {
        let mut stream = TcpStream::connect(("127.0.0.1", port))
            .await
            .unwrap_or_else(|e| panic!("{e}"));
        stream
            .write_all(request.as_bytes())
            .await
            .unwrap_or_else(|e| panic!("{e}"));
        let mut response = String::new();
        stream
            .read_to_string(&mut response)
            .await
            .unwrap_or_else(|e| panic!("{e}"));
        response
    }

    fn get(path: &str) -> String {
        format!("GET {path} HTTP/1.1\r\nhost: 127.0.0.1\r\n\r\n")
    }

    async fn bind_any() -> Loopback {
        Loopback::bind(&[0])
            .await
            .unwrap_or_else(|e| panic!("bind failed: {e}"))
    }

    #[tokio::test]
    async fn binds_loopback_only_with_a_callback_redirect() {
        let loopback = bind_any().await;
        let addr = loopback
            .listener
            .local_addr()
            .unwrap_or_else(|e| panic!("{e}"));
        assert!(addr.ip().is_loopback());
        assert_eq!(addr.ip().to_string(), "127.0.0.1");
        assert_eq!(
            loopback.redirect_url(),
            format!("http://127.0.0.1:{}/callback", loopback.port())
        );
    }

    #[tokio::test]
    async fn falls_back_to_the_next_port_when_the_first_is_taken() {
        let taken = bind_any().await;
        let loopback = Loopback::bind(&[taken.port(), 0])
            .await
            .unwrap_or_else(|e| panic!("{e}"));
        assert_ne!(loopback.port(), taken.port());
    }

    #[tokio::test]
    async fn every_port_taken_is_an_error() {
        let first = bind_any().await;
        let second = bind_any().await;
        let result = Loopback::bind(&[first.port(), second.port()]).await;
        assert!(
            matches!(result, Err(AuthError::LoopbackError(ref m)) if m.contains("no free port")),
            "{result:?}"
        );
    }

    #[tokio::test]
    async fn an_empty_port_list_is_a_config_error() {
        let result = Loopback::bind(&[]).await;
        assert!(matches!(result, Err(AuthError::ConfigError(_))));
    }

    #[tokio::test]
    async fn returns_the_callback_url_and_says_to_close_the_tab() {
        let loopback = bind_any().await;
        let port = loopback.port();
        let waiting = tokio::spawn(loopback.wait_for_callback(Duration::from_secs(5)));
        let response = send(port, &get("/callback?code=c&state=s")).await;
        assert!(response.starts_with("HTTP/1.1 200 OK"), "{response}");
        assert!(response.contains("You can close this tab"));
        assert!(response.contains("cache-control: no-store"));
        let url = waiting
            .await
            .unwrap_or_else(|e| panic!("{e}"))
            .unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(
            url,
            format!("http://127.0.0.1:{port}/callback?code=c&state=s")
        );
    }

    #[tokio::test]
    async fn the_wrong_path_gets_404_and_it_keeps_waiting() {
        let loopback = bind_any().await;
        let port = loopback.port();
        let waiting = tokio::spawn(loopback.wait_for_callback(Duration::from_secs(5)));
        for request in [
            get("/favicon.ico"),
            get("/callbackx?code=c"),
            "POST /callback?code=c HTTP/1.1\r\n\r\n".to_string(),
        ] {
            let response = send(port, &request).await;
            assert!(
                response.starts_with("HTTP/1.1 404"),
                "{request}: {response}"
            );
        }
        assert!(!waiting.is_finished());
        send(port, &get("/callback?code=c&state=s")).await;
        let url = waiting
            .await
            .unwrap_or_else(|e| panic!("{e}"))
            .unwrap_or_else(|e| panic!("{e}"));
        assert!(url.ends_with("/callback?code=c&state=s"));
    }

    #[tokio::test]
    async fn a_silent_connection_does_not_block_the_callback() {
        let loopback = bind_any().await;
        let port = loopback.port();
        let waiting = tokio::spawn(loopback.wait_for_callback(Duration::from_secs(5)));
        // Like a browser's speculative preconnect: opens, never sends.
        let _silent = TcpStream::connect(("127.0.0.1", port))
            .await
            .unwrap_or_else(|e| panic!("{e}"));
        send(port, &get("/callback?code=c&state=s")).await;
        let result = timeout(Duration::from_secs(2), waiting).await;
        assert!(matches!(result, Ok(Ok(Ok(_)))), "{result:?}");
    }

    #[tokio::test]
    async fn no_callback_in_time_is_a_timeout() {
        let loopback = bind_any().await;
        let result = loopback.wait_for_callback(Duration::from_millis(50)).await;
        assert!(matches!(result, Err(AuthError::SignInTimedOut(_))));
    }

    #[tokio::test]
    async fn the_port_closes_after_the_callback() {
        let loopback = bind_any().await;
        let port = loopback.port();
        let waiting = tokio::spawn(loopback.wait_for_callback(Duration::from_secs(5)));
        send(port, &get("/callback?code=c&state=s")).await;
        let _ = waiting.await;
        assert!(TcpStream::connect(("127.0.0.1", port)).await.is_err());
    }

    #[test]
    fn only_a_get_of_the_callback_path_is_the_callback() {
        let callback_target = |line| target_of(line, CALLBACK_PATH);
        assert_eq!(
            callback_target("GET /callback?code=c HTTP/1.1").as_deref(),
            Some("/callback?code=c")
        );
        assert_eq!(
            callback_target("GET /callback HTTP/1.1").as_deref(),
            Some("/callback")
        );
        assert_eq!(callback_target("GET /callback/x HTTP/1.1"), None);
        assert_eq!(callback_target("HEAD /callback HTTP/1.1"), None);
        assert_eq!(callback_target("GET"), None);
        assert_eq!(callback_target(""), None);
    }

    /// The whole desktop flow against the fake provider, with a "browser"
    /// that follows the authorize URL's redirect straight back.
    async fn sign_in_against(
        token_status: u16,
        token_body: &'static str,
        state: Option<&'static str>,
    ) -> Result<SignedIn, AuthError> {
        let issuer = fake_provider(token_status, token_body).await;
        let loopback = LoopbackConfig {
            ports: vec![0],
            timeout: Duration::from_secs(5),
            ..LoopbackConfig::default()
        };
        sign_in_with(config(issuer), &loopback, |authorize_url| {
            let url = oauth2::url::Url::parse(authorize_url).map_err(|_| AuthError::ParseError)?;
            let param = |name: &str| {
                url.query_pairs()
                    .find(|(k, _)| k == name)
                    .map(|(_, v)| v.into_owned())
                    .unwrap_or_default()
            };
            let redirect = oauth2::url::Url::parse(&param("redirect_uri"))
                .map_err(|_| AuthError::ParseError)?;
            let port = redirect.port().unwrap_or_default();
            let state = state.map_or_else(|| param("state"), str::to_string);
            tokio::spawn(async move {
                send(port, &get(&format!("/callback?code=c&state={state}"))).await;
            });
            Ok(())
        })
        .await
    }

    #[tokio::test]
    async fn sign_in_reaches_the_token_exchange_with_the_callback() {
        let result = sign_in_against(
            200,
            r#"{"access_token":"at","token_type":"Bearer","expires_in":60}"#,
            None,
        )
        .await;
        // The fake provider issues no ID token, so getting this far means the
        // callback came back with the right state and the code was exchanged.
        assert!(
            matches!(result, Err(AuthError::IdTokenValidationFailed(ref m)) if m == "no ID token in the token response"),
            "{result:?}"
        );
    }

    #[tokio::test]
    async fn sign_in_rejects_a_forged_state() {
        let result = sign_in_against(500, "{}", Some("forged")).await;
        assert!(
            matches!(result, Err(AuthError::CsrfValidationFailed)),
            "{result:?}"
        );
    }

    #[tokio::test]
    async fn a_browser_that_cannot_open_fails_the_sign_in() {
        let issuer = fake_provider(200, "{}").await;
        let loopback = LoopbackConfig {
            ports: vec![0],
            timeout: Duration::from_secs(5),
            ..LoopbackConfig::default()
        };
        let result = sign_in_with(config(issuer), &loopback, |_| {
            Err(AuthError::BrowserApiError("no browser".to_string()))
        })
        .await;
        assert!(matches!(result, Err(AuthError::BrowserApiError(_))));
    }

    /// A sign-in that also signs the browser out: the browser waits while
    /// the code is used, goes through the provider's sign-out, and only then
    /// is told to go back to the app.
    #[tokio::test]
    async fn the_browser_is_signed_out_once_the_code_is_used() {
        let issuer = fake_provider(400, r#"{"error":"invalid_grant"}"#).await;
        let loopback = LoopbackConfig {
            ports: vec![0],
            timeout: Duration::from_secs(5),
            sign_out_browser: true,
            ..LoopbackConfig::default()
        };
        let (says, said) = tokio::sync::oneshot::channel();
        let result = sign_in_with(config(issuer.clone()), &loopback, |authorize_url| {
            let url = oauth2::url::Url::parse(authorize_url).map_err(|_| AuthError::ParseError)?;
            let param = |name: &str| {
                let mut pairs = url.query_pairs();
                let found = pairs.find(|(k, _)| k == name);
                found.map(|(_, v)| v.into_owned()).unwrap_or_default()
            };
            let redirect = oauth2::url::Url::parse(&param("redirect_uri"));
            let port = redirect.ok().and_then(|url| url.port()).unwrap_or_default();
            let callback = format!("/callback?code=c&state={}", param("state"));
            tokio::spawn(async move {
                let left = send(port, &get(&callback)).await;
                let elsewhere = send(port, &get(&callback)).await;
                let back = send(port, &get("/signed-in")).await;
                let _ = says.send((port, left, elsewhere, back));
            });
            Ok(())
        })
        .await;
        assert!(
            matches!(result, Err(AuthError::TokenRefused(_))),
            "{result:?}"
        );
        let (port, left, elsewhere, back) = said.await.unwrap_or_else(|e| panic!("{e}"));
        let sign_out = format!(
            "{issuer}v2/logout?client_id=native-client&returnTo=http%3A%2F%2F127.0.0.1%3A{port}%2Fsigned-in"
        );
        assert!(left.starts_with("HTTP/1.1 302"), "{left}");
        assert!(
            left.contains(&format!("\r\nlocation: {sign_out}\r\n")),
            "{left}"
        );
        assert!(elsewhere.starts_with("HTTP/1.1 404"), "{elsewhere}");
        assert!(back.contains("You can close this tab"), "{back}");
    }

    #[test]
    fn only_web_addresses_open_in_the_browser() {
        assert!(is_web_address("https://example.com/authorize"));
        assert!(is_web_address("http://127.0.0.1:1/authorize"));
        for url in [
            "file:///etc/hosts",
            "mailto:a@example.com",
            "vscode://x",
            "",
        ] {
            assert!(!is_web_address(url), "{url}");
            assert!(open_system_browser(url).is_err(), "{url}");
        }
    }
}
