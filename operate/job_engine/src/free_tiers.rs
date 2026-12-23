//! Pure-Rust Cloudflare free-tier usage evaluator (`operate/issues/jobs-free-tier-usage.md`).
//!
//! Replaces the Cloudflare portion of `standards/scripts/free-tiers.sh usage`
//! with a zero-shell, zero-Python library that runs natively inside the
//! `jimhillr-operate-jobs` Worker and emits the version-2 JSON report consumed
//! by `pane`'s Money page.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

/// Embedded copy of `standards/radar/limits.toml` so limits and budgets always
/// come from the single source of truth in the repo.
pub const LIMITS_TOML: &str = include_str!("../../../standards/radar/limits.toml");

/// Status rating on the cost-tracking ladder (`cost/docs/plans/2026-11-cost-tracking.md`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Green,
    Yellow,
    Red,
    Skipped,
}

/// Free limit and optional budget for one metered resource.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Limit {
    pub free: Option<u64>,
    pub budget: Option<u64>,
}

/// Parsed subset of `standards/radar/limits.toml` needed by `free-tier-usage`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Limits {
    entries: BTreeMap<String, Limit>,
}

impl Limits {
    /// Parses `[[limit]]` blocks from `limits.toml` without pulling in a full
    /// TOML parser dependency.
    #[must_use]
    pub fn parse(toml_text: &str) -> Self {
        let mut entries = BTreeMap::new();
        let mut current_key: Option<String> = None;
        let mut current = Limit::default();

        let flush =
            |entries: &mut BTreeMap<String, Limit>, key: &mut Option<String>, lim: &mut Limit| {
                if let Some(k) = key.take() {
                    entries.insert(k, *lim);
                }
                *lim = Limit::default();
            };

        for raw in toml_text.lines() {
            let line = raw.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if line == "[[limit]]" {
                flush(&mut entries, &mut current_key, &mut current);
                continue;
            }
            let Some((lhs, rhs)) = line.split_once('=') else {
                continue;
            };
            let field = lhs.trim();
            let val = rhs.split('#').next().unwrap_or("").trim();
            match field {
                "key" => {
                    let unquoted = val.trim_matches('"');
                    if !unquoted.is_empty() {
                        current_key = Some(unquoted.to_string());
                    }
                }
                "free" => {
                    if let Ok(n) = val.parse::<u64>() {
                        current.free = Some(n);
                    }
                }
                "budget" => {
                    if let Ok(n) = val.parse::<u64>() {
                        current.budget = Some(n);
                    }
                }
                _ => {}
            }
        }
        flush(&mut entries, &mut current_key, &mut current);
        Self { entries }
    }

    /// Loads limits from the embedded `standards/radar/limits.toml`.
    #[must_use]
    pub fn embedded() -> Self {
        Self::parse(LIMITS_TOML)
    }

    /// Returns the parsed [`Limit`] for `key`, clamping `budget <= free`.
    #[must_use]
    pub fn get(&self, key: &str) -> Limit {
        let mut lim = self.entries.get(key).copied().unwrap_or_default();
        if let (Some(b), Some(f)) = (lim.budget, lim.free)
            && b > f
        {
            lim.budget = Some(f);
        }
        lim
    }
}

/// Rates `used` against an optional `budget` and `free` limit using the same
/// integer ceiling math as `standards/scripts/free-tiers.sh`:
/// - With a budget `b`: yellow from `ceil(0.80 * b)`, red from `b` (when
///   `b == 0`, any non-zero use is red: `yellow = 1, red = 1`).
/// - Without a budget, with free `f`: yellow from `ceil(0.50 * f)`, red from
///   `ceil(0.80 * f)`.
/// - Without either: green.
#[must_use]
pub fn level(
    used: u64,
    budget: Option<u64>,
    free: Option<u64>,
) -> (Option<u64>, Option<u64>, Status) {
    let (yellow, red) = if let Some(b) = budget {
        if b == 0 {
            (1, 1)
        } else {
            (b.saturating_mul(80).saturating_add(99) / 100, b)
        }
    } else if let Some(f) = free {
        (
            f.saturating_mul(50).saturating_add(99) / 100,
            f.saturating_mul(80).saturating_add(99) / 100,
        )
    } else {
        return (None, None, Status::Green);
    };

    let status = if used >= red {
        Status::Red
    } else if used >= yellow {
        Status::Yellow
    } else {
        Status::Green
    };
    (Some(yellow), Some(red), status)
}

/// One row of the version-2 `free-tier-usage.json` report.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UsageItem {
    pub item: String,
    pub used: Option<u64>,
    pub budget: Option<u64>,
    pub free: Option<u64>,
    pub yellow_at: Option<u64>,
    pub red_at: Option<u64>,
    pub limit: String,
    pub status: Status,
    pub note: String,
}

/// Version-2 `free-tier-usage.json` report consumed by `pane`'s Money page.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UsageReport {
    pub version: u32,
    pub taken_at: String,
    pub red: u32,
    pub yellow: u32,
    pub items: Vec<UsageItem>,
    /// What couldn't be read and why: a missing token, a refused call. The
    /// rows it would have filled are `skipped`.
    #[serde(default)]
    pub errors: Vec<String>,
}

impl UsageReport {
    /// The report of a run that couldn't start, such as with no token. It is
    /// still written, so a broken job shows as broken instead of leaving
    /// yesterday's numbers in place.
    #[must_use]
    pub fn failed(taken_at: impl Into<String>, error: impl Into<String>) -> Self {
        Self {
            version: 2,
            taken_at: taken_at.into(),
            red: 0,
            yellow: 0,
            items: Vec::new(),
            errors: vec![error.into()],
        }
    }

    /// One-line summary suitable for `RunRecord.summary`.
    #[must_use]
    pub fn summary(&self) -> String {
        let skipped = self
            .items
            .iter()
            .filter(|i| i.status == Status::Skipped)
            .count();
        format!(
            "free-tier-usage: {} red, {} yellow, {} skipped ({} items), {} errors",
            self.red,
            self.yellow,
            skipped,
            self.items.len(),
            self.errors.len()
        )
    }
}

/// Raw Cloudflare metrics fetched over HTTP by the Worker (or injected in tests).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CloudflareSnapshot {
    pub pages_projects: Option<u64>,
    pub workers: Option<u64>,
    pub cron_triggers: Option<u64>,
    pub d1_databases: Option<u64>,
    pub d1_storage_bytes: Option<u64>,
    pub r2_buckets: Option<u64>,
    pub busiest_workers_requests: Option<u64>,
    pub busiest_d1_rows_read: Option<u64>,
    pub busiest_d1_rows_written: Option<u64>,
    /// Why each `None` above is missing.
    pub errors: Vec<String>,
}

impl CloudflareSnapshot {
    /// The value of a read, or `None` with why kept in [`Self::errors`].
    pub fn keep<T>(&mut self, what: &str, read: Result<T, String>) -> Option<T> {
        read.map_err(|e| self.errors.push(format!("{what}: {e}")))
            .ok()
    }
}

/// Evaluates `snapshot` against `limits` and returns a version-2 [`UsageReport`].
#[must_use]
pub fn evaluate_usage(
    limits: &Limits,
    snapshot: &CloudflareSnapshot,
    taken_at: impl Into<String>,
) -> UsageReport {
    let mut items = Vec::new();
    let mut red = 0u32;
    let mut yellow = 0u32;

    let mut push = |name: &str,
                    used: Option<u64>,
                    lim: Limit,
                    note_ok: &str,
                    note_skip: &str,
                    limit_label: Option<&str>| {
        let limit_str = limit_label
            .map(ToOwned::to_owned)
            .or_else(|| lim.free.map(|f| f.to_string()))
            .unwrap_or_else(|| "-".to_string());
        let (yellow_at, red_at, status, note) = match used {
            Some(u) => {
                let (y, r, st) = level(u, lim.budget, lim.free);
                match st {
                    Status::Red => red = red.saturating_add(1),
                    Status::Yellow => yellow = yellow.saturating_add(1),
                    Status::Green | Status::Skipped => {}
                }
                (y, r, st, note_ok.to_string())
            }
            None => (None, None, Status::Skipped, note_skip.to_string()),
        };
        items.push(UsageItem {
            item: name.to_string(),
            used,
            budget: lim.budget,
            free: lim.free,
            yellow_at,
            red_at,
            limit: limit_str,
            status,
            note,
        });
    };

    push(
        "Cloudflare Pages projects",
        snapshot.pages_projects,
        limits.get("pages_projects"),
        "budget, not the hard limit",
        "token cannot list Pages projects",
        None,
    );
    push(
        "Cloudflare Workers",
        snapshot.workers,
        limits.get("workers"),
        "budget, not the hard limit",
        "token cannot list Workers (needs Workers Scripts: Read)",
        None,
    );
    push(
        "Cron Triggers",
        snapshot.cron_triggers,
        limits.get("cron_triggers"),
        "per account",
        "token cannot read Worker schedules (needs Workers Scripts: Read)",
        None,
    );
    push(
        "D1 databases",
        snapshot.d1_databases,
        limits.get("d1_databases"),
        "no budget, so the ladder uses the free limit",
        "token cannot list D1 databases (needs D1: Read)",
        None,
    );
    if snapshot.d1_databases.is_some() {
        push(
            "D1 storage (bytes)",
            snapshot.d1_storage_bytes,
            limits.get("d1_storage_bytes"),
            "all databases together",
            "token cannot read D1 storage",
            Some("5 GB"),
        );
    }
    push(
        "R2 buckets",
        snapshot.r2_buckets,
        limits.get("r2_buckets"),
        "budget, not the hard limit (decision 0047)",
        "token cannot list R2 buckets (needs Workers R2 Storage: Read)",
        None,
    );
    push(
        "Workers requests, busiest day of 7",
        snapshot.busiest_workers_requests,
        limits.get("workers_requests_per_day"),
        "includes Pages Functions; resets 00:00 UTC",
        "analytics API not readable (needs Account Analytics: Read)",
        None,
    );
    push(
        "D1 rows read, busiest day of 7",
        snapshot.busiest_d1_rows_read,
        limits.get("d1_rows_read_per_day"),
        "resets 00:00 UTC",
        "analytics API not readable (needs Account Analytics: Read)",
        None,
    );
    push(
        "D1 rows written, busiest day of 7",
        snapshot.busiest_d1_rows_written,
        limits.get("d1_rows_written_per_day"),
        "resets 00:00 UTC",
        "analytics API not readable (needs Account Analytics: Read)",
        None,
    );

    UsageReport {
        version: 2,
        taken_at: taken_at.into(),
        red,
        yellow,
        items,
        errors: snapshot.errors.clone(),
    }
}

/// Parses one page of `GET /accounts/{id}/pages/projects?per_page=10&page=N`.
pub fn parse_pages_projects_page(body: &str) -> Result<usize, String> {
    let v: Value = serde_json::from_str(body).map_err(|e| format!("invalid JSON: {e}"))?;
    if v["success"].as_bool() != Some(true) {
        return Err(format!("Cloudflare API error: {}", v["errors"]));
    }
    Ok(v["result"].as_array().map_or(0, Vec::len))
}

/// Parses `GET /accounts/{id}/workers/scripts` and returns the script IDs.
pub fn parse_workers_list(body: &str) -> Result<Vec<String>, String> {
    let v: Value = serde_json::from_str(body).map_err(|e| format!("invalid JSON: {e}"))?;
    if v["success"].as_bool() != Some(true) {
        return Err(format!("Cloudflare API error: {}", v["errors"]));
    }
    Ok(v["result"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|item| item["id"].as_str().map(ToOwned::to_owned))
        .collect())
}

/// Parses `GET /accounts/{id}/workers/scripts/{name}/schedules` and returns its cron count.
pub fn parse_worker_schedules(body: &str) -> Result<u64, String> {
    let v: Value = serde_json::from_str(body).map_err(|e| format!("invalid JSON: {e}"))?;
    if v["success"].as_bool() != Some(true) {
        return Err(format!("Cloudflare API error: {}", v["errors"]));
    }
    Ok(v["result"]["schedules"]
        .as_array()
        .map_or(0, |a| a.len() as u64))
}

/// Parses `GET /accounts/{id}/d1/database?per_page=100` -> `(database_count, total_file_size_bytes)`.
pub fn parse_d1_databases(body: &str) -> Result<(u64, u64), String> {
    let v: Value = serde_json::from_str(body).map_err(|e| format!("invalid JSON: {e}"))?;
    if v["success"].as_bool() != Some(true) {
        return Err(format!("Cloudflare API error: {}", v["errors"]));
    }
    let arr = v["result"].as_array();
    let count = arr.map_or(0, |a| a.len() as u64);
    let bytes: u64 = arr
        .into_iter()
        .flatten()
        .filter_map(|d| d["file_size"].as_u64())
        .sum();
    Ok((count, bytes))
}

/// Parses `GET /accounts/{id}/r2/buckets`. Error 10042 ("R2 not enabled") means 0 buckets.
pub fn parse_r2_buckets(body: &str) -> Result<u64, String> {
    let v: Value = serde_json::from_str(body).map_err(|e| format!("invalid JSON: {e}"))?;
    if v["success"].as_bool() == Some(true) {
        return Ok(v["result"]["buckets"]
            .as_array()
            .map_or(0, |a| a.len() as u64));
    }
    let not_enabled = v["errors"]
        .as_array()
        .into_iter()
        .flatten()
        .any(|e| e["code"].as_u64() == Some(10042));
    if not_enabled {
        return Ok(0);
    }
    Err(format!("Cloudflare API error: {}", v["errors"]))
}

/// Builds the GraphQL query payload for the busiest day of the last 7 days.
#[must_use]
pub fn busiest_day_graphql_payload(account_id: &str, since_ymd: &str) -> String {
    let query = format!(
        "{{ viewer {{ accounts(filter: {{accountTag: \"{account_id}\"}}) {{ \
         workers: workersInvocationsAdaptive(limit: 10000, filter: {{date_geq: \"{since_ymd}\"}}) {{ sum {{ requests }} dimensions {{ date }} }} \
         pages: pagesFunctionsInvocationsAdaptiveGroups(limit: 10000, filter: {{date_geq: \"{since_ymd}\"}}) {{ sum {{ requests }} dimensions {{ date }} }} \
         d1: d1AnalyticsAdaptiveGroups(limit: 10000, filter: {{date_geq: \"{since_ymd}\"}}) {{ sum {{ rowsRead rowsWritten }} dimensions {{ date }} }} \
         }} }} }}"
    );
    json!({ "query": query }).to_string()
}

/// Parses the GraphQL busiest-day response into `(workers_requests, d1_rows_read, d1_rows_written)`.
pub fn parse_busiest_day_graphql(body: &str) -> Result<(u64, u64, u64), String> {
    let v: Value = serde_json::from_str(body).map_err(|e| format!("invalid JSON: {e}"))?;
    if v["errors"].as_array().is_some_and(|e| !e.is_empty()) {
        return Err(format!("GraphQL errors: {}", v["errors"]));
    }
    let acct = &v["data"]["viewer"]["accounts"][0];
    if acct.is_null() {
        return Err("GraphQL response missing accounts[0]".to_string());
    }

    let mut reqs_by_day: BTreeMap<String, u64> = BTreeMap::new();
    for group_key in ["workers", "pages"] {
        for row in acct[group_key].as_array().into_iter().flatten() {
            if let Some(date) = row["dimensions"]["date"].as_str() {
                let n = row["sum"]["requests"].as_u64().unwrap_or(0);
                *reqs_by_day.entry(date.to_string()).or_insert(0) += n;
            }
        }
    }

    let mut read_by_day: BTreeMap<String, u64> = BTreeMap::new();
    let mut write_by_day: BTreeMap<String, u64> = BTreeMap::new();
    for row in acct["d1"].as_array().into_iter().flatten() {
        if let Some(date) = row["dimensions"]["date"].as_str() {
            let r = row["sum"]["rowsRead"].as_u64().unwrap_or(0);
            let w = row["sum"]["rowsWritten"].as_u64().unwrap_or(0);
            *read_by_day.entry(date.to_string()).or_insert(0) += r;
            *write_by_day.entry(date.to_string()).or_insert(0) += w;
        }
    }

    Ok((
        reqs_by_day.values().copied().max().unwrap_or(0),
        read_by_day.values().copied().max().unwrap_or(0),
        write_by_day.values().copied().max().unwrap_or(0),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_limits_toml_parses_all_cloudflare_keys() {
        let limits = Limits::embedded();
        let pages = limits.get("pages_projects");
        assert_eq!(pages.free, Some(100));
        assert_eq!(pages.budget, Some(25));

        let workers = limits.get("workers");
        assert_eq!(workers.free, Some(100));
        assert_eq!(workers.budget, Some(25));

        let r2 = limits.get("r2_buckets");
        assert_eq!(r2.free, Some(1_000_000));
        assert_eq!(r2.budget, Some(5));

        let d1 = limits.get("d1_databases");
        assert_eq!(d1.free, Some(10));
        assert_eq!(d1.budget, None);
    }

    #[test]
    fn level_matches_free_tiers_sh_ladder() {
        // Budget 25: yellow at 20, red at 25.
        assert_eq!(
            level(19, Some(25), Some(100)),
            (Some(20), Some(25), Status::Green)
        );
        assert_eq!(
            level(20, Some(25), Some(100)),
            (Some(20), Some(25), Status::Yellow)
        );
        assert_eq!(
            level(25, Some(25), Some(100)),
            (Some(20), Some(25), Status::Red)
        );

        // Budget 0 (overrun switch): 0 is green, 1 is red.
        assert_eq!(level(0, Some(0), None), (Some(1), Some(1), Status::Green));
        assert_eq!(level(1, Some(0), None), (Some(1), Some(1), Status::Red));

        // No budget, free 10: yellow at 5 (50%), red at 8 (80%).
        assert_eq!(level(4, None, Some(10)), (Some(5), Some(8), Status::Green));
        assert_eq!(level(5, None, Some(10)), (Some(5), Some(8), Status::Yellow));
        assert_eq!(level(8, None, Some(10)), (Some(5), Some(8), Status::Red));
    }

    #[test]
    fn parses_cloudflare_rest_and_graphql_responses() {
        assert_eq!(
            parse_pages_projects_page(r#"{"success":true,"result":[{"name":"a"},{"name":"b"}]}"#),
            Ok(2)
        );
        assert_eq!(
            parse_workers_list(r#"{"success":true,"result":[{"id":"w1"},{"id":"w2"}]}"#),
            Ok(vec!["w1".to_string(), "w2".to_string()])
        );
        assert_eq!(
            parse_worker_schedules(
                r#"{"success":true,"result":{"schedules":[{"cron":"0 6 * * 2"}]}}"#
            ),
            Ok(1)
        );
        assert_eq!(
            parse_d1_databases(
                r#"{"success":true,"result":[{"file_size":1000},{"file_size":2500}]}"#
            ),
            Ok((2, 3500))
        );
        assert_eq!(
            parse_r2_buckets(
                r#"{"success":false,"errors":[{"code":10042,"message":"enable R2"}]}"#
            ),
            Ok(0)
        );
        assert_eq!(
            parse_r2_buckets(
                r#"{"success":true,"result":{"buckets":[{"name":"jimhillr-artifacts"}]}}"#
            ),
            Ok(1)
        );

        let gql = r#"{"data":{"viewer":{"accounts":[{
          "workers":[{"sum":{"requests":40000},"dimensions":{"date":"2026-12-20"}},
                     {"sum":{"requests":5000},"dimensions":{"date":"2026-12-19"}}],
          "pages":[{"sum":{"requests":20000},"dimensions":{"date":"2026-12-20"}}],
          "d1":[{"sum":{"rowsRead":100,"rowsWritten":90000},"dimensions":{"date":"2026-12-19"}}]}]}}}"#;
        assert_eq!(parse_busiest_day_graphql(gql), Ok((60_000, 100, 90_000)));
    }

    #[test]
    fn evaluate_usage_produces_v2_report_and_counts_red_and_yellow() {
        let limits = Limits::embedded();
        let snap = CloudflareSnapshot {
            pages_projects: Some(20),       // yellow (budget 25 -> yellow 20)
            workers: Some(10),              // green
            cron_triggers: Some(1),         // green
            d1_databases: Some(8),          // red (free 10 -> red 8)
            d1_storage_bytes: Some(8_000),  // green
            r2_buckets: Some(1),            // green (budget 5)
            busiest_workers_requests: None, // skipped
            busiest_d1_rows_read: None,     // skipped
            busiest_d1_rows_written: None,  // skipped
            errors: vec!["analytics: HTTP 403".into()],
        };
        let report = evaluate_usage(&limits, &snap, "2026-12-21T07:00:00Z");
        assert_eq!(report.version, 2);
        assert_eq!(report.yellow, 1);
        assert_eq!(report.red, 1);
        assert_eq!(report.items.len(), 9);
        assert_eq!(report.items[0].status, Status::Yellow);
        assert_eq!(report.items[3].status, Status::Red);
        assert_eq!(report.items[6].status, Status::Skipped);
        assert_eq!(report.errors, ["analytics: HTTP 403"]);
    }

    #[test]
    fn a_failed_read_keeps_why() {
        let mut snap = CloudflareSnapshot::default();
        assert_eq!(snap.keep("Pages projects", Ok(3)), Some(3));
        let none: Option<u64> = snap.keep("D1 databases", Err("HTTP 403".into()));
        assert_eq!(none, None);
        assert_eq!(snap.errors, ["D1 databases: HTTP 403"]);
    }

    #[test]
    fn a_run_without_a_token_still_reports() {
        let report = UsageReport::failed("2026-12-24T06:40:00Z", "TOKEN unset");
        let json = serde_json::to_value(&report).unwrap();
        assert_eq!(json["taken_at"], "2026-12-24T06:40:00Z");
        assert_eq!(json["errors"][0], "TOKEN unset");
        assert_eq!(json["items"], json!([]));
    }
}
