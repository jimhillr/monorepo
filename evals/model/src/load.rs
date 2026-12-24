//! The `load` eval kind: a fixed-rate load run with oha against a Worker on
//! the runner, never against anything Cloudflare runs (PERF-102 to PERF-104
//! and PERF-603 in `performance/docs/rules.md`).
//!
//! ```toml
//! [[eval]]
//! id = "read-state-under-load"
//! requirement = "TOFU-006"
//! stages = ["ci"]
//! kind = "load"
//! path = "/states/perf-cloudflare"
//! basic_auth = "tofu:${PERF_PASSWORD}"
//! p95_ms = 50
//! p99_ms = 100
//! warn_until = "2026-12-30"
//! ```

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

use crate::before::{self, Before, is_header, is_method};

/// The default profile: the cold, single-user time, then 20 and 50
/// requests a second (PERF-103).
pub const DEFAULT_RATES: [u32; 3] = [1, 20, 50];

/// How long each rate is held by default, in seconds (PERF-103).
pub const DEFAULT_DURATION_S: u64 = 30;

/// The highest rate a step may ask for. A shared runner can't hold more
/// without measuring itself instead of the Worker.
pub const MAX_RATE: u32 = 500;

/// The longest a step may last, in seconds, so a run stays a few minutes.
pub const MAX_DURATION_S: u64 = 120;

/// One expected status or several, so both `status = 401` and
/// `status = [200, 429]` read.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Statuses {
    One(u16),
    Many(Vec<u16>),
}

impl Statuses {
    pub fn to_vec(&self) -> Vec<u16> {
        match self {
            Statuses::One(status) => vec![*status],
            Statuses::Many(list) => list.clone(),
        }
    }
}

/// The fields of a `load` eval.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Load {
    /// The route, joined to the local Worker's base URL.
    pub path: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub method: Option<String>,
    /// One `"name: value"` header. `${NAME}` in the value is replaced with
    /// that environment variable when the eval runs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub header: Option<String>,
    /// `user:password` for HTTP basic auth, with `${NAME}` replaced as in
    /// `header`, so a lab password made for the run is never committed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub basic_auth: Option<String>,
    /// The request's body, with `${NAME}` replaced as in `header`. Set the
    /// content type with `header`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub body: Option<String>,
    /// `false` leaves out the header that marks our own checks, for a route
    /// that keeps nothing from synthetic traffic: without it the write
    /// itself is loaded. Safe only because a load run never leaves the
    /// runner (PERF-102).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub synthetic: Option<bool>,
    /// One request made first, whose answer gives `${BEFORE}`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub before: Option<Before>,
    /// Requests a second at each step ([`DEFAULT_RATES`] when unset).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rate: Option<Vec<u32>>,
    /// How long each step lasts, such as `30s` or `1m`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration: Option<String>,
    /// The 95th percentile budget at every step, in milliseconds.
    pub p95_ms: u64,
    /// The 99th percentile budget at every step, in milliseconds.
    pub p99_ms: u64,
    /// The statuses that count as success (default 200).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<Statuses>,
    /// The share of requests, 0 to 1, that may fail or get another status
    /// (default 0).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_error_rate: Option<f64>,
    /// The sub-project, relative to the project, that serves the route,
    /// such as `live` in `bear_down`. Unset, the project itself does.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub worker: Option<String>,
    /// A new budget only warns through this day (`"2026-12-30"`), then
    /// fails (PERF-603). A string, not a TOML date: the eval is read through
    /// serde's buffered `flatten`, which can't hand a TOML date to chrono.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub warn_until: Option<String>,
}

impl Load {
    pub fn rates(&self) -> Vec<u32> {
        self.rate.clone().unwrap_or_else(|| DEFAULT_RATES.to_vec())
    }

    /// Seconds per step; an invalid `duration` (which the parser refuses)
    /// counts as the default.
    pub fn duration_s(&self) -> u64 {
        self.duration
            .as_deref()
            .and_then(parse_duration_s)
            .unwrap_or(DEFAULT_DURATION_S)
    }

    pub fn statuses(&self) -> Vec<u16> {
        self.status
            .as_ref()
            .map_or_else(|| vec![200], Statuses::to_vec)
    }

    pub fn error_budget(&self) -> f64 {
        self.max_error_rate.unwrap_or(0.0)
    }

    /// The last day a failure only warns, if `warn_until` is a valid date.
    pub fn warn_until_date(&self) -> Option<NaiveDate> {
        self.warn_until
            .as_deref()
            .and_then(|day| NaiveDate::parse_from_str(day, "%Y-%m-%d").ok())
    }
}

/// The fields a `load` eval accepts besides the common ones.
pub const FIELDS: [&str; 15] = [
    "path",
    "method",
    "header",
    "basic_auth",
    "body",
    "synthetic",
    "before",
    "rate",
    "duration",
    "p95_ms",
    "p99_ms",
    "status",
    "max_error_rate",
    "worker",
    "warn_until",
];

/// `30s` or `2m` in seconds, or `None` if it isn't one of those.
pub fn parse_duration_s(text: &str) -> Option<u64> {
    let (number, unit) = text.split_at(text.len().checked_sub(1)?);
    if number.is_empty() || !number.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let number: u64 = number.parse().ok()?;
    match unit {
        "s" => Some(number),
        "m" => number.checked_mul(60),
        _ => None,
    }
}

/// What is wrong with a `load` eval's fields.
pub fn check(load: &Load) -> Vec<String> {
    let mut problems = Vec::new();
    if !load.path.starts_with('/') {
        problems.push("path must start with /".into());
    }
    if let Some(method) = &load.method
        && !is_method(method)
    {
        problems.push(format!("method `{method}` must be uppercase, like GET"));
    }
    if let Some(header) = &load.header
        && !is_header(header)
    {
        problems.push(format!("header `{header}` must be \"name: value\""));
    }
    if let Some(auth) = &load.basic_auth
        && !auth
            .split_once(':')
            .is_some_and(|(user, _)| !user.is_empty())
    {
        problems.push("basic_auth must be \"user:password\"".into());
    }
    if let Some(before) = &load.before {
        problems.extend(before::check(before));
    }
    match &load.rate {
        Some(rates) if rates.is_empty() => problems.push("rate is empty".into()),
        Some(rates) => {
            if let Some(bad) = rates.iter().find(|r| **r == 0 || **r > MAX_RATE) {
                problems.push(format!(
                    "rate {bad} must be 1 to {MAX_RATE} requests a second"
                ));
            }
        }
        None => {}
    }
    if let Some(duration) = &load.duration {
        match parse_duration_s(duration) {
            Some(s) if (1..=MAX_DURATION_S).contains(&s) => {}
            _ => problems.push(format!(
                "duration `{duration}` must be 1s to {MAX_DURATION_S}s, like 30s or 1m"
            )),
        }
    }
    if load.p95_ms == 0 {
        problems.push("p95_ms must be more than 0".into());
    }
    if load.p99_ms < load.p95_ms {
        problems.push("p99_ms must be at least p95_ms".into());
    }
    let statuses = load.statuses();
    if statuses.is_empty() {
        problems.push("status is empty".into());
    }
    if let Some(bad) = statuses.iter().find(|s| !(100..=599).contains(*s)) {
        problems.push(format!("status {bad} is not an HTTP status"));
    }
    if let Some(rate) = load.max_error_rate
        && !(0.0..=1.0).contains(&rate)
    {
        problems.push("max_error_rate must be from 0 to 1".into());
    }
    if load.worker.as_deref() == Some("") {
        problems.push("worker must not be empty".into());
    }
    if let Some(day) = &load.warn_until
        && load.warn_until_date().is_none()
    {
        problems.push(format!(
            "warn_until `{day}` must be a date like \"2026-12-30\""
        ));
    }
    problems
}

#[cfg(test)]
mod tests {
    use super::*;

    fn load() -> Load {
        Load {
            path: "/version.json".into(),
            method: None,
            header: None,
            basic_auth: None,
            body: None,
            synthetic: None,
            before: None,
            rate: None,
            duration: None,
            p95_ms: 20,
            p99_ms: 50,
            status: None,
            max_error_rate: None,
            worker: None,
            warn_until: None,
        }
    }

    #[test]
    fn defaults_follow_the_rules() {
        let load = load();
        assert_eq!(load.rates(), vec![1, 20, 50]);
        assert_eq!(load.duration_s(), 30);
        assert_eq!(load.statuses(), vec![200]);
        assert!(load.error_budget().abs() < f64::EPSILON);
        assert!(check(&load).is_empty());
    }

    #[test]
    fn durations() {
        assert_eq!(parse_duration_s("30s"), Some(30));
        assert_eq!(parse_duration_s("2m"), Some(120));
        assert_eq!(parse_duration_s("s"), None);
        assert_eq!(parse_duration_s("1h"), None);
        assert_eq!(parse_duration_s(""), None);
        assert_eq!(parse_duration_s("-1s"), None);
    }

    #[test]
    fn refuses_bad_fields() {
        let bad = Load {
            path: "version.json".into(),
            method: Some("get".into()),
            header: Some("no colon".into()),
            basic_auth: Some("nouser".into()),
            body: None,
            synthetic: None,
            before: Some(Before {
                path: "v1/pass".into(),
                method: None,
                header: None,
                body: None,
                take: "pass".into(),
            }),
            rate: Some(vec![0]),
            duration: Some("10m".into()),
            p95_ms: 0,
            p99_ms: 0,
            status: Some(Statuses::Many(vec![99])),
            max_error_rate: Some(1.5),
            worker: Some(String::new()),
            warn_until: Some("next week".into()),
        };
        let found = check(&bad).join("\n");
        for want in [
            "path must start",
            "method `get`",
            "header `no colon`",
            "basic_auth",
            "before.path",
            "rate 0",
            "duration `10m`",
            "p95_ms must be more than 0",
            "status 99",
            "max_error_rate",
            "worker must not be empty",
            "warn_until `next week`",
        ] {
            assert!(found.contains(want), "missing {want} in {found}");
        }
        let slower_p95 = Load {
            p95_ms: 50,
            p99_ms: 20,
            ..load()
        };
        assert_eq!(check(&slower_p95), vec!["p99_ms must be at least p95_ms"]);
    }
}
