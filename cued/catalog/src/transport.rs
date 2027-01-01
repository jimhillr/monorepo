//! What the adapters ask the caller to send, so they need no runtime of
//! their own and build for `wasm32-unknown-unknown`.

use crate::{Limit, Source};

/// A GET request to a title source.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Request {
    pub url: String,
    pub headers: Vec<(&'static str, String)>,
}

/// What a source answered.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Response {
    pub status: u16,
    /// The `Retry-After` header as it came, if there was one.
    pub retry_after: Option<String>,
    pub body: String,
}

/// The request got no answer.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("no answer: {0}")]
pub struct NoAnswer(pub String);

/// Waits for a turn and sends one request. Cued's Worker implements it with `fetch`; tests answer
/// from the files in `tests/data/`.
#[allow(async_fn_in_trait)]
pub trait Transport {
    /// Waits until one more request to `source` stays inside `limit`,
    /// counting every request any copy of the app has sent.
    ///
    /// # Errors
    ///
    /// Too many are waiting already: how many seconds to stay away.
    async fn turn(&self, source: Source, limit: Limit) -> Result<(), u64>;

    /// # Errors
    ///
    /// When the request can't be sent or no answer comes back.
    async fn send(&self, request: Request) -> Result<Response, NoAnswer>;
}
