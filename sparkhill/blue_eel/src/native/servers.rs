//! The native app's requests, sent from Rust (sparkhill decision 0009 item
//! 3): the window's policy names no website and the API Worker allows no
//! origin beyond the website's, so the window itself asks for nothing.
//!
//! Only Blue Eel's own servers are ever asked: its API Worker and its site,
//! both from `../docs/product.toml` (`build.rs`), and the sign-in. As the
//! website's `fetch` does, each request carries no cookie and no referrer.
//! None names an origin, since a native app has none.

use feedback_dioxus::app;
use reqwest::{Client, Url, redirect::Policy};
use std::sync::OnceLock;
use std::time::Duration;

// `SITE` and `API`, the two origins.
include!(concat!(env!("OUT_DIR"), "/servers.rs"));

/// How long to wait for a server to take the call, then for more of its
/// answer, before saying there is no connection.
const CONNECT: Duration = Duration::from_secs(15);
const READ: Duration = Duration::from_secs(60);

/// Whether pretend servers may stand in for the real ones: in a test, and in
/// a tablet's app built for the emulator or the simulator, which its test
/// tells where they are (`../../tests/tablet/servers.rs`). Never in a release.
pub const PRETENDS: bool = cfg!(any(
    test,
    all(
        any(target_os = "android", target_os = "ios"),
        debug_assertions
    )
));

/// One request to one of Blue Eel's servers.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Request {
    pub url: String,
    pub method: String,
    pub token: Option<String>,
    /// JSON.
    pub body: Option<String>,
}

/// Sends `request` and answers its status and text, or nothing when there
/// is no connection or the address is not one of Blue Eel's.
pub async fn send(request: Request) -> Option<(u16, String)> {
    let url = ours(&request.url)?;
    let url = if PRETENDS { pretend(url)? } else { url };
    exchange(url, request).await
}

/// Sends `request` to `url`, which is one of Blue Eel's.
async fn exchange(url: Url, request: Request) -> Option<(u16, String)> {
    let method = request.method.parse().ok()?;
    let mut sending = client()?.request(method, url);
    if let Some(token) = request.token {
        sending = sending.bearer_auth(token);
    }
    if let Some(body) = request.body {
        sending = sending
            .header("content-type", "application/json")
            .body(body);
    }
    // Cloudflare says where a request is from; a test's Worker is told here,
    // the one country `../../authz/consent.toml` opens.
    if PRETENDS {
        sending = sending.header("cf-ipcountry", "US");
    }
    let answer = sending.send().await.ok()?;
    let status = answer.status().as_u16();
    Some((status, answer.text().await.ok()?))
}

/// The experts' and the grown-ups' pages' way to send: `GET`, or `POST`
/// `body`, with the signed-in adult's `token`.
pub async fn call(url: &str, token: &str, body: Option<String>) -> Result<(u16, String), String> {
    send(Request {
        url: url.to_owned(),
        method: method(body.is_some()),
        token: Some(token.to_owned()),
        body,
    })
    .await
    .ok_or_else(|| "The app's server can't be reached. Check your connection.".to_owned())
}

fn method(posts: bool) -> String {
    if posts { "POST" } else { "GET" }.to_owned()
}

/// Gives the shared feedback, support and access pages this app's way to
/// send, and Blue Eel's own place to keep things on the device.
pub fn serve_the_shared_pages() {
    app::run_in(app::App {
        send: |request| {
            Box::pin(send(Request {
                url: format!("{SITE}{}", request.path),
                method: method(request.body.is_some()),
                token: request.token,
                body: request.body,
            }))
        },
        read: |key| {
            let kept = dioxus::document::eval(&crate::device::call("store.get", ("local", key)));
            Box::pin(async move { kept.join::<String>().await.unwrap_or_default() })
        },
        keep: |key, text| {
            let write = crate::device::call("store.write", ("local", [(key, text)]));
            let kept = dioxus::document::eval(&write);
            Box::pin(async move { drop(kept.await) })
        },
    });
    auth_sdk_access_ui::ui::app::send_with(|request| {
        Box::pin(send(Request {
            url: request.url,
            method: method(request.body.is_some()),
            token: Some(request.token),
            body: request.body,
        }))
    });
}

/// `url`, if it is on one of Blue Eel's servers.
fn ours(url: &str) -> Option<Url> {
    let url = Url::parse(url).ok()?;
    let known = [SITE, API, crate::learner_session::AUTH0_DOMAIN]
        .iter()
        .filter_map(|server| Url::parse(server).ok())
        .any(|server| server.origin() == url.origin());
    let no_name = url.username().is_empty() && url.password().is_none();
    (known && no_name).then_some(url)
}

/// The one client, so calls share a connection. It follows no redirect: a
/// token goes only where it was sent.
fn client() -> Option<&'static Client> {
    static CLIENT: OnceLock<Option<Client>> = OnceLock::new();
    CLIENT
        .get_or_init(|| {
            let builder = Client::builder();
            #[cfg(target_os = "android")]
            let builder = builder.tls_certs_only(androids_certificates());
            builder
                // Only a test's pretend servers are ever anything else.
                .https_only(!PRETENDS)
                .redirect(Policy::none())
                .referer(false)
                .connect_timeout(CONNECT)
                .read_timeout(READ)
                .user_agent("Blue Eel")
                .build()
                .ok()
        })
        .as_ref()
}

/// The website certificates Android trusts, from the files it keeps them in:
/// the ones Google updates, or the ones an older Android came with.
/// `reqwest` would ask Android's own code, which it can only do after a call
/// that is `unsafe`. With none, nothing is trusted and nothing is sent.
#[cfg(target_os = "android")]
fn androids_certificates() -> Vec<reqwest::Certificate> {
    let folders = [
        "/apex/com.android.conscrypt/cacerts",
        "/system/etc/security/cacerts",
    ];
    let read = |folder| {
        let files = std::fs::read_dir(folder).into_iter().flatten().flatten();
        files
            .filter_map(|file| std::fs::read(file.path()).ok())
            .filter_map(|text| reqwest::Certificate::from_pem(&text).ok())
            .collect::<Vec<_>>()
    };
    folders
        .into_iter()
        .map(read)
        .find(|found| !found.is_empty())
        .unwrap_or_default()
}

/// Where a test sends what is meant for a server: the address on this
/// device in the file `BLUE_EEL_TEST_SERVERS` names, or nowhere. A test
/// here never reaches the real servers; a tablet's app does until its
/// test names others.
fn pretend(url: Url) -> Option<Url> {
    let Ok(file) = std::env::var("BLUE_EEL_TEST_SERVERS") else {
        return (!cfg!(test)).then_some(url);
    };
    let mut there = Url::parse(&std::fs::read_to_string(file).ok()?).ok()?;
    there.set_path(url.path());
    there.set_query(url.query());
    Some(there)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};

    #[test]
    fn only_blue_eels_servers_and_the_sign_in_are_asked() {
        for url in [
            "https://api.blue-eel.jimhillr.com/api/join",
            "https://blue-eel.jimhillr.com/api/support",
            "https://account.jimhillr.com/oauth/token",
        ] {
            assert!(ours(url).is_some(), "{url}");
        }
        for url in [
            "http://api.blue-eel.jimhillr.com/api/join",
            "https://api.blue-eel.jimhillr.com:8443/api/join",
            "https://api.blue-eel.jimhillr.com.example.com/api/join",
            "https://api.blue-eel.jimhillr.com@example.com/api/join",
            "https://someone@api.blue-eel.jimhillr.com/api/join",
            "https://jimhillr.com/",
            "https://example.com/",
            "file:///etc/hosts",
            "/api/join",
            "",
        ] {
            assert_eq!(ours(url), None, "{url}");
        }
    }

    /// What a server gets, and that a redirect goes nowhere.
    #[test]
    fn a_request_carries_the_token_and_nothing_about_where_it_came_from() {
        let server = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let there = format!("http://{}/api/me", server.local_addr().unwrap());
        let got = std::thread::spawn(move || {
            let (mut call, _) = server.accept().unwrap();
            let mut got = Vec::new();
            while !got.ends_with(b"{}") {
                let mut some = [0; 1024];
                let n = call.read(&mut some).unwrap();
                got.extend_from_slice(&some[..n]);
            }
            let answer = "HTTP/1.1 302 Found\r\nLocation: /elsewhere\r\n\
                          Connection: close\r\nContent-Length: 2\r\n\r\nno";
            call.write_all(answer.as_bytes()).unwrap();
            String::from_utf8(got).unwrap().to_lowercase()
        });
        let request = Request {
            method: "POST".to_owned(),
            token: Some("abc".to_owned()),
            body: Some("{}".to_owned()),
            ..Request::default()
        };
        let answer = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap()
            .block_on(exchange(Url::parse(&there).unwrap(), request));
        assert_eq!(answer, Some((302, "no".to_owned())));
        let got = got.join().unwrap();
        assert!(got.starts_with("post /api/me http/1.1\r\n"), "{got}");
        assert!(got.contains("\r\nauthorization: bearer abc\r\n"), "{got}");
        assert!(got.contains("\r\ncontent-type: application/json\r\n"));
        for header in ["origin", "referer", "cookie"] {
            assert!(!got.contains(&format!("\r\n{header}:")), "{got}");
        }
    }

    /// The code the website shares spells them out, so its wasm carries no
    /// more than it needs.
    #[test]
    fn the_website_names_the_same_servers() {
        assert_eq!(API, crate::share::API_ORIGIN);
        assert_eq!(SITE, crate::experts::setup::BLUE_EEL);
    }
}
