//! Calls to the app's Worker. In the browser it uses reqwest (fetch);
//! natively there is no Worker to call, so the page shows why.

use crate::wire::{AccessPage, Action, ErrorBody};

/// `GET` the page, or `POST` `action` and get the page after it. The error
/// is a sentence for the admin.
pub async fn call(url: &str, token: &str, action: Option<&Action>) -> Result<AccessPage, String> {
    let (status, body) = send(url, token, action).await?;
    read(status, &body)
}

/// What the Worker's answer means.
pub fn read(status: u16, body: &str) -> Result<AccessPage, String> {
    match status {
        200 => serde_json::from_str(body).map_err(|_| UNEXPECTED.to_owned()),
        401 => Err("Your sign-in has run out. Reload the page to sign in again.".to_owned()),
        403 => Err("Only the admin can see who has access.".to_owned()),
        400 | 503 => Err(serde_json::from_str::<ErrorBody>(body)
            .map_or_else(|_| UNEXPECTED.to_owned(), |e| capitalized(&e.error))),
        _ => Err(UNEXPECTED.to_owned()),
    }
}

const UNEXPECTED: &str = "The app's server didn't answer as expected. Try again in a minute.";

fn capitalized(text: &str) -> String {
    let mut chars = text.chars();
    let mut out: String = chars.next().map_or_default(|c| c.to_uppercase().collect());
    out.push_str(chars.as_str());
    if !out.ends_with('.') {
        out.push('.');
    }
    out
}

#[cfg(target_arch = "wasm32")]
async fn send(url: &str, token: &str, action: Option<&Action>) -> Result<(u16, String), String> {
    let client = reqwest::Client::new();
    let request = match action {
        None => client.get(url),
        Some(action) => client
            .post(url)
            .header("content-type", "application/json")
            .body(serde_json::to_string(action).map_err(|_| UNEXPECTED.to_owned())?),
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

#[cfg(not(target_arch = "wasm32"))]
#[allow(clippy::unused_async)] // The same signature as in the browser.
async fn send(_url: &str, _token: &str, _action: Option<&Action>) -> Result<(u16, String), String> {
    Err("This page talks to the app's server only in a browser.".to_owned())
}
