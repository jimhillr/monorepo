//! The report: `conformance-<host>.json` plus a text summary.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use serde::Serialize;

use crate::cases::{CaseResult, Status};
use crate::host::Host;
use crate::http::Write;

#[derive(Debug, Serialize)]
pub struct Report {
    pub host: String,
    pub run_id: String,
    pub started_at: String,
    pub finished_at: String,
    pub tool: String,
    /// True when every required case passed: the host may be primary.
    pub eligible_primary: bool,
    pub passed: usize,
    pub failed: usize,
    pub blocked: usize,
    pub not_applicable: usize,
    pub writes: Vec<Write>,
    pub cases: Vec<CaseResult>,
    /// Each owner action named in the cases, with where to make it.
    pub owner_steps: BTreeMap<String, String>,
    pub cleanup_errors: Vec<String>,
}

impl Report {
    pub fn new(
        host: &dyn Host,
        run_id: &str,
        started_at: String,
        mut cases: Vec<CaseResult>,
        cleanup_errors: Vec<String>,
    ) -> Self {
        cases.sort_by_key(|c| c.id);
        let count = |s: Status| cases.iter().filter(|c| c.status == s).count();
        let mut owner_steps = BTreeMap::new();
        for c in &cases {
            for h in &c.owner_actions {
                let key = serde_json::to_value(h)
                    .ok()
                    .and_then(|v| v.as_str().map(str::to_string))
                    .unwrap_or_default();
                owner_steps.insert(key, host.hint(*h));
            }
        }
        Self {
            host: host.name().into(),
            run_id: run_id.into(),
            started_at,
            finished_at: now_utc(),
            tool: concat!("forge conformance ", env!("CARGO_PKG_VERSION")).into(),
            eligible_primary: cases
                .iter()
                .filter(|c| c.required)
                .all(|c| c.status == Status::Pass),
            passed: count(Status::Pass),
            failed: count(Status::Fail),
            blocked: count(Status::Blocked),
            not_applicable: count(Status::NotApplicable),
            writes: host.writes().log.clone(),
            cases,
            owner_steps,
            cleanup_errors,
        }
    }

    pub fn failed_required(&self) -> bool {
        !self.eligible_primary
    }
}

pub fn render(r: &Report) -> String {
    let mut s = String::new();
    let _ = writeln!(
        s,
        "Conformance on {} (run {}, {} writes): {} pass, {} fail, {} blocked, {} not applicable. Eligible as primary: {}.",
        r.host,
        r.run_id,
        r.writes.len(),
        r.passed,
        r.failed,
        r.blocked,
        r.not_applicable,
        if r.eligible_primary { "yes" } else { "no" }
    );
    for c in &r.cases {
        let mark = match c.status {
            Status::Pass => "PASS",
            Status::Fail => "FAIL",
            Status::Blocked => "BLOCKED",
            Status::NotApplicable => "N/A",
        };
        let _ = writeln!(s, "\n{mark:<7} {:>2}. {}", c.id, c.title);
        if let Some(n) = &c.note {
            let _ = writeln!(s, "          {n}");
        }
        for ch in &c.checks {
            let _ = writeln!(
                s,
                "          [{}] {}: {}",
                if ch.ok { "x" } else { " " },
                ch.name,
                ch.detail
            );
        }
    }
    if !r.owner_steps.is_empty() {
        let _ = writeln!(s, "\nOwner-only steps to turn the failures green:");
        for (k, v) in &r.owner_steps {
            let _ = writeln!(s, "- {k}: {v}");
        }
    }
    for e in &r.cleanup_errors {
        let _ = writeln!(s, "cleanup: {e}");
    }
    s
}

/// Seconds since the epoch.
pub fn unix_now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// RFC 3339 UTC time, without a date crate.
pub fn now_utc() -> String {
    format_utc(unix_now())
}

pub fn format_utc(secs: u64) -> String {
    let days = i64::try_from(secs / 86_400).unwrap_or(0);
    let rem = secs % 86_400;
    // Howard Hinnant's civil_from_days.
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!(
        "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z",
        rem / 3600,
        rem % 3600 / 60,
        rem % 60
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_utc() {
        assert_eq!(format_utc(0), "1970-01-01T00:00:00Z");
        assert_eq!(format_utc(1_795_884_630), "2026-11-28T16:50:30Z");
        assert_eq!(format_utc(951_782_400), "2000-02-29T00:00:00Z");
    }
}
