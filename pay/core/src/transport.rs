use std::fmt;

/// A vendor API key. It can't be printed, logged or serialized by mistake:
/// `Debug` shows only that it is redacted, and there is no `Display`.
#[derive(Clone)]
pub struct SecretKey(String);

impl SecretKey {
    #[must_use]
    pub fn new(key: impl Into<String>) -> Self {
        Self(key.into())
    }

    /// The value, for the one place that sends it: the `Authorization`
    /// header.
    #[must_use]
    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for SecretKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SecretKey(redacted)")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Method {
    Get,
    Post,
}

/// A request an adapter asks the caller to send. Its `Debug` hides the
/// `Authorization` header, so logging a request never logs a key.
#[derive(Clone, PartialEq, Eq)]
pub struct HttpRequest {
    pub method: Method,
    pub url: String,
    pub headers: Vec<(String, String)>,
    /// A form-encoded or JSON body; empty for GET.
    pub body: String,
}

impl HttpRequest {
    /// The header's value, matched case-insensitively.
    #[must_use]
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(n, _)| n.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    }
}

impl fmt::Debug for HttpRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let headers: Vec<(&str, &str)> = self
            .headers
            .iter()
            .map(|(n, v)| {
                if n.eq_ignore_ascii_case("authorization") {
                    (n.as_str(), "redacted")
                } else {
                    (n.as_str(), v.as_str())
                }
            })
            .collect();
        f.debug_struct("HttpRequest")
            .field("method", &self.method)
            .field("url", &self.url)
            .field("headers", &headers)
            .field("body", &self.body)
            .finish()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpResponse {
    pub status: u16,
    pub body: String,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("could not reach the payment vendor: {0}")]
pub struct TransportError(pub String);

/// Sends one HTTP request. The portal implements it with the Worker
/// `fetch`; tests answer from recorded fixtures. Keeping I/O out of the
/// adapters keeps them free of any runtime and buildable for
/// `wasm32-unknown-unknown`.
#[allow(async_fn_in_trait)]
pub trait Transport {
    /// # Errors
    /// When the request can't be sent or no answer comes back.
    async fn send(&self, request: HttpRequest) -> Result<HttpResponse, TransportError>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_never_print() {
        let key = SecretKey::new("rk_live_abc");
        assert_eq!(format!("{key:?}"), "SecretKey(redacted)");
        assert_eq!(key.expose(), "rk_live_abc");
    }

    #[test]
    fn headers_match_any_case() {
        let r = HttpRequest {
            method: Method::Get,
            url: String::new(),
            headers: vec![("Stripe-Version".into(), "v".into())],
            body: String::new(),
        };
        assert_eq!(r.header("stripe-version"), Some("v"));
        assert_eq!(r.header("x"), None);
    }
}
