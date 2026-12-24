//! The browser half: the page's path, the clock and the one request.

use std::cell::Cell;

use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;
use web_sys::{
    Request, RequestCache, RequestCredentials, RequestInit, RequestMode, RequestRedirect, Response,
};

use feedback_model::Created;

use crate::support::{
    ASK_PATH, Asked, Opened, READ_PATH, REPLY_PATH, SAVED_KEY, Saved, read_body, reply_body,
};
use crate::{FEEDBACK_PATH, Sent, Throttle};

thread_local! {
    /// One throttle for the whole page, so closing and opening the form
    /// doesn't start a new 30 seconds.
    static THROTTLE: Cell<Throttle> = Cell::new(Throttle::default());
}

/// Milliseconds since 1970, from the browser's clock.
#[must_use]
pub fn now_ms() -> f64 {
    js_sys::Date::now()
}

/// The current page's path, without its query string or fragment, or `/`
/// outside a page.
#[must_use]
pub fn page_path() -> String {
    web_sys::window()
        .and_then(|w| w.location().pathname().ok())
        .unwrap_or_else(|| "/".to_owned())
}

/// Posts `body` to [`FEEDBACK_PATH`] on the page's own origin: one
/// request, no cookies, nothing cached (FDBK-001, FDBK-003, FDBK-004).
/// Refused without a request when the last send from this page was under
/// 30 seconds ago.
pub async fn send(body: &str) -> Sent {
    let now = now_ms();
    let throttle = THROTTLE.with(Cell::get);
    if let Some(wait_secs) = throttle.wait_secs(now) {
        return Sent::TooSoon { wait_secs };
    }
    let sent = match post(FEEDBACK_PATH, body).await {
        Ok((status, text)) => Sent::from_status(status, &text),
        Err(why) => Sent::Failed(why),
    };
    if !matches!(sent, Sent::Failed(_)) {
        THROTTLE.with(|t| {
            let mut throttle = t.get();
            throttle.sent(now);
            t.set(throttle);
        });
    }
    sent
}

/// Posts `body` to `path` on the page's own origin: one request, no
/// cookies, nothing cached. Answers the status and the body's text.
///
/// `path` has no host, so it stays on the page's origin, and a redirect,
/// which could leave it, is an error. The mode is `cors`, not
/// `same-origin`, because under `Referrer-Policy: no-referrer`, which our
/// sites send, the Fetch standard has a browser say `Origin: null` on a
/// POST in any other mode, and the Worker refuses that as another site.
#[expect(
    clippy::disallowed_methods,
    reason = "posts what the person chose to send to the page's own origin"
)]
async fn post(path: &str, body: &str) -> Result<(u16, String), String> {
    let Some(window) = web_sys::window() else {
        return Err("no page".to_owned());
    };
    let init = RequestInit::new();
    init.set_method("POST");
    init.set_mode(RequestMode::Cors);
    init.set_redirect(RequestRedirect::Error);
    init.set_credentials(RequestCredentials::Omit);
    init.set_cache(RequestCache::NoStore);
    init.set_body(&wasm_bindgen::JsValue::from_str(body));
    let Ok(request) = Request::new_with_str_and_init(path, &init) else {
        return Err("the request couldn't be made".to_owned());
    };
    if request
        .headers()
        .set("Content-Type", "application/json")
        .is_err()
    {
        return Err("the request couldn't be made".to_owned());
    }
    let Ok(answer) = JsFuture::from(window.fetch_with_request(&request)).await else {
        return Err("no connection".to_owned());
    };
    let Ok(response) = answer.dyn_into::<Response>() else {
        return Err("no answer".to_owned());
    };
    let text = match response.text() {
        Ok(promise) => JsFuture::from(promise)
            .await
            .ok()
            .and_then(|t| t.as_string())
            .unwrap_or_default(),
        Err(_) => String::new(),
    };
    Ok((response.status(), text))
}

/// Seconds to wait before the next send from this page, if any.
fn too_soon(now: f64) -> Option<u64> {
    THROTTLE.with(Cell::get).wait_secs(now)
}

fn note_sent(now: f64) {
    THROTTLE.with(|t| {
        let mut throttle = t.get();
        throttle.sent(now);
        t.set(throttle);
    });
}

/// Posts a support request `body` to [`ASK_PATH`]; the same one send per
/// 30 seconds as feedback (FDBK-010).
pub async fn ask(body: &str) -> Asked {
    let now = now_ms();
    if let Some(wait_secs) = too_soon(now) {
        return Asked::TooSoon { wait_secs };
    }
    match post(ASK_PATH, body).await {
        Ok((status, text)) => {
            note_sent(now);
            Asked::from_status(status, &text)
        }
        Err(why) => Asked::Failed(why),
    }
}

/// Reads the request behind `link`, or replies `text` on it. Only called
/// when the person opens the link or presses Send.
pub async fn open(link: &Created, text: Option<&str>) -> Opened {
    let (path, body) = match text {
        None => (READ_PATH, read_body(link)),
        Some(text) => match reply_body(link, text) {
            Ok(body) => (REPLY_PATH, body),
            Err(error) => return Opened::Refused(error.to_string()),
        },
    };
    let now = now_ms();
    if text.is_some()
        && let Some(wait_secs) = too_soon(now)
    {
        return Opened::Refused(format!("you just sent something; wait {wait_secs} seconds"));
    }
    match post(path, &body).await {
        Ok((status, answer)) => {
            if text.is_some() {
                note_sent(now);
            }
            Opened::from_status(status, &answer)
        }
        Err(why) => Opened::Failed(why),
    }
}

/// The private link in the page's own URL (`/support/<id>#<secret>`), if
/// the page is one.
#[must_use]
pub fn link_in_page() -> Option<Created> {
    let location = web_sys::window()?.location();
    let path = location.pathname().ok()?;
    let hash = location.hash().ok()?;
    Created::from_link(&format!("{path}{hash}"))
}

fn storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok().flatten()
}

/// The private links this browser keeps, read only when Help opens.
#[must_use]
pub fn saved() -> Saved {
    storage()
        .and_then(|s| s.get_item(SAVED_KEY).ok().flatten())
        .map_or_default(|json| Saved::parse(&json))
}

/// Keeps `saved` in this browser; answers whether it could.
#[must_use]
pub fn keep(saved: &Saved) -> bool {
    storage().is_some_and(|s| s.set_item(SAVED_KEY, &saved.to_json()).is_ok())
}
