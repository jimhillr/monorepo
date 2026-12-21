//! `forge/probe`: the one-week git 429 probe (forge issue
//! `github-git-429-probe`, [research](../../docs/research/2026-12-git-429-cause.md)).
//!
//! Every 10 minutes for 7 days it sends GitHub **one** authenticated
//! `GET /jimhillr/monorepo.git/info/refs?service=git-upload-pack`, the read
//! that drew front-door 429s from Cloudflare in December 2026, and keeps a
//! row of what came back beside the address the request left from. A
//! session can also start a run through secret management (`POST /probe`),
//! so rows show whether a run started by a request differs from one
//! started by the timer.
//!
//! This module is the pure part, checked natively by `cargo test`: what a
//! request carries, how an answer becomes a row, when the next run is, and
//! the summary the research's results table is read from. The workers-rs
//! glue (`glue`, `measure`, `rpc`) only builds for wasm.

#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

use std::collections::BTreeMap;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use serde::{Deserialize, Serialize};

#[cfg(target_arch = "wasm32")]
mod glue;
#[cfg(target_arch = "wasm32")]
mod measure;
#[cfg(target_arch = "wasm32")]
mod rpc;

/// The read the relay drew 429s on (research, "The 429s").
pub const GIT_URL: &str =
    "https://github.com/jimhillr/monorepo.git/info/refs?service=git-upload-pack";
/// The API door, asked once after a limit answer to see whether it is open
/// from the same address. GitHub doesn't count this call against the
/// limit.
pub const RATE_LIMIT_URL: &str = "https://api.github.com/rate_limit";
/// git's own user agent family, as the relay sent when git gave none.
pub const GIT_USER_AGENT: &str = "git/2";
/// The user agent for everything that isn't the git read.
pub const USER_AGENT: &str = "jimhillr-forge-probe";
/// How often the timer runs.
pub const EVERY_SECS: u64 = 600;
/// How long the probe runs from its first start; after this it never
/// sends anything again.
pub const WEEK_SECS: u64 = 7 * 24 * 3600;
/// How long a timer run waits between keeping the headers an outside host
/// receives (a run started by a request always keeps them).
pub const HEADERS_EVERY_SECS: u64 = 24 * 3600;
/// How much of an answer's body a row keeps.
pub const BODY_CHARS: usize = 100;
/// The stop after a limit answer with no usable `Retry-After`: the five
/// minutes every front-door 429 asked for.
pub const DEFAULT_STOP_SECS: u64 = 300;

/// A token from secret management. It can't be empty, so no request to
/// GitHub is ever built without one (forge decision 0019 rule 2).
#[derive(Clone)]
pub struct Token(String);

impl Token {
    /// `None` for an empty or blank token.
    pub fn new(token: &str) -> Option<Self> {
        let t = token.trim();
        (!t.is_empty()).then(|| Self(t.to_string()))
    }
}

impl std::fmt::Debug for Token {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Token(..)")
    }
}

/// The headers of the git read: Basic auth as git sends it with an App
/// token, git's user agent and protocol version 2.
pub fn git_headers(token: &Token) -> Vec<(&'static str, String)> {
    let basic = STANDARD.encode(format!("x-access-token:{}", token.0));
    vec![
        ("Authorization", format!("Basic {basic}")),
        ("User-Agent", GIT_USER_AGENT.to_string()),
        ("Git-Protocol", "version=2".to_string()),
    ]
}

/// The headers of the one `GET /rate_limit` after a limit answer.
pub fn api_headers(token: &Token) -> Vec<(&'static str, String)> {
    vec![
        ("Authorization", format!("Bearer {}", token.0)),
        ("Accept", "application/vnd.github+json".to_string()),
        ("X-GitHub-Api-Version", "2022-11-28".to_string()),
        ("User-Agent", USER_AGENT.to_string()),
    ]
}

/// The headers of the echo call: the git read's, without the token. The
/// echo host sees what Cloudflare adds to a Worker's request, never ours.
pub fn echo_headers() -> Vec<(&'static str, String)> {
    vec![
        ("User-Agent", GIT_USER_AGENT.to_string()),
        ("Git-Protocol", "version=2".to_string()),
    ]
}

/// What started a run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Trigger {
    /// The Durable Object's alarm.
    Timer,
    /// A session's `POST /probe` on secret management.
    Request,
}

/// One answer from GitHub, as a row keeps it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Answer {
    pub status: u16,
    /// Whether `x-github-request-id` was there: GitHub's git service
    /// stamps every answer it makes; the front door's 429s had none.
    pub request_id: bool,
    pub retry_after: Option<String>,
    pub server: Option<String>,
    pub cf_ray: Option<String>,
    pub content_type: Option<String>,
    /// The first [`BODY_CHARS`] characters.
    pub body: String,
}

/// The one `GET /rate_limit` after a limit answer.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApiAnswer {
    pub status: u16,
    pub request_id: bool,
    pub remaining: Option<String>,
}

/// One run.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Row {
    /// Milliseconds since the Unix epoch.
    pub at_ms: u64,
    pub trigger: Option<Trigger>,
    /// The Cloudflare site the Worker ran in (`colo` from the trace).
    pub colo: Option<String>,
    /// The outgoing address an echo host outside Cloudflare saw, asked
    /// just before and just after the git read.
    pub address_before: Option<String>,
    pub address_after: Option<String>,
    /// The address Cloudflare's own trace page saw, for comparison.
    pub trace_ip: Option<String>,
    pub git: Option<Answer>,
    pub api: Option<ApiAnswer>,
    /// The headers the echo host received, once a day and on every run
    /// started by a request.
    pub echo_headers: Option<BTreeMap<String, String>>,
    /// The echo host's own `server` header, to show it isn't Cloudflare.
    pub echo_server: Option<String>,
    /// Why the run didn't reach GitHub, or what failed.
    pub error: Option<String>,
}

/// The first `BODY_CHARS` characters of a body, on one line.
pub fn body_prefix(body: &str) -> String {
    body.chars()
        .take(BODY_CHARS)
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect()
}

/// Seconds from a `Retry-After` header: delta seconds only (GitHub's
/// form); an HTTP date or junk gives `None`.
pub fn retry_after_secs(value: Option<&str>) -> Option<u64> {
    value?.trim().parse().ok()
}

/// Whether an answer is a limit answer the probe must stop on (rule 3 of
/// forge decision 0019): any 429, or a 403 that says it is a rate limit.
pub fn is_limit(answer: &Answer) -> bool {
    answer.status == 429
        || (answer.status == 403 && answer.body.to_ascii_lowercase().contains("rate limit"))
}

/// How long to stop after a limit answer: what GitHub asked, or
/// [`DEFAULT_STOP_SECS`].
pub fn stop_secs(answer: &Answer) -> u64 {
    retry_after_secs(answer.retry_after.as_deref()).unwrap_or(DEFAULT_STOP_SECS)
}

/// `colo` and `ip` from a `/cdn-cgi/trace` page (`key=value` lines).
pub fn parse_trace(text: &str) -> (Option<String>, Option<String>) {
    let get = |key: &str| {
        text.lines()
            .find_map(|l| l.strip_prefix(key)?.strip_prefix('='))
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty())
    };
    (get("colo"), get("ip"))
}

/// The address from a plain-text address host (`checkip.amazonaws.com`):
/// one line holding an IP address, else `None`.
pub fn parse_address(text: &str) -> Option<String> {
    let t = text.trim();
    t.parse::<std::net::IpAddr>().ok().map(|_| t.to_string())
}

/// The address and headers from the echo host's JSON (`origin` and
/// `headers`, as httpbin answers `/anything`).
pub fn parse_echo(text: &str) -> (Option<String>, BTreeMap<String, String>) {
    let v: serde_json::Value = serde_json::from_str(text).unwrap_or_default();
    let origin = v["origin"].as_str().map(str::to_string);
    let headers = v["headers"]
        .as_object()
        .map(|h| {
            h.iter()
                .map(|(k, v)| {
                    (
                        k.to_ascii_lowercase(),
                        v.as_str().unwrap_or_default().to_string(),
                    )
                })
                .collect()
        })
        .unwrap_or_default();
    (origin, headers)
}

/// What the probe's Durable Object keeps besides the rows.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct State {
    /// Unix seconds of the first start; 0 before it.
    pub started_at: u64,
    /// No run before this (a limit answer's stop).
    pub stopped_until: u64,
    pub stop_reason: String,
    /// When a timer run last kept the echo headers.
    pub headers_at: u64,
    pub runs: u64,
}

impl State {
    /// When the week ends, or `None` before the first start.
    pub fn ends_at(&self) -> Option<u64> {
        (self.started_at > 0).then(|| self.started_at + WEEK_SECS)
    }

    /// Starts the week, once.
    pub fn start(&mut self, now: u64) {
        if self.started_at == 0 {
            self.started_at = now;
        }
    }

    /// Whether the week is over.
    pub fn finished(&self, now: u64) -> bool {
        self.ends_at().is_some_and(|end| now >= end)
    }

    /// Why a run may not go now, or `None` if it may.
    pub fn refuse(&self, now: u64) -> Option<String> {
        if self.finished(now) {
            return Some("the probe's week is over; it sends nothing more".into());
        }
        if self.stopped_until > now {
            return Some(format!(
                "stopped until {} ({}): GitHub asked us to wait",
                self.stopped_until, self.stop_reason
            ));
        }
        None
    }

    /// Whether this run keeps the echo headers.
    pub fn keeps_headers(&self, trigger: Trigger, now: u64) -> bool {
        trigger == Trigger::Request || now >= self.headers_at + HEADERS_EVERY_SECS
    }

    /// Takes a finished run into the state: counts it, notes the headers,
    /// and stops for as long as GitHub asked after a limit answer.
    pub fn record(&mut self, row: &Row, now: u64) {
        self.runs += 1;
        if row.trigger == Some(Trigger::Timer) && row.echo_headers.is_some() {
            self.headers_at = now;
        }
        if let Some(git) = &row.git
            && is_limit(git)
        {
            self.stopped_until = self.stopped_until.max(now + stop_secs(git));
            self.stop_reason = format!("git answered {}", git.status);
        }
    }

    /// When the timer runs next (Unix seconds), or `None` once the week
    /// is over: [`EVERY_SECS`] from now, or the end of a stop if later.
    pub fn next_alarm(&self, now: u64) -> Option<u64> {
        let end = self.ends_at()?;
        let at = (now + EVERY_SECS).max(self.stopped_until);
        (at < end).then_some(at)
    }
}

/// One line of the summary: runs by address, site and trigger.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tally {
    pub address: String,
    pub colo: String,
    pub trigger: String,
    pub runs: u32,
    pub ok: u32,
    /// 429s with no `x-github-request-id`: the front door.
    pub front_door_429: u32,
    /// 429s with one: a limit tied to us.
    pub counted_429: u32,
    pub other: u32,
    /// Runs that didn't reach GitHub.
    pub not_sent: u32,
    /// Runs whose address changed between the two echo calls.
    pub address_moved: u32,
}

/// The rows grouped by address, site and trigger, the shape of the
/// research's results table.
pub fn summary(rows: &[Row]) -> Vec<Tally> {
    let mut by: BTreeMap<(String, String, String), Tally> = BTreeMap::new();
    let unknown = || "?".to_string();
    for r in rows {
        let address = r.address_before.clone().unwrap_or_else(unknown);
        let colo = r.colo.clone().unwrap_or_else(unknown);
        let trigger = match r.trigger {
            Some(Trigger::Timer) => "timer",
            Some(Trigger::Request) => "request",
            None => "?",
        }
        .to_string();
        let t = by
            .entry((address.clone(), colo.clone(), trigger.clone()))
            .or_insert_with(|| Tally {
                address,
                colo,
                trigger,
                ..Tally::default()
            });
        t.runs += 1;
        if r.address_after.is_some() && r.address_after != r.address_before {
            t.address_moved += 1;
        }
        match &r.git {
            None => t.not_sent += 1,
            Some(g) if (200..300).contains(&g.status) => t.ok += 1,
            Some(g) if g.status == 429 && !g.request_id => t.front_door_429 += 1,
            Some(g) if g.status == 429 => t.counted_429 += 1,
            Some(_) => t.other += 1,
        }
    }
    by.into_values().collect()
}

/// The body of `GET /version.json`: what is deployed (`deploy/AGENTS.md`).
/// `var` reads the `DEPLOY_*` vars passed by `mise run deploy`; any
/// missing var is empty.
pub fn version_json(var: impl Fn(&str) -> Option<String>) -> String {
    let field = |name: &str| serde_json::Value::String(var(name).unwrap_or_default());
    serde_json::json!({
        "project": field("DEPLOY_PROJECT"),
        "commit": field("DEPLOY_COMMIT"),
        "deployed_at": field("DEPLOY_TIME"),
        "run": field("DEPLOY_RUN"),
    })
    .to_string()
}

#[cfg(test)]
mod tests;
