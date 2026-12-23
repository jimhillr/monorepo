//! The one request each button makes: to the app's own origin, with the
//! staff member's access token, no cookies and nothing cached.

use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;
use web_sys::{Request, RequestCache, RequestCredentials, RequestInit, RequestMode, Response};

use crate::wire::Answer;

/// `GET path`, or `POST path` with the JSON `body`, and what came back.
#[expect(
    clippy::disallowed_methods,
    reason = "calls the app's own staff routes, only when staff open a page or press a button"
)]
pub(super) async fn call<T: serde::de::DeserializeOwned>(
    path: &str,
    token: &str,
    body: Option<&str>,
) -> Answer<T> {
    let Some(window) = web_sys::window() else {
        return Answer::Failed("no page".to_owned());
    };
    let init = RequestInit::new();
    init.set_method(if body.is_some() { "POST" } else { "GET" });
    init.set_mode(RequestMode::SameOrigin);
    init.set_credentials(RequestCredentials::Omit);
    init.set_cache(RequestCache::NoStore);
    if let Some(body) = body {
        init.set_body(&wasm_bindgen::JsValue::from_str(body));
    }
    let Ok(request) = Request::new_with_str_and_init(path, &init) else {
        return Answer::Failed("the request couldn't be made".to_owned());
    };
    let headers = request.headers();
    let made = headers
        .set("Authorization", &format!("Bearer {token}"))
        .is_ok()
        && (body.is_none() || headers.set("Content-Type", "application/json").is_ok());
    if !made {
        return Answer::Failed("the request couldn't be made".to_owned());
    }
    let Ok(answer) = JsFuture::from(window.fetch_with_request(&request)).await else {
        return Answer::Failed("no connection".to_owned());
    };
    let Ok(response) = answer.dyn_into::<Response>() else {
        return Answer::Failed("no answer".to_owned());
    };
    let text = match response.text() {
        Ok(promise) => JsFuture::from(promise)
            .await
            .ok()
            .and_then(|t| t.as_string())
            .unwrap_or_default(),
        Err(_) => String::new(),
    };
    Answer::from_status(response.status(), &text)
}
