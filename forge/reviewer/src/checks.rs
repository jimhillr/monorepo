//! GitHub check-run deduplication and commit-status evaluation.
//!
//! Only the latest run of each `(app.slug, name)` check counts, so an earlier
//! run cancelled by `concurrency: cancel-in-progress: true` is ignored once a
//! newer run passes, while a queued or in-progress re-run is never hidden by
//! an earlier green run. Matches `forge/merger/src/hub.rs`.

use std::collections::BTreeMap;

use serde_json::Value;

/// Required Pull Request CI aggregator job (`.github/workflows/pull-request-ci.yml`).
pub const CI_RESULT_CHECK: &str = "CI result";

/// Required PR summary check for non-Dependabot PRs (`.github/workflows/pull-request-summary.yml`).
pub const PR_SUMMARY_CHECK: &str = "PR summary";

fn s<'a>(v: &'a Value, k: &str) -> Option<&'a str> {
    v.get(k).and_then(Value::as_str)
}

#[derive(Eq, PartialEq, Ord, PartialOrd)]
enum CheckKey<'a> {
    Named(Option<&'a str>, &'a str),
    Unnamed(usize),
}

#[derive(Eq, PartialEq, Ord, PartialOrd)]
struct RunOrder<'a> {
    /// An unstarted pending run (`status != "completed"` and no `started_at`)
    /// sorts after already-started runs so a queued re-run cannot be hidden by
    /// an earlier completed run.
    unstarted_pending: bool,
    started_at: &'a str,
    id: u64,
    pending: bool,
    completed_at: &'a str,
    index: usize,
}

fn check_key(run: &Value, index: usize) -> CheckKey<'_> {
    let app = run.get("app").and_then(|a| s(a, "slug"));
    match s(run, "name") {
        Some(name) => CheckKey::Named(app, name),
        None => CheckKey::Unnamed(index),
    }
}

fn run_order(run: &Value, index: usize) -> RunOrder<'_> {
    let started_at = s(run, "started_at").unwrap_or("");
    let completed_at = s(run, "completed_at").unwrap_or("");
    let id = run.get("id").and_then(Value::as_u64).unwrap_or(0);
    let pending = s(run, "status") != Some("completed");
    RunOrder {
        unstarted_pending: pending && started_at.is_empty(),
        started_at,
        id,
        pending,
        completed_at,
        index,
    }
}

/// Keep only the latest check run for each `(app.slug, name)` pair.
pub fn latest_runs(list: &[Value]) -> Vec<&Value> {
    let mut latest: BTreeMap<CheckKey<'_>, (RunOrder<'_>, &Value)> = BTreeMap::new();
    for (index, run) in list.iter().enumerate() {
        let key = check_key(run, index);
        let order = run_order(run, index);
        match latest.get_mut(&key) {
            Some(entry) if entry.0 < order => *entry = (order, run),
            Some(_) => {}
            None => {
                latest.insert(key, (order, run));
            }
        }
    }
    latest.into_values().map(|(_, run)| run).collect()
}

/// Verifies every deduplicated check run and commit status on the head commit
/// is green, and every check in `required_github_actions` passed from
/// `github-actions`.
///
/// # Errors
///
/// Returns a skip reason if no checks exist, check runs were truncated across
/// pages, any required GitHub Actions check is missing or not `success`, any
/// latest check run is still running or failed/cancelled, or any commit status
/// is not `success`.
pub fn checks_green(
    check_runs_response: &Value,
    combined_status: &Value,
    required_github_actions: &[&str],
) -> Result<(), String> {
    let list = check_runs_response
        .get("check_runs")
        .and_then(Value::as_array)
        .map_or(&[][..], Vec::as_slice);
    let total = check_runs_response
        .get("total_count")
        .and_then(Value::as_u64)
        .unwrap_or(0);
    if list.is_empty() {
        return Err("no checks have run on the head commit yet".into());
    }
    if usize::try_from(total) != Ok(list.len()) {
        return Err(format!("{total} check runs exceed single-page limit"));
    }

    let latest = latest_runs(list);

    for required in required_github_actions {
        let passed = latest.iter().any(|r| {
            s(r, "name") == Some(*required)
                && r.get("app").and_then(|a| s(a, "slug")) == Some("github-actions")
                && s(r, "status") == Some("completed")
                && s(r, "conclusion") == Some("success")
        });
        if !passed {
            return Err(format!(
                "required GitHub Actions check '{required}' has not succeeded"
            ));
        }
    }

    for run in latest {
        let name = s(run, "name").unwrap_or("unnamed check");
        if s(run, "status") != Some("completed") {
            return Err(format!("check '{name}' is still running"));
        }
        if !matches!(
            s(run, "conclusion"),
            Some("success" | "neutral" | "skipped")
        ) {
            return Err(format!(
                "check '{name}' ended {}",
                s(run, "conclusion").unwrap_or("without a conclusion")
            ));
        }
    }

    if let Some(statuses) = combined_status.get("statuses").and_then(Value::as_array) {
        for status in statuses {
            let state = s(status, "state").unwrap_or("unknown");
            if state != "success" {
                let context = s(status, "context").unwrap_or("commit status");
                return Err(format!("status '{context}' is {state}"));
            }
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn run_at(name: &str, status: &str, conclusion: Option<&str>, started_at: &str) -> Value {
        json!({
            "name": name,
            "status": status,
            "conclusion": conclusion,
            "started_at": started_at,
            "app": {"slug": "github-actions"},
        })
    }

    fn page(runs: &[Value]) -> Value {
        json!({"total_count": runs.len(), "check_runs": runs})
    }

    fn empty_status() -> Value {
        json!({"statuses": []})
    }

    #[test]
    fn ignores_superseded_cancelled_run_when_newer_succeeded() {
        let ci_cancelled = run_at(
            CI_RESULT_CHECK,
            "completed",
            Some("cancelled"),
            "2026-12-02T10:00:00Z",
        );
        let ci_ok = run_at(
            CI_RESULT_CHECK,
            "completed",
            Some("success"),
            "2026-12-02T10:01:00Z",
        );
        let pr_summary = run_at(
            PR_SUMMARY_CHECK,
            "completed",
            Some("success"),
            "2026-12-02T10:00:30Z",
        );
        assert!(
            checks_green(
                &page(&[ci_cancelled, ci_ok, pr_summary]),
                &empty_status(),
                &[CI_RESULT_CHECK, PR_SUMMARY_CHECK],
            )
            .is_ok()
        );
    }

    #[test]
    fn rejects_queued_rerun_after_earlier_green_run() {
        let earlier = run_at(
            CI_RESULT_CHECK,
            "completed",
            Some("success"),
            "2026-12-02T10:00:00Z",
        );
        let queued = json!({
            "id": 99,
            "name": CI_RESULT_CHECK,
            "status": "queued",
            "conclusion": null,
            "started_at": null,
            "app": {"slug": "github-actions"},
        });
        assert!(
            checks_green(
                &page(&[earlier, queued]),
                &empty_status(),
                &[CI_RESULT_CHECK]
            )
            .is_err()
        );
    }

    #[test]
    fn requires_ci_result_from_github_actions_and_green_statuses() {
        let mut spoofed = run_at(
            CI_RESULT_CHECK,
            "completed",
            Some("success"),
            "2026-12-02T10:00:00Z",
        );
        spoofed["app"]["slug"] = json!("other-app");
        assert!(checks_green(&page(&[spoofed]), &empty_status(), &[CI_RESULT_CHECK]).is_err());

        let ci = run_at(
            CI_RESULT_CHECK,
            "completed",
            Some("success"),
            "2026-12-02T10:00:00Z",
        );
        let failing_status = json!({"statuses": [{"context": "ext", "state": "failure"}]});
        assert!(checks_green(&page(&[ci]), &failing_status, &[CI_RESULT_CHECK]).is_err());
    }
}
