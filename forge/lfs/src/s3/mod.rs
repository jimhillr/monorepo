//! A [`Store`] on any S3-compatible service through SigV4: Backblaze B2 for
//! the second SaaS seat and Garage for the self-hosted one (forge decision
//! 0021 point 9).
//!
//! Uploads are signed with the LFS object ID as `x-amz-content-sha256`, so
//! the S3 service itself hashes the body and refuses to keep it when it
//! does not match; bytes are streamed, never held in memory. The HTTP
//! client is a [`Transport`], so the same code runs natively (the `ureq`
//! feature) or, later, over a Worker's `fetch`.

pub mod sigv4;
#[cfg(feature = "ureq")]
pub mod ureq_transport;

use std::future::Future;

use crate::Oid;
use crate::store::{PutError, Store, StoreError};
pub use sigv4::Credentials;

/// One HTTP request for a [`Transport`] to send.
#[derive(Debug)]
pub struct HttpRequest<B> {
    /// `GET`, `HEAD`, `PUT`.
    pub method: &'static str,
    /// The full URL.
    pub url: String,
    /// Headers to send (lowercase names), signature included.
    pub headers: Vec<(String, String)>,
    /// The body and its length, for uploads.
    pub body: Option<(u64, B)>,
}

/// What came back.
#[derive(Debug)]
pub struct HttpResponse<D> {
    /// HTTP status.
    pub status: u16,
    /// `Content-Length`, when sent.
    pub content_length: Option<u64>,
    /// The body.
    pub body: D,
}

/// An HTTP client.
pub trait Transport {
    /// Upload bodies.
    type Body;
    /// Response bodies.
    type Download;

    /// Seconds since the Unix epoch, for the signature date.
    fn now_unix(&self) -> u64;

    /// Sends one request. `Err` only when no response came back.
    fn send(
        &self,
        request: HttpRequest<Self::Body>,
    ) -> impl Future<Output = Result<HttpResponse<Self::Download>, String>>;

    /// Reads a (small) response body whole, for errors and listings.
    fn read_all(&self, body: Self::Download) -> impl Future<Output = Result<Vec<u8>, String>>;
}

/// Where the bucket is.
#[derive(Clone, Debug)]
pub struct S3Config {
    /// `https://s3.us-west-004.backblazeb2.com` or `http://127.0.0.1:3900`.
    pub endpoint: String,
    /// The bucket; requests use path style, `<endpoint>/<bucket>/<key>`.
    pub bucket: String,
    /// The signing region (`garage` for Garage's default, `auto` for R2).
    pub region: String,
    /// The access key.
    pub credentials: Credentials,
}

/// An S3 bucket as a [`Store`].
#[derive(Debug)]
pub struct S3Store<T> {
    config: S3Config,
    host: String,
    transport: T,
}

/// SHA-256 of an empty body, signed on requests without one.
const EMPTY_SHA256: &str = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";

impl<T: Transport> S3Store<T> {
    /// A store over `transport`. Refuses an endpoint that is not
    /// `http(s)://host[:port]` and a bucket name S3 would not accept.
    pub fn new(config: S3Config, transport: T) -> Result<Self, String> {
        let host = config
            .endpoint
            .strip_prefix("https://")
            .or_else(|| config.endpoint.strip_prefix("http://"))
            .filter(|h| !h.is_empty() && !h.contains('/'))
            .ok_or_else(|| format!("S3 endpoint must be http(s)://host: {}", config.endpoint))?
            .to_owned();
        let bucket_ok = (3..=63).contains(&config.bucket.len())
            && config
                .bucket
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'.');
        if !bucket_ok {
            return Err(format!("not an S3 bucket name: {}", config.bucket));
        }
        Ok(Self {
            config,
            host,
            transport,
        })
    }

    fn request(
        &self,
        method: &'static str,
        key: Option<&str>,
        query: &[(String, String)],
        extra: Vec<(String, String)>,
        payload_sha256: &str,
        body: Option<(u64, T::Body)>,
    ) -> HttpRequest<T::Body> {
        let path = match key {
            Some(key) => format!("/{}/{}", self.config.bucket, sigv4::uri_encode(key, false)),
            None => format!("/{}", self.config.bucket),
        };
        let amz_date = sigv4::amz_date(self.transport.now_unix());
        let mut headers = sigv4::sign(
            &self.config.credentials,
            &sigv4::Signing {
                method,
                host: &self.host,
                path: &path,
                query,
                headers: &extra,
                payload_sha256,
                amz_date: &amz_date,
                region: &self.config.region,
            },
        );
        headers.extend(extra);
        let query = sigv4::canonical_query(query);
        let url = if query.is_empty() {
            format!("{}{path}", self.config.endpoint)
        } else {
            format!("{}{path}?{query}", self.config.endpoint)
        };
        HttpRequest {
            method,
            url,
            headers,
            body,
        }
    }

    async fn failure(&self, what: &str, response: HttpResponse<T::Download>) -> StoreError {
        let text = self
            .transport
            .read_all(response.body)
            .await
            .map(|b| String::from_utf8_lossy(&b).into_owned())
            .unwrap_or_default();
        let code = xml_values(&text, "Code")
            .into_iter()
            .next()
            .unwrap_or_default();
        StoreError(format!("S3 {what} answered {} {code}", response.status))
    }
}

impl<T: Transport> Store for S3Store<T> {
    type Body = T::Body;
    type Download = T::Download;

    async fn stat(&self, oid: &Oid) -> Result<Option<u64>, StoreError> {
        let request = self.request(
            "HEAD",
            Some(&oid.key()),
            &[],
            Vec::new(),
            EMPTY_SHA256,
            None,
        );
        let response = self.transport.send(request).await.map_err(StoreError)?;
        match response.status {
            200 => response
                .content_length
                .map(Some)
                .ok_or_else(|| StoreError("S3 HEAD sent no Content-Length".to_owned())),
            404 => Ok(None),
            _ => Err(self.failure("HEAD", response).await),
        }
    }

    async fn put(&self, oid: &Oid, size: u64, body: T::Body) -> Result<(), PutError> {
        let extra = vec![("content-length".to_owned(), size.to_string())];
        let request = self.request(
            "PUT",
            Some(&oid.key()),
            &[],
            extra,
            oid.as_str(),
            Some((size, body)),
        );
        let response = self
            .transport
            .send(request)
            .await
            .map_err(|e| PutError::Store(StoreError(e)))?;
        if (200..300).contains(&response.status) {
            return Ok(());
        }
        let status = response.status;
        let text = self
            .transport
            .read_all(response.body)
            .await
            .map(|b| String::from_utf8_lossy(&b).into_owned())
            .unwrap_or_default();
        let code = xml_values(&text, "Code")
            .into_iter()
            .next()
            .unwrap_or_default();
        let message = xml_values(&text, "Message")
            .into_iter()
            .next()
            .unwrap_or_default();
        Err(put_error(status, &code, &message))
    }

    async fn get(&self, oid: &Oid) -> Result<Option<(u64, T::Download)>, StoreError> {
        let request = self.request("GET", Some(&oid.key()), &[], Vec::new(), EMPTY_SHA256, None);
        let response = self.transport.send(request).await.map_err(StoreError)?;
        match (response.status, response.content_length) {
            (200, Some(size)) => Ok(Some((size, response.body))),
            (200, None) => Err(StoreError("S3 GET sent no Content-Length".to_owned())),
            (404, _) => Ok(None),
            _ => Err(self.failure("GET", response).await),
        }
    }

    async fn used_bytes(&self) -> Result<u64, StoreError> {
        let mut total = 0u64;
        let mut token: Option<String> = None;
        loop {
            let mut query = vec![("list-type".to_owned(), "2".to_owned())];
            if let Some(token) = &token {
                query.push(("continuation-token".to_owned(), token.clone()));
            }
            let request = self.request("GET", None, &query, Vec::new(), EMPTY_SHA256, None);
            let response = self.transport.send(request).await.map_err(StoreError)?;
            if response.status != 200 {
                return Err(self.failure("list", response).await);
            }
            let bytes = self
                .transport
                .read_all(response.body)
                .await
                .map_err(StoreError)?;
            let text = String::from_utf8_lossy(&bytes);
            for size in xml_values(&text, "Size") {
                total = total.saturating_add(size.parse::<u64>().unwrap_or(0));
            }
            let truncated =
                xml_values(&text, "IsTruncated").first().map(String::as_str) == Some("true");
            token = xml_values(&text, "NextContinuationToken")
                .into_iter()
                .next();
            if !truncated || token.is_none() {
                return Ok(total);
            }
        }
    }
}

/// Maps an S3 refusal of an upload. A hash refusal is
/// `XAmzContentSHA256Mismatch` on AWS (and the services copying it); Garage
/// v2.1 answers 400 `InvalidDigest`, "SHA256 checksum verification failed".
fn put_error(status: u16, code: &str, message: &str) -> PutError {
    let lower = message.to_ascii_lowercase();
    let about_hash = code == "XAmzContentSHA256Mismatch"
        || code == "BadDigest"
        || code == "InvalidDigest"
        || lower.contains("sha256")
        || lower.contains("sha-256")
        || lower.contains("checksum");
    let about_size = code == "IncompleteBody" || lower.contains("content-length");
    match (status, about_hash, about_size) {
        (400..=499, true, _) => PutError::HashMismatch,
        (400..=499, false, true) => PutError::SizeMismatch,
        _ => PutError::Store(StoreError(format!("S3 PUT answered {status} {code}"))),
    }
}

/// The text of every `<tag>…</tag>` in `xml`, in order. S3's answers are
/// flat enough that this is all the XML we need.
fn xml_values(xml: &str, tag: &str) -> Vec<String> {
    let open = format!("<{tag}>");
    let close = format!("</{tag}>");
    let mut out = Vec::new();
    let mut rest = xml;
    while let Some(start) = rest.find(&open) {
        rest = &rest[start + open.len()..];
        let Some(end) = rest.find(&close) else { break };
        out.push(unescape(&rest[..end]));
        rest = &rest[end + close.len()..];
    }
    out
}

fn unescape(text: &str) -> String {
    text.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&amp;", "&")
}

#[cfg(test)]
mod pretend_s3;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_listing_values() {
        let xml = "<ListBucketResult><IsTruncated>true</IsTruncated><Contents><Size>5</Size></Contents><Contents><Size>7</Size></Contents><NextContinuationToken>a&amp;b</NextContinuationToken></ListBucketResult>";
        assert_eq!(xml_values(xml, "Size"), vec!["5", "7"]);
        assert_eq!(xml_values(xml, "NextContinuationToken"), vec!["a&b"]);
        assert!(xml_values(xml, "Missing").is_empty());
    }

    #[test]
    fn classifies_upload_refusals() {
        assert_eq!(
            put_error(400, "XAmzContentSHA256Mismatch", ""),
            PutError::HashMismatch
        );
        assert_eq!(put_error(400, "IncompleteBody", ""), PutError::SizeMismatch);
        assert!(matches!(put_error(503, "SlowDown", ""), PutError::Store(_)));
        assert!(matches!(
            put_error(403, "AccessDenied", ""),
            PutError::Store(_)
        ));
    }
}
