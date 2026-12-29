//! Calls to the Worker's learners and guardian routes. In the browser it uses reqwest
//! (fetch); the native app sends them itself (`src/native/servers.rs`).

use serde::de::DeserializeOwned;

/// `GET` (`body` `None`) or `POST` `body` to `url` with the expert's
/// `token`, and read the answer. The error is a sentence for the expert.
pub async fn call<T: DeserializeOwned>(
    url: &str,
    token: &str,
    body: Option<String>,
) -> Result<T, String> {
    let (status, body) = send(url, token, body).await?;
    read(status, &body)
}

/// What the Worker's answer means.
pub fn read<T: DeserializeOwned>(status: u16, body: &str) -> Result<T, String> {
    #[derive(serde::Deserialize)]
    struct ErrorBody {
        error: String,
    }
    match status {
        200 => serde_json::from_str(body).map_err(|_| UNEXPECTED.to_owned()),
        401 => Err("Your sign-in has run out. Reload the page to sign in again.".to_owned()),
        400 | 403 | 404 | 413 | 503 => Err(serde_json::from_str::<ErrorBody>(body)
            .map_or_else(|_| UNEXPECTED.to_owned(), |e| sentence(&e.error))),
        _ => Err(UNEXPECTED.to_owned()),
    }
}

const UNEXPECTED: &str = "The app's server didn't answer as expected. Try again in a minute.";

fn sentence(text: &str) -> String {
    let mut chars = text.chars();
    let mut out: String = chars
        .next()
        .map_or_else(String::new, |c| c.to_uppercase().collect());
    out.push_str(chars.as_str());
    if !out.ends_with('.') {
        out.push('.');
    }
    out
}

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

#[cfg(feature = "native")]
use crate::native::servers::call as send;

#[cfg(not(any(target_arch = "wasm32", feature = "native")))]
#[allow(clippy::unused_async)] // The same signature as in the browser.
async fn send(_url: &str, _token: &str, _body: Option<String>) -> Result<(u16, String), String> {
    Err("This page isn't in a browser or the app.".to_owned())
}
