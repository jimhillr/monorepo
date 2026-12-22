//! The browser half: the page's path, the clock and the one request.

use std::cell::Cell;

use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;
use web_sys::{Request, RequestCache, RequestCredentials, RequestInit, RequestMode, Response};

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
    let sent = post(body).await;
    if !matches!(sent, Sent::Failed(_)) {
        THROTTLE.with(|t| {
            let mut throttle = t.get();
            throttle.sent(now);
            t.set(throttle);
        });
    }
    sent
}

#[expect(
    clippy::disallowed_methods,
    reason = "posts the feedback the person chose to send to the page's own origin"
)]
async fn post(body: &str) -> Sent {
    let Some(window) = web_sys::window() else {
        return Sent::Failed("no page".to_owned());
    };
    let init = RequestInit::new();
    init.set_method("POST");
    init.set_mode(RequestMode::SameOrigin);
    init.set_credentials(RequestCredentials::Omit);
    init.set_cache(RequestCache::NoStore);
    init.set_body(&wasm_bindgen::JsValue::from_str(body));
    let Ok(request) = Request::new_with_str_and_init(FEEDBACK_PATH, &init) else {
        return Sent::Failed("the request couldn't be made".to_owned());
    };
    if request
        .headers()
        .set("Content-Type", "application/json")
        .is_err()
    {
        return Sent::Failed("the request couldn't be made".to_owned());
    }
    let Ok(answer) = JsFuture::from(window.fetch_with_request(&request)).await else {
        return Sent::Failed("no connection".to_owned());
    };
    let Ok(response) = answer.dyn_into::<Response>() else {
        return Sent::Failed("no answer".to_owned());
    };
    let text = match response.text() {
        Ok(promise) => JsFuture::from(promise)
            .await
            .ok()
            .and_then(|t| t.as_string())
            .unwrap_or_default(),
        Err(_) => String::new(),
    };
    Sent::from_status(response.status(), &text)
}
