//! Asking Cued's Worker, which is on the page's own address.

use cued_wire::{DAY_HEADER, Problem};
use dioxus::prelude::*;
use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::session::{Session, use_sign};

/// Why nothing came back.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Failed {
    /// The sign-in is over.
    SignedOut,
    /// In words to show.
    Said(String),
}

const NO_ANSWER: &str = "Cued can't be reached. Check your connection and try again.";

/// What a status and a body mean.
fn read<T: DeserializeOwned>(status: u16, body: &str) -> Result<T, Failed> {
    let unreadable = || Failed::Said("Something went wrong. Try again.".into());
    match status {
        200 => serde_json::from_str(body).map_err(|_| unreadable()),
        401 => Err(Failed::SignedOut),
        _ => Err(serde_json::from_str::<Problem>(body)
            .map_or_else(|_| unreadable(), |said| Failed::Said(said.problem))),
    }
}

/// The day it is here, for the Worker to know what is out and when
/// something was watched.
fn today() -> String {
    chrono::Local::now().format("%Y-%m-%d").to_string()
}

pub fn origin() -> String {
    #[cfg(target_arch = "wasm32")]
    return auth_sdk::web::fetch_origin_from_browser().unwrap_or_default();
    #[cfg(not(target_arch = "wasm32"))]
    String::new()
}

fn address(path: &str) -> Result<reqwest::Url, Failed> {
    let url = format!("{}{path}", origin());
    reqwest::Url::parse(&url).map_err(|_| Failed::Said(NO_ANSWER.into()))
}

/// Calls for the person signed in now.
#[derive(Clone, Copy, PartialEq)]
pub struct Api {
    session: ReadSignal<Session>,
}

pub fn use_api() -> Api {
    let session = use_sign().session;
    Api { session }
}

impl Api {
    /// Reading the token here also asks again after a sign-in.
    fn token(self) -> Result<String, Failed> {
        match &*self.session.read() {
            Session::In { token, .. } => Ok(token.clone()),
            _ => Err(Failed::SignedOut),
        }
    }

    pub async fn get<T: DeserializeOwned>(self, path: &str) -> Result<T, Failed> {
        self.send(reqwest::Method::GET, path, None).await
    }

    /// The answer as it came, to save as a file.
    pub async fn text(self, path: &str) -> Result<String, Failed> {
        let (status, body) = self.ask(reqwest::Method::GET, address(path)?, None).await?;
        read::<serde::de::IgnoredAny>(status, &body)?;
        Ok(body)
    }

    /// `GET` with `q`, which the client writes into the address.
    pub async fn search<T: DeserializeOwned>(self, words: &str) -> Result<T, Failed> {
        let base = format!("{}/api/search", origin());
        let mut url = reqwest::Url::parse(&base).map_err(|_| Failed::Said(NO_ANSWER.into()))?;
        url.query_pairs_mut().append_pair("q", words);
        self.fetch(reqwest::Method::GET, url, None).await
    }

    pub async fn post(self, path: &str, body: &impl Serialize) -> Result<(), Failed> {
        let body = serde_json::to_string(body).unwrap_or_default();
        self.change(reqwest::Method::POST, path, Some(body)).await
    }

    /// [`Api::post`], for an answer that says something.
    pub async fn post_for<T: DeserializeOwned>(
        self,
        path: &str,
        body: &impl Serialize,
    ) -> Result<T, Failed> {
        let body = serde_json::to_string(body).unwrap_or_default();
        self.send(reqwest::Method::POST, path, Some(body)).await
    }

    pub async fn delete(self, path: &str) -> Result<(), Failed> {
        self.change(reqwest::Method::DELETE, path, None).await
    }

    async fn change(
        self,
        method: reqwest::Method,
        path: &str,
        body: Option<String>,
    ) -> Result<(), Failed> {
        let _: serde_json::Value = self.send(method, path, body).await?;
        Ok(())
    }

    async fn send<T: DeserializeOwned>(
        self,
        method: reqwest::Method,
        path: &str,
        body: Option<String>,
    ) -> Result<T, Failed> {
        self.fetch(method, address(path)?, body).await
    }

    #[expect(
        clippy::disallowed_types,
        reason = "calls Cued's own Worker, on the page's own address"
    )]
    async fn ask(
        self,
        method: reqwest::Method,
        url: reqwest::Url,
        body: Option<String>,
    ) -> Result<(u16, String), Failed> {
        let mut request = reqwest::Client::new()
            .request(method, url)
            .bearer_auth(self.token()?)
            .header(DAY_HEADER, today());
        if let Some(body) = body {
            request = request
                .header("content-type", "application/json")
                .body(body);
        }
        let no_answer = |_| Failed::Said(NO_ANSWER.into());
        let response = request.send().await.map_err(no_answer)?;
        let status = response.status().as_u16();
        Ok((status, response.text().await.map_err(no_answer)?))
    }

    async fn fetch<T: DeserializeOwned>(
        self,
        method: reqwest::Method,
        url: reqwest::Url,
        body: Option<String>,
    ) -> Result<T, Failed> {
        let (status, body) = self.ask(method, url, body).await?;
        read(status, &body)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_answer_is_the_data_or_words_to_show() {
        assert_eq!(read::<u8>(200, "7"), Ok(7));
        assert_eq!(read::<u8>(401, "{}"), Err(Failed::SignedOut));
        let said = |words: &str| Err(Failed::Said(words.into()));
        let busy = r#"{"problem":"TVmaze isn't answering right now."}"#;
        assert_eq!(
            read::<u8>(503, busy),
            said("TVmaze isn't answering right now.")
        );
        let wrong = "Something went wrong. Try again.";
        assert_eq!(read::<u8>(500, "<html>"), said(wrong));
        assert_eq!(read::<u8>(200, "<html>"), said(wrong));
    }
}
