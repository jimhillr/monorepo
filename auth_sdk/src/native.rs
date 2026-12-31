//! Sign-in for native apps (desktop and mobile), following RFC 8252: the
//! app opens the provider's authorize URL in the system browser and gets the
//! callback back through a redirect URI it owns.
//!
//! This module is the platform-free half: start a sign-in, then finish it
//! from the callback URL. On desktop, [`loopback`] does the rest: it opens
//! the system browser and receives the callback on `127.0.0.1`. On mobile
//! [`app_link`] does, with the app opening the browser and passing on the
//! addresses it is opened with (`docs/plans/2026-11-native-sign-in.md`).
//!
//! ```no_run
//! # async fn example() -> Result<(), auth_sdk::provider::AuthError> {
//! use auth_sdk::native::NativeAuthClient;
//! use auth_sdk::provider::ProviderConfig;
//!
//! let client = NativeAuthClient::new(ProviderConfig {
//!     client_id: "public-client-id".to_string(),
//!     auth_url: String::new(),
//!     token_url: String::new(),
//!     redirect_url: "http://127.0.0.1:53682/callback".to_string(),
//!     issuer_url: Some("https://example.us.auth0.com/".to_string()),
//! })
//! .await?;
//! let request = client.begin_login();
//! // Open request.authorize_url in the system browser, then wait for the
//! // callback URL the browser is sent to.
//! # let callback_url = String::new();
//! let signed_in = client.complete_login(request.pending, &callback_url).await?;
//! println!("signed in as {}", signed_in.user.sub);
//! # Ok(())
//! # }
//! ```

pub mod app_link;
#[cfg(not(any(target_os = "android", target_os = "ios")))]
pub mod loopback;

use crate::flow::{self, OidcClient};
pub use crate::flow::{Ask, PendingLogin, SignedIn, parse_callback};
use crate::provider::{AuthError, ProviderConfig};

/// An OIDC client for a native app's public client ID.
#[derive(Clone)]
pub struct NativeAuthClient {
    client: OidcClient,
    redirect_url: String,
}

/// A started sign-in.
#[derive(Debug)]
pub struct LoginRequest {
    /// Open this in the system browser (never an embedded web view, which
    /// RFC 8252 forbids because the app could read the user's password).
    pub authorize_url: String,
    /// Pass this to [`NativeAuthClient::complete_login`] with the callback.
    pub pending: PendingLogin,
}

impl NativeAuthClient {
    /// Discover the provider's endpoints from `config.issuer_url`.
    ///
    /// `config.redirect_url` is the app's own redirect URI, such as
    /// `http://127.0.0.1:<port>/callback` or a custom scheme, and must be an
    /// Allowed Callback URL of the provider's native application.
    ///
    /// # Errors
    ///
    /// [`AuthError::ConfigError`] without an issuer URL,
    /// [`AuthError::ParseError`] for an issuer or redirect URL that doesn't
    /// parse, [`AuthError::Unreachable`] with no connection, and [`AuthError::OidcDiscoveryFailed`] when discovery fails or
    /// the published issuer doesn't match exactly.
    pub async fn new(config: ProviderConfig) -> Result<Self, AuthError> {
        let client = flow::discover(&config).await?;
        Ok(Self {
            client,
            redirect_url: config.redirect_url,
        })
    }

    /// The redirect URI this client signs in with.
    #[must_use]
    pub fn redirect_url(&self) -> &str {
        &self.redirect_url
    }

    /// Start a sign-in with fresh PKCE, `state` and nonce values.
    #[must_use]
    pub fn begin_login(&self) -> LoginRequest {
        self.begin_login_for(&Ask::default())
    }

    /// [`NativeAuthClient::begin_login`], asking for `ask`.
    #[must_use]
    pub fn begin_login_for(&self, ask: &Ask) -> LoginRequest {
        let (url, pending) = flow::begin(&self.client, ask);
        LoginRequest {
            authorize_url: url.to_string(),
            pending,
        }
    }

    /// Finish a sign-in from the URL the provider redirected the browser to.
    ///
    /// Fails if the URL isn't this client's redirect URI, carries an
    /// `error`, has the wrong `state`, or the token response has no valid ID
    /// token for this sign-in's nonce.
    ///
    /// # Errors
    ///
    /// Any error of [`parse_callback`], [`AuthError::CsrfValidationFailed`],
    /// [`AuthError::TokenExchangeError`], [`AuthError::TokenRefused`],
    /// [`AuthError::Unreachable`], [`AuthError::HttpClientError`] or
    /// [`AuthError::IdTokenValidationFailed`].
    pub async fn complete_login(
        &self,
        pending: PendingLogin,
        callback_url: &str,
    ) -> Result<SignedIn, AuthError> {
        let (code, state) = parse_callback(&self.redirect_url, callback_url)?;
        flow::finish(&self.client, &code, &state, pending).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::id_token::tests::Signer;
    use std::collections::HashMap;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;

    const DISCOVERY: &str = "/.well-known/openid-configuration";
    const KEYS: &str = "/.well-known/jwks.json";
    const NONCE: &str = "this-sign-in";
    /// Stands for a 200 whose body is sent as `text/html`.
    const WEB_PAGE: u16 = 0;

    /// What the fake provider answers at one path: a status, and a body or,
    /// for a redirect, where to.
    type Routes = HashMap<&'static str, (u16, String)>;

    /// A fake OIDC provider on 127.0.0.1: discovery, an empty key set, and
    /// a token endpoint that answers with `token_body`.
    pub(crate) async fn fake_provider(token_status: u16, token_body: &'static str) -> String {
        fake_provider_with(|_, routes| {
            routes.insert("/oauth/token", (token_status, token_body.to_string()));
        })
        .await
    }

    /// The fake provider with its routes changed by `change`, which gets
    /// the issuer first.
    async fn fake_provider_with(change: impl FnOnce(&str, &mut Routes)) -> String {
        let listener = TcpListener::bind("127.0.0.1:0")
            .await
            .unwrap_or_else(|e| panic!("{e}"));
        let base = format!(
            "http://{}",
            listener.local_addr().unwrap_or_else(|e| panic!("{e}"))
        );
        let issuer = format!("{base}/");
        let discovery = serde_json::json!({
            "issuer": issuer,
            "authorization_endpoint": format!("{base}/authorize"),
            "token_endpoint": format!("{base}/oauth/token"),
            "jwks_uri": format!("{base}/.well-known/jwks.json"),
            "response_types_supported": ["code"],
            "subject_types_supported": ["public"],
            "id_token_signing_alg_values_supported": ["RS256"],
        })
        .to_string();
        let mut routes: Routes = HashMap::from([
            (DISCOVERY, (200, discovery)),
            (KEYS, (200, r#"{"keys":[]}"#.to_string())),
        ]);
        change(&issuer, &mut routes);
        tokio::spawn(async move {
            while let Ok((mut stream, _)) = listener.accept().await {
                let mut buf = vec![0; 16 * 1024];
                let n = stream.read(&mut buf).await.unwrap_or(0);
                let request = String::from_utf8_lossy(&buf[..n]);
                let path = request.split_whitespace().nth(1).unwrap_or("/");
                let (status, body) = routes.get(path).cloned().unwrap_or((404, "{}".to_string()));
                let location = if status == 302 { body.as_str() } else { "" };
                let (status, kind) = match status {
                    WEB_PAGE => (200, "text/html"),
                    status => (status, "application/json"),
                };
                let response = format!(
                    "HTTP/1.1 {status} X\r\ncontent-type: {kind}\r\nlocation: {location}\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                    body.len()
                );
                let _ = stream.write_all(response.as_bytes()).await;
            }
        });
        issuer
    }

    pub(crate) fn config(issuer: String) -> ProviderConfig {
        ProviderConfig {
            client_id: "native-client".to_string(),
            auth_url: String::new(),
            token_url: String::new(),
            redirect_url: "http://127.0.0.1:53682/callback".to_string(),
            issuer_url: Some(issuer),
        }
    }

    async fn client(token_status: u16, token_body: &'static str) -> NativeAuthClient {
        let issuer = fake_provider(token_status, token_body).await;
        NativeAuthClient::new(config(issuer))
            .await
            .unwrap_or_else(|e| panic!("discovery failed: {e}"))
    }

    fn query(url: &str) -> HashMap<String, String> {
        oauth2::url::Url::parse(url)
            .unwrap_or_else(|e| panic!("{e}"))
            .query_pairs()
            .map(|(k, v)| (k.into_owned(), v.into_owned()))
            .collect()
    }

    #[tokio::test]
    async fn authorize_url_carries_pkce_state_nonce_and_redirect() {
        let client = client(200, "{}").await;
        let request = client.begin_login();
        let params = query(&request.authorize_url);
        assert!(request.authorize_url.contains("/authorize?"));
        assert_eq!(params["client_id"], "native-client");
        assert_eq!(params["redirect_uri"], "http://127.0.0.1:53682/callback");
        assert_eq!(params["response_type"], "code");
        assert_eq!(params["code_challenge_method"], "S256");
        assert_eq!(params["state"], request.pending.csrf_token);
        assert_eq!(params["nonce"], request.pending.nonce);
        assert!(params["scope"].split(' ').any(|s| s == "openid"));
        assert!(!params.contains_key("code_verifier"));
    }

    #[tokio::test]
    async fn an_api_sign_in_asks_for_that_audience() {
        let client = client(200, "{}").await;
        let ask = Ask {
            audience: Some("https://manage.example/api".to_string()),
            ..Ask::default()
        };
        let (url, _) = flow::begin(&client.client, &ask);
        assert_eq!(
            query(url.as_str())["audience"],
            "https://manage.example/api"
        );
        let (url, _) = flow::begin(&client.client, &Ask::default());
        assert!(!query(url.as_str()).contains_key("audience"));
    }

    #[tokio::test]
    async fn a_step_that_needs_a_recent_sign_in_asks_for_one() {
        let client = client(200, "{}").await;
        let ask = Ask {
            max_age: Some(std::time::Duration::from_secs(3600)),
            sign_in_again: true,
            ..Ask::default()
        };
        let (url, _) = flow::begin(&client.client, &ask);
        assert_eq!(query(url.as_str())["max_age"], "3600");
        assert_eq!(query(url.as_str())["prompt"], "login");
        let (url, _) = flow::begin(&client.client, &Ask::default());
        assert!(!query(url.as_str()).contains_key("max_age"));
        assert!(!query(url.as_str()).contains_key("prompt"));
    }

    #[tokio::test]
    async fn a_sign_in_asks_only_for_its_own_scopes() {
        let client = client(200, "{}").await;
        let ask = Ask {
            scopes: vec!["openid".to_string()],
            ..Ask::default()
        };
        let request = client.begin_login_for(&ask);
        assert_eq!(query(&request.authorize_url)["scope"], "openid");
    }

    #[tokio::test]
    async fn every_sign_in_gets_fresh_secrets() {
        let client = client(200, "{}").await;
        let first = client.begin_login().pending;
        let second = client.begin_login().pending;
        assert_ne!(first.csrf_token, second.csrf_token);
        assert_ne!(first.pkce_verifier, second.pkce_verifier);
        assert_ne!(first.nonce, second.nonce);
    }

    #[tokio::test]
    async fn wrong_state_is_rejected_before_the_token_exchange() {
        let client = client(500, "{}").await;
        let request = client.begin_login();
        let result = client
            .complete_login(
                request.pending,
                "http://127.0.0.1:53682/callback?code=c&state=forged",
            )
            .await;
        assert!(matches!(result, Err(AuthError::CsrfValidationFailed)));
    }

    #[tokio::test]
    async fn token_response_without_an_id_token_is_rejected() {
        let client = client(
            200,
            r#"{"access_token":"at","token_type":"Bearer","expires_in":60}"#,
        )
        .await;
        let request = client.begin_login();
        let callback = format!(
            "http://127.0.0.1:53682/callback?code=c&state={}",
            request.pending.csrf_token
        );
        let result = client.complete_login(request.pending, &callback).await;
        assert!(matches!(
            result,
            Err(AuthError::IdTokenValidationFailed(ref m)) if m == "no ID token in the token response"
        ));
    }

    #[tokio::test]
    async fn token_endpoint_refusal_keeps_its_code_and_description() {
        let client = client(
            403,
            r#"{"error":"invalid_grant","error_description":"used"}"#,
        )
        .await;
        let request = client.begin_login();
        let callback = format!(
            "http://127.0.0.1:53682/callback?code=c&state={}",
            request.pending.csrf_token
        );
        let result = client.complete_login(request.pending, &callback).await;
        assert!(
            matches!(result, Err(AuthError::TokenRefused(ref r))
                if r.code == "invalid_grant" && r.description.as_deref() == Some("used")),
            "{result:?}"
        );
    }

    #[tokio::test]
    async fn provider_error_in_the_callback_is_reported() {
        let client = client(200, "{}").await;
        let request = client.begin_login();
        let result = client
            .complete_login(
                request.pending,
                "http://127.0.0.1:53682/callback?error=access_denied",
            )
            .await;
        assert!(
            matches!(result, Err(AuthError::AuthorizationDenied(ref r)) if *r == "access_denied".into())
        );
    }

    #[tokio::test]
    async fn discovery_needs_an_issuer() {
        let mut config = config(String::new());
        config.issuer_url = None;
        let result = NativeAuthClient::new(config).await;
        assert!(matches!(result, Err(AuthError::ConfigError(_))));
    }

    #[tokio::test]
    async fn no_connection_is_told_apart_from_a_refusal() {
        // Bound and dropped, so nothing listens there.
        let port = TcpListener::bind("127.0.0.1:0")
            .await
            .and_then(|l| l.local_addr())
            .unwrap_or_else(|e| panic!("{e}"))
            .port();
        let result = NativeAuthClient::new(config(format!("http://127.0.0.1:{port}/"))).await;
        assert!(matches!(result, Err(AuthError::Unreachable(_))));
    }

    #[tokio::test]
    async fn discovery_rejects_an_issuer_that_does_not_match() {
        let issuer = fake_provider(200, "{}").await;
        // Without the trailing slash the published issuer doesn't match.
        let result = NativeAuthClient::new(config(issuer.trim_end_matches('/').to_string())).await;
        assert!(matches!(result, Err(AuthError::OidcDiscoveryFailed(_))));
    }

    /// The token endpoint's answer with an ID token for `nonce`, good for
    /// `seconds` from now.
    fn token_response(issuer: &str, nonce: &str, seconds: i64) -> String {
        token_response_for("native-client", issuer, nonce, seconds)
    }

    fn token_response_for(client: &str, issuer: &str, nonce: &str, seconds: i64) -> String {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |now| now.as_secs().cast_signed());
        let id_token = Signer::provider().sign(&serde_json::json!({
            "iss": issuer, "aud": client, "sub": "auth0|abc", "name": "Pat",
            "nonce": nonce, "iat": now - 60, "exp": now + seconds,
        }));
        serde_json::json!({
            "access_token": "at", "token_type": "Bearer", "expires_in": 60, "id_token": id_token,
        })
        .to_string()
    }

    fn key_set() -> (u16, String) {
        let keys = serde_json::json!({"keys": [Signer::provider().jwk()]});
        (200, keys.to_string())
    }

    /// Sign in at `issuer` with [`NONCE`] as this sign-in's nonce.
    async fn sign_in_at(issuer: String) -> Result<SignedIn, AuthError> {
        let client = NativeAuthClient::new(config(issuer)).await?;
        let mut pending = client.begin_login().pending;
        pending.nonce = NONCE.to_string();
        let callback = format!(
            "http://127.0.0.1:53682/callback?code=c&state={}",
            pending.csrf_token
        );
        client.complete_login(pending, &callback).await
    }

    #[tokio::test]
    async fn a_good_sign_in_says_who_signed_in() {
        let issuer = fake_provider_with(|issuer, routes| {
            routes.insert(KEYS, key_set());
            routes.insert("/oauth/token", (200, token_response(issuer, NONCE, 60)));
        })
        .await;
        let signed_in = sign_in_at(issuer).await.unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(signed_in.user.sub, "auth0|abc");
        assert_eq!(signed_in.user.name.as_deref(), Some("Pat"));
        assert_eq!(signed_in.access_token.secret(), "at");
        assert_eq!(signed_in.id_token.split('.').count(), 3);
    }

    /// Each rule is tested in `id_token`; these show the flow passes it the
    /// provider's keys and issuer, this client, this nonce and the time.
    #[tokio::test]
    async fn a_bad_id_token_never_signs_in() {
        type Change = fn(&str, &mut Routes);
        let cases: [(&str, Change); 6] = [
            (
                "the token's nonce is not this sign-in's",
                |issuer, routes| {
                    routes.insert("/oauth/token", (200, token_response(issuer, "old", 60)));
                },
            ),
            ("the token has expired", |issuer, routes| {
                routes.insert("/oauth/token", (200, token_response(issuer, NONCE, -1)));
            }),
            ("the token is from another issuer", |_, routes| {
                let other = token_response("https://evil.example/", NONCE, 60);
                routes.insert("/oauth/token", (200, other));
            }),
            ("the token is for another application", |issuer, routes| {
                let other = token_response_for("other", issuer, NONCE, 60);
                routes.insert("/oauth/token", (200, other));
            }),
            (
                "the provider publishes no matching key",
                |issuer, routes| {
                    routes.insert(KEYS, (200, r#"{"keys":[]}"#.to_string()));
                    routes.insert("/oauth/token", (200, token_response(issuer, NONCE, 60)));
                },
            ),
            ("the token is not a readable JWT", |_, routes| {
                let body = r#"{"access_token":"at","token_type":"Bearer","id_token":""}"#;
                routes.insert("/oauth/token", (200, body.to_string()));
            }),
        ];
        for (why, change) in cases {
            let issuer = fake_provider_with(|issuer, routes| {
                routes.insert(KEYS, key_set());
                change(issuer, routes);
            })
            .await;
            let result = sign_in_at(issuer).await;
            assert!(
                matches!(result, Err(AuthError::IdTokenValidationFailed(ref m)) if m == why),
                "{why}: {result:?}"
            );
        }
    }

    /// Each redirect leads to an answer that would have worked.
    #[tokio::test]
    async fn no_redirect_is_followed() {
        for path in [DISCOVERY, KEYS] {
            let issuer = fake_provider_with(|issuer, routes| {
                routes.insert(KEYS, key_set());
                if let Some(answer) = routes.insert(path, (302, format!("{issuer}moved"))) {
                    routes.insert("/moved", answer);
                }
            })
            .await;
            let result = sign_in_at(issuer).await;
            assert!(
                matches!(result, Err(AuthError::OidcDiscoveryFailed(ref m)) if m.contains("302")),
                "{path}: {result:?}"
            );
        }
        let issuer = fake_provider_with(|issuer, routes| {
            routes.insert(KEYS, key_set());
            routes.insert("/moved", (200, token_response(issuer, NONCE, 60)));
            routes.insert("/oauth/token", (302, format!("{issuer}moved")));
        })
        .await;
        let result = sign_in_at(issuer).await;
        assert!(
            matches!(result, Err(AuthError::TokenExchangeError(_))),
            "{result:?}"
        );
    }

    /// The body would have worked; only the status or its type is wrong.
    #[tokio::test]
    async fn an_error_or_a_web_page_is_not_an_answer() {
        for path in [DISCOVERY, KEYS] {
            for status in [201, 404, 500, WEB_PAGE] {
                let issuer = fake_provider_with(|_, routes| {
                    routes.insert(KEYS, key_set());
                    if let Some(answer) = routes.get_mut(path) {
                        answer.0 = status;
                    }
                })
                .await;
                let result = NativeAuthClient::new(config(issuer)).await;
                assert!(
                    matches!(result, Err(AuthError::OidcDiscoveryFailed(_))),
                    "{path} {status}"
                );
            }
        }
    }

    #[tokio::test]
    async fn unreadable_keys_or_discovery_stop_the_sign_in() {
        for path in [DISCOVERY, KEYS] {
            for answer in [(500, "{}"), (200, "{}"), (200, "<html>")] {
                let issuer = fake_provider_with(|_, routes| {
                    routes.insert(path, (answer.0, answer.1.to_string()));
                })
                .await;
                let result = sign_in_at(issuer).await;
                assert!(
                    matches!(result, Err(AuthError::OidcDiscoveryFailed(_))),
                    "{path} {answer:?}: {result:?}"
                );
            }
        }
    }
}
