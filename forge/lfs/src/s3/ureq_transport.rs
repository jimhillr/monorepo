//! A blocking native [`Transport`] on `ureq` (rustls on aws-lc-rs, so TLS
//! is hybrid post-quantum; security rule 6). Each call blocks its thread;
//! the self-hosted seat runs one request per thread.

use std::io::Read;
use std::time::{SystemTime, UNIX_EPOCH};

use ureq::http;

use super::{HttpRequest, HttpResponse, Transport};

/// A boxed reader, the body type both ways.
pub type Reader = Box<dyn Read + Send>;

/// The `ureq` transport.
#[derive(Debug)]
pub struct UreqTransport {
    #[expect(
        clippy::disallowed_types,
        reason = "effect: the S3 backend's outbound requests to the configured bucket"
    )]
    agent: ureq::Agent,
}

impl UreqTransport {
    /// A transport that returns every HTTP status as a response.
    #[expect(
        clippy::disallowed_types,
        reason = "effect: builds the agent for outbound S3 requests"
    )]
    pub fn new() -> Self {
        let config = ureq::Agent::config_builder()
            .http_status_as_error(false)
            .build();
        Self {
            agent: ureq::Agent::new_with_config(config),
        }
    }
}

impl Default for UreqTransport {
    fn default() -> Self {
        Self::new()
    }
}

impl Transport for UreqTransport {
    type Body = Reader;
    type Download = Reader;

    fn now_unix(&self) -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_secs())
    }

    async fn send(&self, request: HttpRequest<Reader>) -> Result<HttpResponse<Reader>, String> {
        let mut builder = http::Request::builder()
            .method(request.method)
            .uri(&request.url);
        for (name, value) in &request.headers {
            builder = builder.header(name, value);
        }
        let response = match request.body {
            Some((_, body)) => builder
                .body(ureq::SendBody::from_owned_reader(body))
                .map_err(|e| e.to_string())
                .and_then(|req| self.agent.run(req).map_err(|e| e.to_string()))?,
            None => builder
                .body(())
                .map_err(|e| e.to_string())
                .and_then(|req| self.agent.run(req).map_err(|e| e.to_string()))?,
        };
        let status = response.status().as_u16();
        let content_length = response
            .headers()
            .get(http::header::CONTENT_LENGTH)
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.parse().ok());
        let body: Reader = Box::new(response.into_body().into_reader());
        Ok(HttpResponse {
            status,
            content_length,
            body,
        })
    }

    async fn read_all(&self, mut body: Reader) -> Result<Vec<u8>, String> {
        let mut bytes = Vec::new();
        body.read_to_end(&mut bytes).map_err(|e| e.to_string())?;
        Ok(bytes)
    }
}
