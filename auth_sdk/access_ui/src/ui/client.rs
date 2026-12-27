//! Calls to the app's Worker. In the browser it uses reqwest (fetch);
//! natively there is no Worker to call, so the page shows why.

use serde::de::DeserializeOwned;

use super::account::SignIn;
use crate::wire::account::{self, AccountState, Refused};
use crate::wire::{AccessPage, Action, Ask, ErrorBody, MyRequest, NO_LONGER_ADMIN, OwnerPage};

/// `GET` the page, or `POST` `action` and get the page after it. The error
/// is a sentence for the admin.
pub async fn call(url: &str, token: &str, action: Option<&Action>) -> Result<AccessPage, String> {
    let body = match action {
        Some(action) => Some(serde_json::to_string(action).map_err(|_| UNEXPECTED.to_owned())?),
        None => None,
    };
    let (status, body) = send(url, token, body).await?;
    read(status, &body)
}

/// `GET` the caller's own request, or `POST` `ask` to ask for access.
/// The error is a sentence for the person on the "no access" page.
pub async fn call_request(url: &str, token: &str, ask: Option<&Ask>) -> Result<MyRequest, String> {
    let ask = ask.map(serde_json::to_string).transpose();
    let (status, body) = send(url, token, ask.map_err(|_| UNEXPECTED.to_owned())?).await?;
    read_request(status, &body)
}

/// `GET` whether the caller may become an admin as the app's owner, or
/// `POST` to do it (`press`). The error is a sentence for them.
pub async fn call_owner(url: &str, token: &str, press: bool) -> Result<OwnerPage, String> {
    let (status, body) = send(url, token, press.then(String::new)).await?;
    read_page(
        status,
        &body,
        "This account can't become an admin, or is one already. Reload the page.",
    )
}

/// What the Worker's answer to the access route means.
pub fn read(status: u16, body: &str) -> Result<AccessPage, String> {
    match status {
        403 => Err("Only the admin can see who has access.".to_owned()),
        _ => match read_any::<AccessPage>(status, body)? {
            page if page.no_longer_admin => Err(NO_LONGER_ADMIN.to_owned()),
            page => Ok(page),
        },
    }
}

/// What the Worker's answer to the request route means.
pub fn read_request(status: u16, body: &str) -> Result<MyRequest, String> {
    match status {
        409 => Err("You already have access. Reload the page.".to_owned()),
        _ => read_any(status, body),
    }
}

fn read_any<T: DeserializeOwned>(status: u16, body: &str) -> Result<T, String> {
    match status {
        200 => serde_json::from_str(body).map_err(|_| UNEXPECTED.to_owned()),
        401 => Err("Your sign-in has run out. Reload the page to sign in again.".to_owned()),
        400 | 503 => Err(serde_json::from_str::<ErrorBody>(body)
            .map_or_else(|_| UNEXPECTED.to_owned(), |e| capitalized(&e.error))),
        _ => Err(UNEXPECTED.to_owned()),
    }
}

const UNEXPECTED: &str = "The app's server didn't answer as expected. Try again in a minute.";

#[cfg(test)]
pub(super) mod pretend_worker;

fn capitalized(text: &str) -> String {
    let mut chars = text.chars();
    let mut out: String = chars.next().map_or_default(|c| c.to_uppercase().collect());
    out.push_str(chars.as_str());
    if !out.ends_with('.') {
        out.push('.');
    }
    out
}

/// `GET` without a body, `POST` with one (empty for becoming an admin).
#[cfg(target_arch = "wasm32")]
async fn send(url: &str, token: &str, body: Option<String>) -> Result<(u16, String), String> {
    let client = reqwest::Client::new();
    let request = match body {
        None => client.get(url),
        Some(body) => client
            .post(url)
            .header("content-type", "application/json")
            .body(body),
    };
    let response = request
        .bearer_auth(token)
        .send()
        .await
        .map_err(|_| "The app's server can't be reached. Check your connection.".to_owned())?;
    let status = response.status().as_u16();
    let body = response.text().await.unwrap_or_default();
    Ok((status, body))
}

#[cfg(test)]
#[allow(clippy::unused_async)] // The same signature as in the browser.
async fn send(url: &str, token: &str, body: Option<String>) -> Result<(u16, String), String> {
    pretend_worker::send(url, token, body)
}

#[cfg(all(not(target_arch = "wasm32"), not(test)))]
#[allow(clippy::unused_async)] // The same signature as in the browser.
async fn send(_url: &str, _token: &str, _body: Option<String>) -> Result<(u16, String), String> {
    Err("This page talks to the app's server only in a browser.".to_owned())
}

/// `GET` one of the flags routes, or `POST` `action` there, and read the
/// page it answers. `forbidden` is what a 403 means on that page.
pub async fn call_json<T: DeserializeOwned, A: serde::Serialize>(
    url: &str,
    token: &str,
    action: Option<&A>,
    forbidden: &str,
) -> Result<T, String> {
    let body = match action {
        Some(action) => Some(serde_json::to_string(action).map_err(|_| UNEXPECTED.to_owned())?),
        None => None,
    };
    let (status, body) = send(url, token, body).await?;
    read_page(status, &body, forbidden)
}

/// What the Worker's answer to a flags route means.
pub fn read_page<T: DeserializeOwned>(
    status: u16,
    body: &str,
    forbidden: &str,
) -> Result<T, String> {
    match status {
        403 => Err(forbidden.to_owned()),
        _ => read_any(status, body),
    }
}

/// Reads the account's state, or asks for `action` (decision 0008).
pub async fn call_account(
    sign_in: &SignIn,
    action: Option<account::Action>,
) -> Result<AccountState, Refused> {
    let failed = |error: String| Refused {
        error,
        sign_in_again: false,
    };
    let body = action.and_then(|a| serde_json::to_string(&super::account::ask(sign_in, a)).ok());
    let (status, body) = send(&sign_in.url, &sign_in.access_token, body)
        .await
        .map_err(failed)?;
    if status == 200 {
        return serde_json::from_str(&body).map_err(|_| failed(UNEXPECTED.to_owned()));
    }
    Err(serde_json::from_str(&body).unwrap_or_else(|_| failed(UNEXPECTED.to_owned())))
}
