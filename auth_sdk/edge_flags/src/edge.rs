//! The Worker half of [`crate::signin`]: answers `/signin`,
//! `/auth/callback` and `/signout`, and reads one person's flags from the
//! product API over its service binding. Every rule is in `signin`, checked
//! natively; this only moves bytes between it and the Workers runtime.
//!
//! ```ignore
//! if let Some(response) = edge::route(&req, &config).await? {
//!     return Ok(response);
//! }
//! let answer = edge::flags(&env.service("API")?, req.headers().get("cookie")?.as_deref()).await;
//! ```

use wasm_bindgen::JsCast as _;
use web_sys::WorkerGlobalScope;
use worker::{Fetcher, Headers, Method, Request, RequestInit, Response, Result};

use crate::signin::{self, Answer, Config, Pending, Session, SignInError};

fn now() -> u64 {
    worker::Date::now().as_millis() / 1000
}

/// 64 bytes from the runtime's cryptographic random source.
#[expect(
    clippy::disallowed_methods,
    reason = "reaches crypto.getRandomValues through the Worker global scope"
)]
fn random() -> Result<[u8; 64]> {
    let scope: WorkerGlobalScope = js_sys::global().unchecked_into();
    let mut bytes = [0u8; 64];
    scope
        .crypto()
        .and_then(|c| c.get_random_values_with_u8_array(&mut bytes))
        .map_err(|_| worker::Error::RustError("no random source".into()))?;
    Ok(bytes)
}

/// A `302` to `location` setting `cookies`, never cached.
fn redirect(location: &str, cookies: &[String]) -> Result<Response> {
    let headers = Headers::new();
    headers.set("location", location)?;
    headers.set("cache-control", "no-store")?;
    for c in cookies {
        headers.append("set-cookie", c)?;
    }
    Ok(Response::empty()?.with_status(302).with_headers(headers))
}

/// A refused sign-in: both cookies cleared, a plain page with a way back.
fn refused(error: &SignInError) -> Result<Response> {
    let body = format!(
        "<!DOCTYPE html><html lang=\"en\"><meta charset=\"utf-8\"><title>Sign-in didn't finish</title>\
         <main><h1>Sign-in didn't finish</h1><p>{}.</p><p><a href=\"{}\">Try again</a> or <a href=\"/\">go home</a>.</p></main></html>",
        escape(&error.to_string()),
        signin::SIGN_IN
    );
    let headers = Headers::new();
    headers.set("content-type", "text/html; charset=utf-8")?;
    headers.set("cache-control", "no-store")?;
    for c in signin::clear_cookies() {
        headers.append("set-cookie", &c)?;
    }
    Ok(Response::from_html(body)?
        .with_status(400)
        .with_headers(headers))
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// Answer `req` if it is one of the sign-in paths ([`signin::PATHS`]);
/// `None` for every other path, which the site serves as usual.
///
/// # Errors
///
/// When the runtime can't build a response; a refused sign-in is a `400`
/// page, not an error.
pub async fn route(req: &Request, config: &Config) -> Result<Option<Response>> {
    if req.method() != Method::Get {
        return Ok(None);
    }
    let url = req.url()?;
    let cookies = req.headers().get("cookie")?;
    let response = match url.path() {
        signin::SIGN_IN => {
            let back = url
                .query_pairs()
                .find(|(k, _)| k == "back")
                .map_or_else(|| "/".to_string(), |(_, v)| v.into_owned());
            let pending = Pending::new(&random()?, &back);
            redirect(
                &signin::authorize_url(config, &pending),
                &[pending.cookie()],
            )?
        }
        signin::CALLBACK => match signin::callback(url.query().unwrap_or(""), cookies.as_deref()) {
            Ok(exchange) => match exchange_code(config, &exchange).await {
                Ok(session) => redirect(
                    &format!("{}{}", config.origin, exchange.return_to),
                    &[session.cookie(now()), signin::clear_cookies()[1].clone()],
                )?,
                Err(e) => refused(&e)?,
            },
            Err(e) => refused(&e)?,
        },
        signin::SIGN_OUT => {
            let cleared = signin::clear_cookies();
            redirect(&signin::logout_url(config), &cleared)?
        }
        _ => return Ok(None),
    };
    Ok(Some(response))
}

/// Swap the code for a token at Auth0's token endpoint.
#[expect(
    clippy::disallowed_methods,
    reason = "the one call to Auth0's token endpoint a sign-in needs"
)]
async fn exchange_code(
    config: &Config,
    exchange: &signin::Exchange,
) -> std::result::Result<Session, SignInError> {
    let bad = |why: &str| SignInError::BadToken(why.to_string());
    let headers = Headers::new();
    headers
        .set("content-type", "application/x-www-form-urlencoded")
        .map_err(|_| bad("headers"))?;
    let mut init = RequestInit::new();
    init.with_method(Method::Post)
        .with_headers(headers)
        .with_body(Some(exchange.token_body(config).into()));
    let request = Request::new_with_init(&config.token_url(), &init).map_err(|_| bad("request"))?;
    let mut response = worker::Fetch::Request(request)
        .send()
        .await
        .map_err(|_| bad("Auth0 unreachable"))?;
    if response.status_code() != 200 {
        return Err(bad("Auth0 refused the code"));
    }
    let body = response.text().await.map_err(|_| bad("unreadable"))?;
    Session::from_token_answer(&body, now())
}

/// One person's flags from the product API's `GET /v1/flags`, over the
/// `api` service binding, with the session in `cookies` as a bearer token.
/// Fails closed: signed out, an expired session, an API error or a bad
/// answer all give [`Answer::default`], the site's own defaults.
#[expect(
    clippy::disallowed_methods,
    reason = "the service-binding call to the product API's GET /v1/flags"
)]
pub async fn flags(api: &Fetcher, cookies: Option<&str>) -> Answer {
    let Some(token) = signin::session_token(cookies, now()) else {
        return Answer::default();
    };
    let headers = Headers::new();
    if headers
        .set("authorization", &format!("Bearer {token}"))
        .is_err()
    {
        return Answer::default();
    }
    let mut init = RequestInit::new();
    init.with_method(Method::Get).with_headers(headers);
    let Ok(request) = Request::new_with_init("https://api/v1/flags", &init) else {
        return Answer::default();
    };
    let Ok(mut response) = api.fetch_request(request).await else {
        return Answer::default();
    };
    if response.status_code() != 200 {
        return Answer::default();
    }
    response
        .text()
        .await
        .map_or_else(|_| Answer::default(), |body| Answer::parse(&body))
}

/// Mark `response`, a page with flags shown for one person, as theirs
/// alone: `Cache-Control: private, no-store` and no `ETag` or
/// `Last-Modified`, so nothing revalidates it into someone else's page.
///
/// # Errors
///
/// When the runtime refuses the headers.
pub fn for_one_person(response: Response) -> Result<Response> {
    let headers = response.headers().clone();
    for (name, value) in signin::FLAGGED_PAGE_HEADERS {
        headers.set(name, value)?;
    }
    headers.delete("etag")?;
    headers.delete("last-modified")?;
    Ok(response.with_headers(headers))
}
