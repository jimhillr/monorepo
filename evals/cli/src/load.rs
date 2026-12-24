//! The `load` eval kind: oha holds each `rate` for `duration` against a
//! Worker the `perf` task started on the runner, and its JSON summary is
//! checked against the eval's budgets (PERF-102 to PERF-104, PERF-603 in
//! `performance/docs/rules.md`). Only loopback addresses are ever loaded:
//! production and previews never are (PERF-201).

use std::process::Command;

use chrono::NaiveDate;
use evals_model::{Load, ResultStatus};
use serde_json::Value;

use crate::before::{self, Ask};
use crate::http::{Outcome, SYNTHETIC_HEADER};

/// Sends a load run's requests: oha's, and the one a `before` makes. A
/// trait so tests can answer without a Worker.
pub trait Oha {
    /// Runs oha with `args` and returns what it printed, or why it
    /// couldn't run.
    fn run(&self, args: &[String]) -> Result<String, String>;

    /// Sends one request and returns the body of its 200, or why there is
    /// none.
    fn ask(&self, ask: &Ask) -> Result<String, String>;
}

/// The real oha, from the project's mise tools (`"github:hatoo/oha"`).
pub struct OhaCli;

impl Oha for OhaCli {
    fn run(&self, args: &[String]) -> Result<String, String> {
        let output = Command::new("oha").args(args).output().map_err(|e| {
            format!("couldn't run oha ({e}); add \"github:hatoo/oha\" to the project's mise tools")
        })?;
        if !output.status.success() {
            return Err(format!(
                "oha exited with {}: {}",
                output.status,
                String::from_utf8_lossy(&output.stderr).trim()
            ));
        }
        String::from_utf8(output.stdout).map_err(|e| format!("oha printed non-UTF-8: {e}"))
    }

    fn ask(&self, ask: &Ask) -> Result<String, String> {
        before::send(ask)
    }
}

/// True if `base` is an http(s) URL whose host is a loopback address.
pub fn is_loopback(base: &str) -> bool {
    let Some(rest) = base
        .strip_prefix("http://")
        .or_else(|| base.strip_prefix("https://"))
    else {
        return false;
    };
    let authority = rest.split(['/', '?', '#']).next().unwrap_or_default();
    if authority.contains('@') {
        return false;
    }
    let host = if let Some(v6) = authority.strip_prefix('[') {
        v6.split(']').next().unwrap_or_default()
    } else {
        authority.split(':').next().unwrap_or_default()
    };
    host == "localhost"
        || host
            .parse::<std::net::IpAddr>()
            .is_ok_and(|ip| ip.is_loopback())
}

/// Replaces each `${NAME}` in `text` with that environment variable.
pub fn expand(text: &str, env: &dyn Fn(&str) -> Option<String>) -> Result<String, String> {
    let mut out = String::new();
    let mut rest = text;
    while let Some(start) = rest.find("${") {
        out.push_str(&rest[..start]);
        let after = &rest[start + 2..];
        let end = after
            .find('}')
            .ok_or_else(|| format!("unclosed ${{ in `{text}`"))?;
        let name = &after[..end];
        if name.is_empty()
            || !name
                .chars()
                .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
        {
            return Err(format!("`${{{name}}}` is not an environment variable name"));
        }
        out.push_str(&env(name).ok_or_else(|| format!("{name} is not set"))?);
        rest = &after[end + 1..];
    }
    out.push_str(rest);
    Ok(out)
}

/// What one step measured.
#[derive(Debug, Clone, PartialEq)]
struct Step {
    rate: u32,
    p95_ms: f64,
    p99_ms: f64,
    requests: u64,
    errors: u64,
    /// How many answers had each status, so a route that also answers 429
    /// shows how many reads were really timed.
    statuses: Vec<(String, u64)>,
}

impl Step {
    #[allow(clippy::cast_precision_loss)]
    fn error_rate(&self) -> f64 {
        if self.requests == 0 {
            1.0
        } else {
            self.errors as f64 / self.requests as f64
        }
    }

    fn describe(&self) -> String {
        let statuses: Vec<String> = self
            .statuses
            .iter()
            .map(|(status, count)| format!("{count} x {status}"))
            .collect();
        format!(
            "{}/s: p95 {:.1} ms, p99 {:.1} ms, {} of {} failed ({})",
            self.rate,
            self.p95_ms,
            self.p99_ms,
            self.errors,
            self.requests,
            statuses.join(", ")
        )
    }
}

/// Reads oha's JSON summary: latency percentiles (in seconds), status
/// counts and errors. Requests with another status count as errors.
fn read_summary(json: &str, rate: u32, ok: &[u16]) -> Result<Step, String> {
    let value: Value =
        serde_json::from_str(json).map_err(|e| format!("oha's JSON summary didn't parse: {e}"))?;
    let mut requests = 0;
    let mut errors = 0;
    let mut seen = Vec::new();
    if let Some(statuses) = value["statusCodeDistribution"].as_object() {
        for (status, count) in statuses {
            let count = count.as_u64().unwrap_or(0);
            requests += count;
            seen.push((status.clone(), count));
            if !status.parse::<u16>().is_ok_and(|s| ok.contains(&s)) {
                errors += count;
            }
        }
    }
    if let Some(failures) = value["errorDistribution"].as_object() {
        for count in failures.values() {
            let count = count.as_u64().unwrap_or(0);
            requests += count;
            errors += count;
        }
    }
    let percentile = |name: &str| {
        value["latencyPercentiles"][name]
            .as_f64()
            .map(|s| s * 1000.0)
    };
    let (p95_ms, p99_ms) = match (percentile("p95"), percentile("p99")) {
        (Some(p95), Some(p99)) => (p95, p99),
        // No response came back at all: nothing to time.
        _ => (f64::INFINITY, f64::INFINITY),
    };
    Ok(Step {
        rate,
        p95_ms,
        p99_ms,
        requests,
        errors,
        statuses: seen,
    })
}

fn oha_args(
    load: &Load,
    url: &str,
    rate: u32,
    env: &dyn Fn(&str) -> Option<String>,
) -> Result<Vec<String>, String> {
    let mut args = vec![
        "--no-tui".to_string(),
        "--output-format".into(),
        "json".into(),
        // Hold the rate, and time each request from when it was due, so a
        // stalled Worker shows as slow instead of quietly sending fewer.
        "-q".into(),
        rate.to_string(),
        "--latency-correction".into(),
        "-z".into(),
        format!("{}s", load.duration_s()),
        // Requests still running at the end finish and count, rather than
        // showing as "aborted due to deadline" errors.
        "-w".into(),
        "-m".into(),
        load.method.clone().unwrap_or_else(|| "GET".into()),
    ];
    if load.synthetic != Some(false) {
        args.push("-H".into());
        args.push(format!("{}: {}", SYNTHETIC_HEADER.0, SYNTHETIC_HEADER.1));
    }
    if let Some(header) = &load.header {
        args.push("-H".into());
        args.push(expand(header, env)?);
    }
    if let Some(auth) = &load.basic_auth {
        args.push("-a".into());
        args.push(expand(auth, env)?);
    }
    if let Some(body) = &load.body {
        args.push("-d".into());
        args.push(expand(body, env)?);
    }
    args.push(url.to_string());
    Ok(args)
}

/// Runs one `load` eval against `base_url`, the Worker the `perf` task
/// started. A miss before `warn_until` (inclusive) is a `skip` whose note
/// starts with `warning:`, so it shows without counting (PERF-603).
pub fn run(
    load: &Load,
    base_url: Option<&str>,
    oha: &dyn Oha,
    today: NaiveDate,
    env: &dyn Fn(&str) -> Option<String>,
) -> Outcome {
    let error = |note: String| Outcome {
        status: ResultStatus::Error,
        note,
        value: None,
        threshold: None,
    };
    let Some(base) = base_url else {
        return error("no local Worker to load; `mise run perf` passes --load-url".into());
    };
    if !is_loopback(base) {
        return error(format!(
            "refused to load {base}: only a Worker on this runner is ever loaded (PERF-102, PERF-201)"
        ));
    }
    let base = base.trim_end_matches('/');
    let url = format!("{base}{}", load.path);
    let lab = |name: &str| match name {
        "PERF_URL" => Some(base.to_string()),
        _ => env(name),
    };
    let taken = match load
        .before
        .as_ref()
        .map(|b| before::run(b, base, oha, &lab))
    {
        Some(Ok(value)) => Some(value),
        Some(Err(why)) => return error(format!("before: {why}")),
        None => None,
    };
    let env = |name: &str| match name {
        "BEFORE" => taken.clone(),
        _ => lab(name),
    };
    let ok = load.statuses();
    let mut steps = Vec::new();
    for rate in load.rates() {
        let args = match oha_args(load, &url, rate, &env) {
            Ok(args) => args,
            Err(why) => return error(why),
        };
        let step = match oha
            .run(&args)
            .and_then(|json| read_summary(&json, rate, &ok))
        {
            Ok(step) => step,
            Err(why) => return error(format!("{rate}/s: {why}")),
        };
        steps.push(step);
    }
    judge(load, &steps, today)
}

fn judge(load: &Load, steps: &[Step], today: NaiveDate) -> Outcome {
    let budget = load.error_budget();
    let mut misses = Vec::new();
    for step in steps {
        if step.p95_ms > to_f64(load.p95_ms) {
            misses.push(format!(
                "{}/s p95 {:.1} ms > {} ms",
                step.rate, step.p95_ms, load.p95_ms
            ));
        }
        if step.p99_ms > to_f64(load.p99_ms) {
            misses.push(format!(
                "{}/s p99 {:.1} ms > {} ms",
                step.rate, step.p99_ms, load.p99_ms
            ));
        }
        if step.error_rate() > budget {
            misses.push(format!(
                "{}/s error rate {:.3} > {budget}",
                step.rate,
                step.error_rate()
            ));
        }
    }
    let measured = steps
        .iter()
        .map(Step::describe)
        .collect::<Vec<_>>()
        .join("; ");
    let worst_p95 = steps.iter().map(|s| s.p95_ms).fold(0.0, f64::max);
    let (status, note) = if misses.is_empty() {
        (ResultStatus::Pass, measured)
    } else if load.warn_until_date().is_some_and(|last| today <= last) {
        (
            ResultStatus::Skip,
            format!(
                "warning: new budget, fails after {}: {} ({measured})",
                load.warn_until.as_deref().unwrap_or_default(),
                misses.join(", ")
            ),
        )
    } else {
        (
            ResultStatus::Fail,
            format!("{} ({measured})", misses.join(", ")),
        )
    };
    Outcome {
        status,
        note,
        value: worst_p95.is_finite().then_some(worst_p95),
        threshold: Some(format!("p95 <= {} ms", load.p95_ms)),
    }
}

#[allow(clippy::cast_precision_loss)]
fn to_f64(ms: u64) -> f64 {
    ms as f64
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use super::*;

    struct Fake {
        replies: RefCell<Vec<Result<String, String>>>,
        calls: RefCell<Vec<Vec<String>>>,
        asked: RefCell<Vec<Ask>>,
    }

    impl Fake {
        fn new(replies: Vec<Result<String, String>>) -> Self {
            Self {
                replies: RefCell::new(replies),
                calls: RefCell::new(Vec::new()),
                asked: RefCell::new(Vec::new()),
            }
        }
    }

    impl Oha for Fake {
        fn run(&self, args: &[String]) -> Result<String, String> {
            self.calls.borrow_mut().push(args.to_vec());
            self.replies.borrow_mut().remove(0)
        }

        /// Answers as `POST /v1/pass` does.
        fn ask(&self, ask: &Ask) -> Result<String, String> {
            self.asked.borrow_mut().push(ask.clone());
            Ok(r#"{"pass":"v1.a.b","expires_at":5}"#.into())
        }
    }

    fn summary(p95_s: f64, p99_s: f64, statuses: &str, errors: &str) -> Result<String, String> {
        Ok(format!(
            r#"{{"summary":{{"successRate":1.0}},"latencyPercentiles":{{"p50":0.001,"p95":{p95_s},"p99":{p99_s}}},"statusCodeDistribution":{{{statuses}}},"errorDistribution":{{{errors}}}}}"#
        ))
    }

    fn load() -> Load {
        Load {
            path: "/version.json".into(),
            method: None,
            header: None,
            basic_auth: None,
            body: None,
            synthetic: None,
            before: None,
            rate: Some(vec![1, 20]),
            duration: Some("5s".into()),
            p95_ms: 20,
            p99_ms: 50,
            status: None,
            max_error_rate: None,
            worker: None,
            warn_until: None,
        }
    }

    fn day(text: &str) -> NaiveDate {
        NaiveDate::parse_from_str(text, "%Y-%m-%d").unwrap_or_default()
    }

    fn no_env(_: &str) -> Option<String> {
        None
    }

    const BASE: Option<&str> = Some("http://127.0.0.1:8790");

    #[test]
    fn only_loopback_is_loaded() {
        for ok in [
            "http://127.0.0.1:8790",
            "http://localhost:8787/",
            "http://[::1]:8787",
            "https://127.0.0.2",
        ] {
            assert!(is_loopback(ok), "{ok}");
        }
        for bad in [
            "https://jimhillr-tofu-state.jim-hill-r.workers.dev",
            "http://127.0.0.1.example.com",
            "http://localhost.evil.dev:80",
            "http://user@127.0.0.1@example.com",
            "ftp://127.0.0.1",
            "127.0.0.1:8787",
            "http://10.0.0.1",
        ] {
            assert!(!is_loopback(bad), "{bad}");
        }
        let fake = Fake::new(vec![]);
        let out = run(
            &load(),
            Some("https://bear-down.jimhillr.com"),
            &fake,
            day("2026-12-22"),
            &no_env,
        );
        assert_eq!(out.status, ResultStatus::Error);
        assert!(out.note.contains("PERF-201"), "{}", out.note);
        assert!(fake.calls.borrow().is_empty());
        let out = run(&load(), None, &fake, day("2026-12-22"), &no_env);
        assert_eq!(out.status, ResultStatus::Error);
    }

    #[test]
    fn passes_within_budget_at_every_step() {
        let fake = Fake::new(vec![
            summary(0.004, 0.006, r#""200": 5"#, ""),
            summary(0.012, 0.030, r#""200": 100"#, ""),
        ]);
        let out = run(&load(), BASE, &fake, day("2026-12-22"), &no_env);
        assert_eq!(out.status, ResultStatus::Pass, "{}", out.note);
        assert_eq!(out.value, Some(12.0));
        assert_eq!(out.threshold.as_deref(), Some("p95 <= 20 ms"));
        assert!(out.note.contains("20/s: p95 12.0 ms"), "{}", out.note);
        let calls = fake.calls.borrow();
        assert_eq!(calls.len(), 2);
        let first = calls[0].join(" ");
        assert!(
            first.contains("-q 1 --latency-correction -z 5s -w -m GET"),
            "{first}"
        );
        assert!(
            first.ends_with("http://127.0.0.1:8790/version.json"),
            "{first}"
        );
        assert!(calls[1].contains(&"20".to_string()));
    }

    #[test]
    fn fails_on_slow_steps_and_unexpected_statuses() {
        let fake = Fake::new(vec![
            summary(0.004, 0.006, r#""200": 5"#, ""),
            summary(
                0.025,
                0.080,
                r#""200": 98, "500": 2"#,
                r#""connection reset": 1"#,
            ),
        ]);
        let out = run(&load(), BASE, &fake, day("2026-12-22"), &no_env);
        assert_eq!(out.status, ResultStatus::Fail);
        for want in [
            "20/s p95 25.0 ms > 20 ms",
            "20/s p99 80.0 ms > 50 ms",
            "20/s error rate 0.030",
        ] {
            assert!(out.note.contains(want), "missing {want}: {}", out.note);
        }
    }

    #[test]
    fn expected_statuses_and_error_budget() {
        let mut limited = load();
        limited.rate = Some(vec![50]);
        limited.status = Some(evals_model::Statuses::Many(vec![200, 429]));
        limited.max_error_rate = Some(0.05);
        let fake = Fake::new(vec![summary(
            0.002,
            0.003,
            r#""200": 900, "429": 100, "503": 20"#,
            "",
        )]);
        let out = run(&limited, BASE, &fake, day("2026-12-22"), &no_env);
        assert_eq!(out.status, ResultStatus::Pass, "{}", out.note);
        assert!(
            out.note
                .contains("20 of 1020 failed (900 x 200, 100 x 429, 20 x 503)"),
            "{}",
            out.note
        );
    }

    #[test]
    fn new_budgets_warn_until_their_day() {
        let mut new = load();
        new.rate = Some(vec![1]);
        new.warn_until = Some("2026-12-29".into());
        let slow = || Fake::new(vec![summary(0.100, 0.200, r#""200": 5"#, "")]);
        let out = run(&new, BASE, &slow(), day("2026-12-29"), &no_env);
        assert_eq!(out.status, ResultStatus::Skip);
        assert!(
            out.note
                .starts_with("warning: new budget, fails after 2026-12-29"),
            "{}",
            out.note
        );
        let out = run(&new, BASE, &slow(), day("2026-12-30"), &no_env);
        assert_eq!(out.status, ResultStatus::Fail);
    }

    #[test]
    fn no_responses_fail() {
        let mut one = load();
        one.rate = Some(vec![1]);
        let fake = Fake::new(vec![
            summary(0.0, 0.0, "", r#""Connection refused (os error 111)": 5"#)
                .map(|s| s.replace(r#""p95":0,"p99":0"#, r#""p95":null,"p99":null"#)),
        ]);
        let out = run(&one, BASE, &fake, day("2026-12-22"), &no_env);
        assert_eq!(out.status, ResultStatus::Fail, "{}", out.note);
        assert_eq!(out.value, None);
    }

    #[test]
    fn oha_errors_are_eval_errors() {
        let fake = Fake::new(vec![Err("couldn't run oha".into())]);
        let out = run(&load(), BASE, &fake, day("2026-12-22"), &no_env);
        assert_eq!(out.status, ResultStatus::Error);
        assert!(
            out.note.starts_with("1/s: couldn't run oha"),
            "{}",
            out.note
        );
    }

    #[test]
    fn credentials_come_from_the_environment() {
        let mut authed = load();
        authed.rate = Some(vec![1]);
        authed.basic_auth = Some("tofu:${PERF_PASSWORD}".into());
        authed.header = Some("x-perf: run-${PERF_RUN}".into());
        let env = |name: &str| match name {
            "PERF_PASSWORD" => Some("lab".to_string()),
            "PERF_RUN" => Some("7".to_string()),
            _ => None,
        };
        let fake = Fake::new(vec![summary(0.001, 0.002, r#""200": 5"#, "")]);
        let out = run(&authed, BASE, &fake, day("2026-12-22"), &env);
        assert_eq!(out.status, ResultStatus::Pass, "{}", out.note);
        let args = fake.calls.borrow()[0].join(" ");
        assert!(args.contains("-H x-perf: run-7 -a tofu:lab"), "{args}");

        let fake = Fake::new(vec![]);
        let out = run(&authed, BASE, &fake, day("2026-12-22"), &no_env);
        assert_eq!(out.status, ResultStatus::Error);
        assert!(out.note.ends_with("is not set"), "{}", out.note);
        assert_eq!(
            expand("${lower}", &no_env).map_err(|e| e.contains("not an environment")),
            Err(true)
        );
        assert!(expand("${OPEN", &no_env).is_err());
    }

    #[test]
    fn a_body_is_sent_and_only_a_kept_send_drops_the_synthetic_header() {
        let mut send = load();
        send.rate = Some(vec![1]);
        send.method = Some("POST".into());
        send.body = Some(r#"{"seen":1}"#.into());
        let args = |load: &Load| {
            let fake = Fake::new(vec![summary(0.001, 0.002, r#""200": 5"#, "")]);
            let out = run(load, BASE, &fake, day("2026-12-24"), &no_env);
            assert_eq!(out.status, ResultStatus::Pass, "{}", out.note);
            assert!(fake.asked.borrow().is_empty());
            fake.calls.borrow()[0].join(" ")
        };
        let marked = args(&send);
        assert!(marked.contains("-H x-jimhillr-synthetic: 1"), "{marked}");
        assert!(marked.contains(r#"-d {"seen":1} http://"#), "{marked}");
        send.synthetic = Some(false);
        assert!(!args(&send).contains("synthetic"));
    }

    #[test]
    fn a_token_asked_for_first_goes_with_every_request() {
        let mut passed = load();
        passed.rate = Some(vec![1, 20]);
        passed.header = Some("Authorization: Bearer ${BEFORE}".into());
        passed.before = Some(evals_model::Before {
            path: "/v1/pass".into(),
            method: Some("POST".into()),
            header: Some("Origin: ${PERF_URL}".into()),
            body: Some(r#"{"token":"perf"}"#.into()),
            take: "pass".into(),
        });
        let ok = || summary(0.001, 0.002, r#""200": 5"#, "");
        let fake = Fake::new(vec![ok(), ok()]);
        let out = run(&passed, BASE, &fake, day("2026-12-24"), &no_env);
        assert_eq!(out.status, ResultStatus::Pass, "{}", out.note);
        let asked = fake.asked.borrow();
        assert_eq!(asked.len(), 1, "once, not once a step");
        assert_eq!(asked[0].url, "http://127.0.0.1:8790/v1/pass");
        assert_eq!(
            asked[0].header,
            Some(("Origin".into(), "http://127.0.0.1:8790".into()))
        );
        for call in fake.calls.borrow().iter() {
            let args = call.join(" ");
            assert!(
                args.contains("-H Authorization: Bearer v1.a.b http://"),
                "{args}"
            );
        }

        if let Some(before) = &mut passed.before {
            before.take = "token".into();
        }
        let fake = Fake::new(vec![]);
        let out = run(&passed, BASE, &fake, day("2026-12-24"), &no_env);
        assert_eq!(out.status, ResultStatus::Error);
        assert!(out.note.contains("no text field `token`"), "{}", out.note);
        assert!(fake.calls.borrow().is_empty());
    }
}
