//! The browser half: the page's path, the clock, the one request and the
//! saved private links.

use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;
use web_sys::{
    Request, RequestCache, RequestCredentials, RequestInit, RequestMode, RequestRedirect, Response,
};

use feedback_model::Created;

use crate::support::{SAVED_KEY, Saved};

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
pub(crate) async fn post(path: &str, body: &str) -> Result<(u16, String), String> {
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
