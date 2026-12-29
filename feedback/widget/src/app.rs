//! The half of an app that isn't in a browser, such as Blue Eel's native
//! app: it has no page address to post to and no `localStorage`, so the
//! app gives this crate its own ways to do both, once, with [`run_in`].
//! Without them (a prerender, a test) nothing is sent and nothing is kept.

use std::future::Future;
use std::pin::Pin;
use std::sync::OnceLock;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::support::{SAVED_KEY, Saved};

/// Something the app is still doing.
pub type Later<T> = Pin<Box<dyn Future<Output = T>>>;

/// One request to a path of the product's own site.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Request {
    /// Such as `/api/feedback`: it has no host, so the app can only send
    /// it to its own site (FDBK-004).
    pub path: String,
    /// The JSON to `POST`, or `None` to `GET`.
    pub body: Option<String>,
    /// A signed-in staff member's access token, for the inbox.
    pub token: Option<String>,
}

/// An answer's status and text, or nothing when there is no connection.
pub type Answer = Option<(u16, String)>;

/// What the app does in a browser's place.
#[derive(Debug, Clone, Copy)]
pub struct App {
    /// Sends a request, with no cookies and following no redirect.
    pub send: fn(Request) -> Later<Answer>,
    /// The text kept on this device under a key, or "".
    pub read: fn(&'static str) -> Later<String>,
    /// Keeps a text on this device under a key.
    pub keep: fn(&'static str, String) -> Later<()>,
}

static APP: OnceLock<App> = OnceLock::new();

/// Sends and keeps through `app` from now on. The first one stays.
pub fn run_in(app: App) {
    let _ = APP.set(app);
}

/// Sends `request` through the app.
///
/// # Errors
/// Why there is no answer, in the words the forms show.
pub async fn send(request: Request) -> Result<(u16, String), String> {
    let Some(app) = APP.get() else {
        return Err("not in a browser".to_owned());
    };
    (app.send)(request)
        .await
        .ok_or_else(|| "no connection".to_owned())
}

pub(crate) async fn post(path: &str, body: &str) -> Result<(u16, String), String> {
    send(Request {
        path: path.to_owned(),
        body: Some(body.to_owned()),
        token: None,
    })
    .await
}

/// The private links this device keeps.
pub async fn saved() -> Saved {
    match APP.get() {
        Some(app) => Saved::parse(&(app.read)(SAVED_KEY).await),
        None => Saved::default(),
    }
}

/// Keeps `saved` on this device.
pub async fn keep(saved: &Saved) {
    if let Some(app) = APP.get() {
        (app.keep)(SAVED_KEY, saved.to_json()).await;
    }
}

/// Milliseconds since 1970, from the system's clock.
#[must_use]
pub fn now_ms() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0.0, |d| d.as_secs_f64() * 1000.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Sent, support::SavedLink};
    use std::sync::Mutex;
    use std::task::{Context, Poll, Waker};

    static SEEN: Mutex<Vec<Request>> = Mutex::new(Vec::new());
    static KEPT: Mutex<String> = Mutex::new(String::new());

    /// Runs a future whose every step is ready at once.
    fn now<T>(future: impl Future<Output = T>) -> T {
        let mut context = Context::from_waker(Waker::noop());
        match std::pin::pin!(future).poll(&mut context) {
            Poll::Ready(value) => value,
            Poll::Pending => panic!("the pretend app always answers at once"),
        }
    }

    /// One test, because an app is given once and lasts.
    #[test]
    fn the_app_sends_and_keeps_in_a_browsers_place() {
        // Before there is an app nothing is sent, and it says so.
        assert_eq!(
            now(crate::send("{}")),
            Sent::Failed("not in a browser".to_owned())
        );
        assert_eq!(now(saved()), Saved::default());

        run_in(App {
            send: |request| {
                let offline = request.body.as_deref() == Some("offline");
                SEEN.lock().unwrap().push(request);
                Box::pin(async move { (!offline).then(|| (202, String::new())) })
            },
            read: |key| {
                assert_eq!(key, SAVED_KEY);
                Box::pin(async { KEPT.lock().unwrap().clone() })
            },
            keep: |key, text| {
                assert_eq!(key, SAVED_KEY);
                Box::pin(async move { *KEPT.lock().unwrap() = text })
            },
        });

        // No connection doesn't use up the 30 seconds; a send does.
        assert_eq!(
            now(crate::send("offline")),
            Sent::Failed("no connection".to_owned())
        );
        assert_eq!(now(crate::send("{}")), Sent::Thanks);
        assert!(matches!(now(crate::send("{}")), Sent::TooSoon { .. }));
        let seen = SEEN.lock().unwrap();
        assert_eq!(seen.len(), 2);
        assert_eq!(
            seen[1],
            Request {
                path: crate::FEEDBACK_PATH.to_owned(),
                body: Some("{}".to_owned()),
                token: None,
            }
        );

        let mut links = Saved::default();
        links.add(SavedLink {
            id: "a".repeat(32),
            secret: "b".repeat(32),
            subject: "Using it".to_owned(),
            asked_at: "2026-12-29T00:00:00Z".to_owned(),
        });
        now(keep(&links));
        assert_eq!(now(saved()), links);
    }
}
