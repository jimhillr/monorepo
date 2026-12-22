//! The browser reader for per-user flags and personas
//! ([auth_sdk decision 0007](../docs/decisions/0007-per-user-flags-and-personas.md)
//! item 2): an app rendered in the browser asks `GET /v1/flags` on its
//! product's API host once per session, with the signed-in token, and
//! gets the same choices the edge gets.
//!
//! - **Declared at build time.** The app's `build.rs` turns its
//!   `authz/flags.toml` into `DECLARED` and `READER` with
//!   `auth_sdk_authz::flags::codegen::rust_for`. With no flags, `READER`
//!   is [`NoFlags`], which never calls anything, so the request code is
//!   never instantiated and a flagless app makes zero calls (standards
//!   decision 0018 amendment of 2026-12-13, item 4).
//! - **Read once, held for the session.** [`ApiReader::load`] keeps the
//!   answer in memory for the token it was read with: a new token (sign-in,
//!   sign-out, another account) reads again, and [`ApiReader::forget`]
//!   drops it (after the persona switcher turns a persona on or off).
//! - **Fails closed.** Any request error, any status but 2xx, or an answer
//!   of the wrong shape gives every flag its code default. A flag the
//!   answer leaves out, or gives a choice the app doesn't declare, gets its
//!   default; flags the app doesn't declare are ignored.

use std::sync::{Mutex, PoisonError};

use serde_json::Value;

/// One flag an app declares: its key, its choices and its code default,
/// from `authz/flags.toml`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Declared {
    pub key: &'static str,
    pub choices: &'static [&'static str],
    pub default: &'static str,
}

/// The route on the product's API host, as `auth_sdk_authz::flags::api::PATH`.
pub const PATH: &str = "/v1/flags";

/// Why an answer couldn't be read. The reader turns any of them into the
/// code defaults; they are returned only by [`Choices::parse`].
#[derive(Debug, Clone, thiserror::Error, PartialEq, Eq)]
pub enum FlagsError {
    #[error("flags request failed: {0}")]
    Request(String),
    #[error("flags request answered HTTP {0}")]
    Status(u16),
    #[error("flags answer has the wrong shape: {0}")]
    Shape(&'static str),
}

/// A persona the person has turned on for themselves, for the banner.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Persona {
    pub key: String,
    /// Such as "New fan".
    pub name: String,
    /// The sample-data set it runs on, if any.
    pub sample: Option<String>,
    /// When it ends by itself, in seconds since the Unix epoch.
    pub expires_at: u64,
}

/// One person's choice for every declared flag, and their persona.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Choices {
    declared: &'static [Declared],
    picked: Vec<&'static str>,
    persona: Option<Persona>,
}

impl Choices {
    /// Every flag at its code default, as on any failure.
    #[must_use]
    pub fn defaults(declared: &'static [Declared]) -> Self {
        Self {
            declared,
            picked: declared.iter().map(|d| d.default).collect(),
            persona: None,
        }
    }

    /// Reads a `GET /v1/flags` body, as `auth_sdk_authz::flags::api::body`
    /// writes it.
    ///
    /// # Errors
    ///
    /// [`FlagsError::Shape`] when it isn't that JSON.
    pub fn parse(declared: &'static [Declared], body: &str) -> Result<Self, FlagsError> {
        let answer: Value =
            serde_json::from_str(body).map_err(|_| FlagsError::Shape("not JSON"))?;
        let flags = answer
            .get("flags")
            .and_then(Value::as_object)
            .ok_or(FlagsError::Shape("no flags object"))?;
        let mut choices = Self::defaults(declared);
        for (picked, flag) in choices.picked.iter_mut().zip(declared) {
            let Some(given) = flags.get(flag.key) else {
                continue;
            };
            let given = given
                .as_str()
                .ok_or(FlagsError::Shape("a choice isn't a string"))?;
            if let Some(choice) = flag.choices.iter().find(|c| **c == given) {
                *picked = choice;
            }
        }
        choices.persona = match answer.get("persona") {
            None | Some(Value::Null) => None,
            Some(p) => Some(persona(p)?),
        };
        Ok(choices)
    }

    /// [`Choices::parse`], failing closed to the code defaults.
    #[must_use]
    pub fn read(declared: &'static [Declared], body: &str) -> Self {
        Self::parse(declared, body).unwrap_or_else(|e| {
            tracing::warn!("using the code defaults for flags: {e}");
            Self::defaults(declared)
        })
    }

    /// The choice for `key`, or `None` when the app doesn't declare it.
    #[must_use]
    pub fn choice(&self, key: &str) -> Option<&'static str> {
        self.declared
            .iter()
            .position(|d| d.key == key)
            .map(|i| self.picked[i])
    }

    /// Whether `key` is set to `choice`, such as `is("sponsor", "on")`.
    #[must_use]
    pub fn is(&self, key: &str, choice: &str) -> bool {
        self.choice(key) == Some(choice)
    }

    /// The turned-on persona, for the banner.
    #[must_use]
    pub fn persona(&self) -> Option<&Persona> {
        self.persona.as_ref()
    }
}

fn persona(p: &Value) -> Result<Persona, FlagsError> {
    let text = |field: &str| p.get(field).and_then(Value::as_str).map(str::to_owned);
    Ok(Persona {
        key: text("key").ok_or(FlagsError::Shape("persona has no key"))?,
        name: text("name").ok_or(FlagsError::Shape("persona has no name"))?,
        sample: match p.get("sample") {
            None | Some(Value::Null) => None,
            Some(s) => Some(
                s.as_str()
                    .ok_or(FlagsError::Shape("persona sample isn't a string"))?
                    .to_owned(),
            ),
        },
        expires_at: p
            .get("expires_at")
            .and_then(Value::as_u64)
            .ok_or(FlagsError::Shape("persona has no expires_at"))?,
    })
}

/// What `READER` is for an app that declares no flags: every call gives
/// no choices and touches nothing.
#[derive(Debug, Clone, Copy, Default)]
pub struct NoFlags;

impl NoFlags {
    /// No choices, no call.
    #[allow(clippy::unused_async, reason = "the same call as ApiReader::load")]
    pub async fn load(&self, _api: &str, _token: Option<&str>) -> Choices {
        Choices::defaults(&[])
    }

    /// Nothing is held.
    pub fn forget(&self) {}
}

/// What `READER` is for an app that declares flags: reads `GET /v1/flags`
/// once and holds the answer for the session.
#[derive(Debug)]
pub struct ApiReader {
    declared: &'static [Declared],
    held: Mutex<Option<Held>>,
}

#[derive(Debug)]
struct Held {
    token: Option<String>,
    choices: Choices,
}

impl ApiReader {
    /// A reader for `declared`, holding nothing yet.
    #[must_use]
    pub const fn new(declared: &'static [Declared]) -> Self {
        Self {
            declared,
            held: Mutex::new(None),
        }
    }

    /// The person's choices: held ones when `token` is the one they were
    /// read with, else one `GET {api}/v1/flags` (with `token` as a bearer
    /// token when signed in), failing closed to the code defaults. `api`
    /// is the product's API origin, such as
    /// `https://api.bear-down.jimhillr.com`.
    pub async fn load(&self, api: &str, token: Option<&str>) -> Choices {
        self.load_with(api, token, fetch).await
    }

    /// Drops the held answer, so the next [`ApiReader::load`] reads again.
    pub fn forget(&self) {
        *self.held.lock().unwrap_or_else(PoisonError::into_inner) = None;
    }

    async fn load_with<F, Fut>(&self, api: &str, token: Option<&str>, get: F) -> Choices
    where
        F: FnOnce(String, Option<String>) -> Fut,
        Fut: Future<Output = Result<String, FlagsError>>,
    {
        if let Some(held) = self
            .held
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .as_ref()
            .filter(|h| h.token.as_deref() == token)
        {
            return held.choices.clone();
        }
        let url = format!("{}{PATH}", api.trim_end_matches('/'));
        let choices = match get(url, token.map(str::to_owned)).await {
            Ok(body) => Choices::read(self.declared, &body),
            Err(e) => {
                tracing::warn!("using the code defaults for flags: {e}");
                Choices::defaults(self.declared)
            }
        };
        *self.held.lock().unwrap_or_else(PoisonError::into_inner) = Some(Held {
            token: token.map(str::to_owned),
            choices: choices.clone(),
        });
        choices
    }
}

/// One `GET` with the browser's fetch on wasm32 (reqwest elsewhere).
async fn fetch(url: String, token: Option<String>) -> Result<String, FlagsError> {
    let client = crate::flow::http_client().map_err(|e| FlagsError::Request(e.to_string()))?;
    let mut request = client.get(url);
    if let Some(token) = token {
        request = request.bearer_auth(token);
    }
    let response = request
        .send()
        .await
        .map_err(|e| FlagsError::Request(e.to_string()))?;
    let status = response.status();
    if !status.is_success() {
        return Err(FlagsError::Status(status.as_u16()));
    }
    response
        .text()
        .await
        .map_err(|e| FlagsError::Request(e.to_string()))
}

#[cfg(test)]
mod tests;
