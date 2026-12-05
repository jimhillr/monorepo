//! A tiny HTTP layer for host API calls. Requests go through `curl`, which
//! already knows the sandbox proxy and CA bundle, so `chores` needs no TLS
//! stack of its own. The token travels in a curl config read from stdin, so
//! it is never in argv, a file or a remote URL.

use std::fmt::Write as _;
use std::io::Write as _;
use std::process::{Command, Stdio};

use anyhow::{Context, Result, bail};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Method {
    Get,
    Post,
    Put,
    Patch,
    Delete,
}

impl Method {
    pub fn as_str(self) -> &'static str {
        match self {
            Method::Get => "GET",
            Method::Post => "POST",
            Method::Put => "PUT",
            Method::Patch => "PATCH",
            Method::Delete => "DELETE",
        }
    }

    /// Every method but GET changes something on the host and counts
    /// against the write budget.
    pub fn is_write(self) -> bool {
        self != Method::Get
    }
}

#[derive(Clone, Debug)]
pub struct Request {
    pub method: Method,
    pub url: String,
    /// Extra headers, `Name: value`.
    pub headers: Vec<String>,
    pub body: Option<serde_json::Value>,
}

#[derive(Clone, Debug, Default)]
pub struct Response {
    pub status: u16,
    /// Lower-cased header names with their values, from the final response.
    pub headers: Vec<(String, String)>,
    pub body: String,
}

impl Response {
    pub fn header(&self, name: &str) -> Option<&str> {
        let name = name.to_ascii_lowercase();
        self.headers
            .iter()
            .find(|(k, _)| *k == name)
            .map(|(_, v)| v.as_str())
    }

    pub fn json(&self) -> Result<serde_json::Value> {
        serde_json::from_str(&self.body)
            .with_context(|| format!("host answered {} with a body that isn't JSON", self.status))
    }
}

/// Sends one request with the token. Tests swap in a fake.
pub trait Transport {
    fn send(&self, request: &Request, token: &str) -> Result<Response>;
}

pub struct Curl;

impl Transport for Curl {
    fn send(&self, request: &Request, token: &str) -> Result<Response> {
        let dir = std::env::temp_dir().join(format!(
            "jimhillr-forge-{}-{}",
            std::process::id(),
            unique()
        ));
        std::fs::create_dir_all(&dir)?;
        let result = send_in(&dir, request, token);
        let _ = std::fs::remove_dir_all(&dir);
        result
    }
}

fn unique() -> u128 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos())
}

fn send_in(dir: &std::path::Path, request: &Request, token: &str) -> Result<Response> {
    let headers_file = dir.join("headers");
    let mut config = String::new();
    let _ = writeln!(config, "url = {}", quote(&request.url));
    let _ = writeln!(config, "request = {}", quote(request.method.as_str()));
    let _ = writeln!(
        config,
        "header = {}",
        quote(&format!("Authorization: Bearer {token}"))
    );
    for h in &request.headers {
        let _ = writeln!(config, "header = {}", quote(h));
    }
    if let Some(body) = &request.body {
        let body_file = dir.join("body.json");
        std::fs::write(&body_file, serde_json::to_vec(body)?)?;
        config.push_str("header = \"Content-Type: application/json\"\n");
        let _ = writeln!(
            config,
            "data-binary = {}",
            quote(&format!("@{}", body_file.display()))
        );
    }
    let mut child = Command::new("curl")
        .args([
            "--silent",
            "--show-error",
            "--max-time",
            "60",
            "--config",
            "-",
        ])
        .arg("--dump-header")
        .arg(&headers_file)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .context("running curl")?;
    child
        .stdin
        .take()
        .context("curl stdin")?
        .write_all(config.as_bytes())?;
    let out = child.wait_with_output()?;
    if !out.status.success() {
        bail!(
            "curl {} {} failed: {}",
            request.method.as_str(),
            request.url,
            String::from_utf8_lossy(&out.stderr).trim()
        );
    }
    let raw_headers = std::fs::read_to_string(&headers_file).unwrap_or_default();
    let (status, headers) = parse_headers(&raw_headers)?;
    Ok(Response {
        status,
        headers,
        body: String::from_utf8_lossy(&out.stdout).into_owned(),
    })
}

/// A curl config string: double quotes, with `\` and `"` escaped.
fn quote(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' | '\r' => {}
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// The status and headers of the last response in a curl header dump (a
/// proxy's `200 Connection established` block comes first).
pub fn parse_headers(raw: &str) -> Result<(u16, Vec<(String, String)>)> {
    let mut status = None;
    let mut headers = Vec::new();
    for line in raw.lines() {
        let line = line.trim_end();
        if line.starts_with("HTTP/") {
            status = line.split_whitespace().nth(1).and_then(|s| s.parse().ok());
            headers.clear();
        } else if let Some((k, v)) = line.split_once(':') {
            headers.push((k.trim().to_ascii_lowercase(), v.trim().to_string()));
        }
    }
    match status {
        Some(s) => Ok((s, headers)),
        None => bail!("curl gave no HTTP status line"),
    }
}

/// Percent-encodes everything but unreserved characters, for a path segment
/// or a query value.
pub fn encode(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || b"-._~".contains(&b) {
            out.push(char::from(b));
        } else {
            let _ = write!(out, "%{b:02X}");
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_the_last_response_after_a_proxy_block() {
        let raw = "HTTP/1.1 200 Connection established\r\n\r\nHTTP/2 429\r\nretry-after: 60\r\nX-RateLimit-Remaining: 0\r\n\r\n";
        let (status, headers) = parse_headers(raw).unwrap();
        assert_eq!(status, 429);
        let r = Response {
            status,
            headers,
            body: String::new(),
        };
        assert_eq!(r.header("Retry-After"), Some("60"));
        assert_eq!(r.header("x-ratelimit-remaining"), Some("0"));
    }

    #[test]
    fn quotes_config_strings() {
        assert_eq!(quote(r#"a"b\c"#), r#""a\"b\\c""#);
        assert_eq!(quote("x\ny"), "\"xy\"");
    }

    #[test]
    fn encodes_paths_and_queries() {
        assert_eq!(encode("jim.hill.r/monorepo"), "jim.hill.r%2Fmonorepo");
        assert_eq!(encode("claude/a b"), "claude%2Fa%20b");
    }
}
