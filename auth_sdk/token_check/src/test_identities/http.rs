//! A plain HTTP/1.1 client for `http://127.0.0.1` only: enough to call a
//! Worker under `wrangler dev` without an HTTP crate. Anything but a
//! loopback `http://` URL is refused, so the persona flow can never be
//! pointed at anything Cloudflare runs (performance rule PERF-201).

use std::fmt::Write as _;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::time::Duration;

use super::Error;

/// An answer: the status and the body.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Response {
    pub status: u16,
    pub body: String,
}

/// The host, port and path of a loopback `http://` URL.
fn split(url: &str) -> Result<(&str, u16, &str), Error> {
    let refuse = || {
        Error::new(format!(
            "test personas only call http://127.0.0.1 or http://localhost, never {url:?} (PERF-201)"
        ))
    };
    let rest = url.strip_prefix("http://").ok_or_else(refuse)?;
    let (authority, path) = match rest.find('/') {
        Some(i) => (&rest[..i], &rest[i..]),
        None => (rest, "/"),
    };
    let (host, port) = match authority.rsplit_once(':') {
        Some((host, port)) => (host, port.parse().map_err(|_| refuse())?),
        None => (authority, 80),
    };
    if host != "127.0.0.1" && host != "localhost" {
        return Err(refuse());
    }
    Ok((host, port, path))
}

/// Sends one request to a loopback URL and reads the whole answer.
///
/// # Errors
///
/// A URL that isn't loopback `http://`, or the connection failing.
pub fn request(
    method: &str,
    url: &str,
    headers: &[(String, String)],
    body: &str,
) -> Result<Response, Error> {
    let (host, port, path) = split(url)?;
    let mut stream = TcpStream::connect((host, port))?;
    stream.set_read_timeout(Some(Duration::from_secs(30)))?;
    let mut head =
        format!("{method} {path} HTTP/1.1\r\nHost: {host}:{port}\r\nConnection: close\r\n");
    for (name, value) in headers {
        let _ = write!(head, "{name}: {value}\r\n");
    }
    if !body.is_empty() {
        head.push_str("Content-Type: application/json\r\n");
    }
    let _ = write!(head, "Content-Length: {}\r\n\r\n", body.len());
    head.push_str(body);
    stream.write_all(head.as_bytes())?;
    let mut raw = Vec::new();
    stream.read_to_end(&mut raw)?;
    let text = String::from_utf8_lossy(&raw).into_owned();
    let status = text
        .split_whitespace()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .ok_or_else(|| Error::new(format!("{method} {url}: no status line")))?;
    let (head, body) = text.split_once("\r\n\r\n").unwrap_or((&text, ""));
    let chunked = head
        .lines()
        .any(|l| l.to_ascii_lowercase().replace(' ', "") == "transfer-encoding:chunked");
    let body = if chunked {
        dechunk(body)
    } else {
        body.to_owned()
    };
    Ok(Response { status, body })
}

/// The body of a `Transfer-Encoding: chunked` answer.
fn dechunk(mut raw: &str) -> String {
    let mut out = String::new();
    while let Some((size, rest)) = raw.split_once("\r\n") {
        let Ok(size) = usize::from_str_radix(size.trim(), 16) else {
            break;
        };
        if size == 0 || rest.len() < size {
            break;
        }
        out.push_str(&rest[..size]);
        raw = rest[size..].trim_start_matches("\r\n");
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_loopback_http_is_called() {
        assert_eq!(
            split("http://127.0.0.1:8787/api/x"),
            Ok(("127.0.0.1", 8787, "/api/x"))
        );
        assert_eq!(split("http://localhost:9"), Ok(("localhost", 9, "/")));
        for url in [
            "https://127.0.0.1:8787/",
            "http://manage.blue-eel.jimhillr.com/",
            "http://jimhillr-www.pages.dev/",
            "http://127.0.0.1.example.com/",
        ] {
            assert!(split(url).is_err(), "{url}");
        }
    }

    #[test]
    fn a_chunked_body_is_joined() {
        assert_eq!(dechunk("4\r\nWiki\r\n5\r\npedia\r\n0\r\n\r\n"), "Wikipedia");
    }
}
