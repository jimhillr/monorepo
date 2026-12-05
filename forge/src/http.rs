//! HTTP through `curl`, and the write budget.
//!
//! `curl` already trusts the cloud sandbox's proxy CA, so this needs no TLS
//! crate. The token goes to curl on stdin as a config file, never on the
//! command line, so it can't show up in `ps` or in an error message.

use std::io::Write as _;
use std::process::{Command, Stdio};

use anyhow::{Context, Result, bail};
use serde::Serialize;

pub struct Response {
    pub status: u16,
    pub body: String,
}

impl Response {
    pub fn ok(&self) -> bool {
        (200..300).contains(&self.status)
    }
}

/// Quote a value for a curl config file.
fn quote(v: &str) -> String {
    let mut s = String::with_capacity(v.len() + 2);
    s.push('"');
    for c in v.chars() {
        match c {
            '"' => s.push_str("\\\""),
            '\\' => s.push_str("\\\\"),
            '\n' => s.push_str("\\n"),
            '\r' => s.push_str("\\r"),
            '\t' => s.push_str("\\t"),
            c => s.push(c),
        }
    }
    s.push('"');
    s
}

pub fn request(
    method: &str,
    url: &str,
    headers: &[(&str, &str)],
    json: Option<&str>,
) -> Result<Response> {
    let mut cfg = format!(
        "url = {}\nrequest = {}\nsilent\nshow-error\nmax-time = 60\nwrite-out = \"\\n%{{http_code}}\"\n",
        quote(url),
        quote(method)
    );
    for (k, v) in headers {
        cfg.push_str(&format!("header = {}\n", quote(&format!("{k}: {v}"))));
    }
    if let Some(body) = json {
        cfg.push_str("header = \"Content-Type: application/json\"\n");
        cfg.push_str(&format!("data-binary = {}\n", quote(body)));
    }
    let mut child = Command::new("curl")
        .args(["--config", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .context("running curl")?;
    child
        .stdin
        .take()
        .context("curl stdin")?
        .write_all(cfg.as_bytes())?;
    let out = child.wait_with_output()?;
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    let (body, code) = text.rsplit_once('\n').unwrap_or(("", text.as_str()));
    let status: u16 = code.trim().parse().unwrap_or(0);
    if status == 0 {
        bail!(
            "{method} {url}: no HTTP response ({})",
            String::from_utf8_lossy(&out.stderr).trim()
        );
    }
    Ok(Response {
        status,
        body: body.to_string(),
    })
}

/// One write the run made, for the report.
#[derive(Debug, Clone, Serialize)]
pub struct Write {
    pub what: String,
}

/// The writes one run may make (Jim, 2026-11-28: at most 150 GitHub writes
/// an hour per account, and stop all writes on any rate-limit response;
/// the same budget applies on every host).
#[derive(Debug, Default)]
pub struct Budget {
    pub max: u32,
    pub log: Vec<Write>,
    /// Set on a rate-limit answer. Every later write is refused.
    pub stopped: Option<String>,
}

impl Budget {
    pub fn new(max: u32) -> Self {
        Self {
            max,
            ..Self::default()
        }
    }

    /// Spend one write, or refuse when the budget is used up or stopped.
    pub fn spend(&mut self, what: &str) -> Result<()> {
        if let Some(why) = &self.stopped {
            bail!("writes stopped: {why}");
        }
        if self.log.len() >= self.max as usize {
            bail!("write budget of {} for this run is used up", self.max);
        }
        self.log.push(Write { what: what.into() });
        Ok(())
    }

    /// Stop all writes after a rate-limit answer.
    pub fn check_rate_limit(&mut self, status: u16, what: &str) -> Result<()> {
        if status == 429 {
            let why = format!("rate limited (HTTP 429) on {what}; all writes stopped");
            self.stopped = Some(why.clone());
            bail!(why);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quotes_curl_config_values() {
        assert_eq!(quote(r#"a"b\c"#), r#""a\"b\\c""#);
        assert_eq!(quote("x\ny"), r#""x\ny""#);
    }

    #[test]
    fn budget_refuses_past_its_max_and_after_a_rate_limit() {
        let mut b = Budget::new(2);
        b.spend("one").unwrap();
        b.spend("two").unwrap();
        assert!(b.spend("three").is_err());
        let mut b = Budget::new(5);
        assert!(b.check_rate_limit(200, "x").is_ok());
        assert!(b.check_rate_limit(429, "x").is_err());
        assert!(b.spend("after").is_err());
    }
}
