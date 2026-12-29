//! Sending from an app that isn't in a browser, such as Blue Eel's native
//! app: the app sends these pages' requests its own way, which it gives
//! once with [`send_with`]. It decides which servers it reaches.

use std::future::Future;
use std::pin::Pin;
use std::sync::OnceLock;

use super::UNREACHABLE;

/// One request to the app's Worker.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Request {
    /// The full address the app gave the page.
    pub url: String,
    /// The signed-in person's access token.
    pub token: String,
    /// The JSON to `POST` (empty for becoming an admin), or `None` to `GET`.
    pub body: Option<String>,
}

/// Sends a request, with no cookies and following no redirect, and answers
/// its status and text, or nothing when there is no connection.
pub type Send = fn(Request) -> Pin<Box<dyn Future<Output = Option<(u16, String)>>>>;

static SEND: OnceLock<Send> = OnceLock::new();

/// Sends these pages' requests with `send` from now on. The first one
/// stays.
pub fn send_with(send: Send) {
    let _ = SEND.set(send);
}

#[cfg_attr(test, allow(dead_code))] // Tests call the pretend Worker.
pub(super) async fn send(
    url: &str,
    token: &str,
    body: Option<String>,
) -> Result<(u16, String), String> {
    let Some(send) = SEND.get() else {
        return Err("This page can't reach the app's server from here.".to_owned());
    };
    let request = Request {
        url: url.to_owned(),
        token: token.to_owned(),
        body,
    };
    send(request).await.ok_or_else(|| UNREACHABLE.to_owned())
}
