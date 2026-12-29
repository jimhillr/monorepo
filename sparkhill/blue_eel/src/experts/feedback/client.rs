//! Calls to the Worker's feedback and questions routes. In the browser it uses reqwest
//! (fetch); the native app sends them itself (`src/native/servers.rs`).

use serde::Serialize;
use serde::de::DeserializeOwned;

/// `GET` the page (the notes or the questions), or `POST` `action` and get
/// the page after it. The error is a sentence for the expert.
pub async fn call<T: DeserializeOwned, A: Serialize>(
    url: &str,
    token: &str,
    action: Option<&A>,
) -> Result<T, String> {
    let body = match action {
        Some(action) => Some(serde_json::to_string(action).map_err(|_| UNEXPECTED.to_owned())?),
        None => None,
    };
    let (status, body) = send(url, token, body).await?;
    read(status, &body)
}

/// What the Worker's answer means.
pub fn read<T: DeserializeOwned>(status: u16, body: &str) -> Result<T, String> {
    match status {
        200 => serde_json::from_str(body).map_err(|_| UNEXPECTED.to_owned()),
        401 => Err("Your sign-in has run out. Reload the page to sign in again.".to_owned()),
        400 | 403 | 404 | 409 | 503 => Err(serde_json::from_str::<ErrorBody>(body)
            .map_or_else(|_| UNEXPECTED.to_owned(), |e| sentence(&e.error))),
        _ => Err(UNEXPECTED.to_owned()),
    }
}

#[derive(serde::Deserialize)]
struct ErrorBody {
    error: String,
}

const UNEXPECTED: &str = "The app's server didn't answer as expected. Try again in a minute.";

/// `text` with a capital first letter and a full stop.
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
pub async fn send(url: &str, token: &str, body: Option<String>) -> Result<(u16, String), String> {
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
pub use crate::native::servers::call as send;

#[cfg(not(any(target_arch = "wasm32", feature = "native")))]
#[allow(clippy::unused_async)] // The same signature as in the browser.
pub async fn send(
    _url: &str,
    _token: &str,
    _body: Option<String>,
) -> Result<(u16, String), String> {
    Err("This page isn't in a browser or the app.".to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::experts::feedback::wire::FeedbackPage;

    fn read(status: u16, body: &str) -> Result<FeedbackPage, String> {
        super::read(status, body)
    }

    #[test]
    fn answers_become_notes_or_a_sentence() {
        assert!(read(200, r#"{"notes":[],"may_set_state":false}"#).is_ok());
        assert_eq!(
            read(400, r#"{"error":"write something first"}"#),
            Err("Write something first.".to_owned())
        );
        assert!(read(401, "").is_err_and(|e| e.contains("Reload")));
        assert_eq!(read(500, "boom"), Err(UNEXPECTED.to_owned()));
        assert_eq!(read(200, "not json"), Err(UNEXPECTED.to_owned()));
    }
}
