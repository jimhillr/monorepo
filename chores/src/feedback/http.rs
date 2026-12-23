//! One HTTPS call with curl, as `chores creds` makes them: everything goes
//! on stdin, so no token is ever on a command line, where `ps` shows it.

use std::io::Write as _;
use std::process::{Command, Stdio};

use anyhow::{Context, Result};
use serde_json::Value;

use crate::creds::split_status;
use crate::relay::curl_config;

/// What came back.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Answer {
    pub status: u16,
    pub body: String,
}

impl Answer {
    pub fn json(&self) -> Result<Value> {
        serde_json::from_str(&self.body).context("the answer isn't JSON")
    }

    /// Why it was refused: the status and the product's short words, never
    /// a whole error page.
    pub fn problem(&self) -> String {
        let words = self.body.lines().next().unwrap_or_default().trim();
        let words: String = words
            .chars()
            .filter(|c| !c.is_control())
            .take(200)
            .collect();
        match self.status {
            0 => "no answer".to_owned(),
            status if words.is_empty() || words.starts_with('<') => status.to_string(),
            status => format!("{status} {words}"),
        }
    }
}

/// The curl config: `relay`'s, with limits. Redirects aren't followed, so
/// the token goes to the product and nowhere else.
pub fn config(method: &str, url: &str, token: Option<&str>, body: Option<&Value>) -> String {
    let body = body.map(Value::to_string);
    format!(
        "{}max-time = 60\nuser-agent = \"jimhillr-chores\"\n",
        curl_config(method, url, token, body.as_deref())
    )
}

pub fn call(method: &str, url: &str, token: Option<&str>, body: Option<&Value>) -> Result<Answer> {
    let mut child = Command::new("curl")
        .args(["-K", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn()
        .context("running curl")?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin.write_all(config(method, url, token, body).as_bytes())?;
    }
    let out = child.wait_with_output()?;
    let (body, status) = split_status(&String::from_utf8_lossy(&out.stdout));
    Ok(Answer { status, body })
}
