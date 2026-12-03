//! What the merger reads from a GitHub pull request: human approvals on
//! its exact head commit, and whether Pull Request CI passed there. Pure,
//! so `cargo test` checks it natively; `github_glue.rs` does the reads.

use std::collections::BTreeMap;

use serde_json::Value;

use crate::decide::is_machine;

fn s<'a>(v: &'a Value, k: &str) -> Option<&'a str> {
    v.get(k).and_then(Value::as_str)
}

/// The humans whose latest review decision approves exactly `sha`, oldest
/// first, as (name, login, at). Machines and every `NAME[bot]` never count.
pub fn human_approvals(reviews: &[Value], sha: &str) -> Vec<(String, String, String)> {
    let logins = ci_gate::github::approvals(reviews, sha);
    let mut out: Vec<(String, String, String)> = logins
        .into_iter()
        .filter(|l| !is_machine(l))
        .filter_map(|login| {
            let at = reviews
                .iter()
                .filter(|r| {
                    r.get("user").and_then(|u| s(u, "login")) == Some(login.as_str())
                        && s(r, "state") == Some("APPROVED")
                        && s(r, "commit_id") == Some(sha)
                })
                .filter_map(|r| s(r, "submitted_at"))
                .max()?
                .to_string();
            Some((login.clone(), login, at))
        })
        .collect();
    out.sort_by(|a, b| a.2.cmp(&b.2));
    out
}

/// The Pull Request CI workflow's final job, which passes only when every
/// changed project's CI and the secret scan passed
/// (.github/workflows/pull-request-ci.yml). Without it, a commit whose only
/// check runs were some small workflow would look green.
pub const REQUIRED_CHECK: &str = "CI result";

/// Deduplication key for a check run: `(app.slug, name)` when `name` is
/// present, or the run's array index when `name` is missing so unnamed
/// entries never hide each other.
#[derive(Eq, PartialEq, Ord, PartialOrd)]
enum CheckKey<'a> {
    Named(Option<&'a str>, &'a str),
    Unnamed(usize),
}

/// Ordering key so only the latest run of each check counts (for example
/// when `concurrency: cancel-in-progress: true` cancels an earlier run and
/// a newer run succeeds).
#[derive(Eq, PartialEq, Ord, PartialOrd)]
struct RunOrder<'a> {
    /// An unstarted pending run (`status != "completed"` and no `started_at`)
    /// sorts after already-started runs so a queued re-run cannot be hidden
    /// by an earlier completed run.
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
fn latest_runs(list: &[Value]) -> Vec<&Value> {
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

/// Every check's latest run on the head commit finished and passed (GitHub's
/// `commits/:sha/check-runs`), and GitHub Actions' `REQUIRED_CHECK` is one
/// of them. Earlier runs of the same check (for example a run cancelled by
/// `concurrency: cancel-in-progress`) are ignored when a newer run exists.
///
/// # Errors
///
/// Returns a wait reason when no checks have run, more than one page of
/// runs exists, `REQUIRED_CHECK` from GitHub Actions is missing, or any
/// check's latest run is still running or ended unsuccessfully.
pub fn checks_green(runs: &Value) -> Result<(), String> {
    let list = runs
        .get("check_runs")
        .and_then(Value::as_array)
        .map_or(&[][..], Vec::as_slice);
    let total = runs.get("total_count").and_then(Value::as_u64).unwrap_or(0);
    if list.is_empty() {
        return Err("no checks have run on the head yet".into());
    }
    if usize::try_from(total) != Ok(list.len()) {
        return Err(format!("{total} check runs, more than one page"));
    }
    let latest = latest_runs(list);
    let required = latest.iter().any(|r| {
        s(r, "name") == Some(REQUIRED_CHECK)
            && r.get("app").and_then(|a| s(a, "slug")) == Some("github-actions")
    });
    if !required {
        return Err(format!("no {REQUIRED_CHECK} check from GitHub Actions yet"));
    }
    for r in latest {
        let name = s(r, "name").unwrap_or("a check");
        if s(r, "status") != Some("completed") {
            return Err(format!("{name} is still running"));
        }
        if !matches!(s(r, "conclusion"), Some("success" | "neutral" | "skipped")) {
            return Err(format!(
                "{name} ended {}",
                s(r, "conclusion").unwrap_or("without a conclusion")
            ));
        }
    }
    Ok(())
}

/// Whether some check's latest run on the commit hasn't finished yet, so
/// green may still come. No runs at all means nothing is coming.
pub fn checks_running(runs: &Value) -> bool {
    runs.get("check_runs")
        .and_then(Value::as_array)
        .is_some_and(|l| {
            latest_runs(l)
                .iter()
                .any(|r| s(r, "status") != Some("completed"))
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn running_means_some_check_has_not_finished() {
        assert!(!checks_running(
            &json!({"total_count": 0, "check_runs": []})
        ));
        assert!(!checks_running(&json!("Not Found")));
        let done = json!({"name": "a", "status": "completed", "conclusion": "failure"});
        let going = json!({"name": "b", "status": "in_progress"});
        assert!(!checks_running(&json!({"check_runs": [done.clone()]})));
        assert!(checks_running(&json!({"check_runs": [done, going]})));
    }
    use serde_json::json;

    const SHA: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

    fn review(who: &str, state: &str, sha: &str, at: &str, id: u64) -> Value {
        json!({"id": id, "user": {"login": who}, "state": state, "commit_id": sha, "submitted_at": at})
    }

    #[test]
    fn only_human_approvals_of_the_head_count() {
        let r = [
            review("jimhillr", "APPROVED", "old", "2026-11-29T01:00:00Z", 1),
            review("jimhillr", "APPROVED", SHA, "2026-11-29T02:00:00Z", 2),
            review(
                "jimhillr-agt-app[bot]",
                "APPROVED",
                SHA,
                "2026-11-29T02:01:00Z",
                3,
            ),
            review("jimhillr-gate", "APPROVED", SHA, "2026-11-29T02:02:00Z", 4),
            review("pat", "APPROVED", SHA, "2026-11-29T02:03:00Z", 5),
            review("pat", "CHANGES_REQUESTED", SHA, "2026-11-29T02:04:00Z", 6),
        ];
        assert_eq!(
            human_approvals(&r, SHA),
            vec![(
                "jimhillr".to_string(),
                "jimhillr".to_string(),
                "2026-11-29T02:00:00Z".to_string()
            )]
        );
    }

    #[test]
    fn checks_must_all_have_passed() {
        let run = |name: &str, status: &str, c: Option<&str>| json!({"name": name, "status": status, "conclusion": c, "app": {"slug": "github-actions"}});
        let ci = || run(REQUIRED_CHECK, "completed", Some("success"));
        let page = |runs: Vec<Value>| json!({"total_count": runs.len(), "check_runs": runs});
        assert!(checks_green(&page(vec![ci(), run("x", "completed", Some("skipped"))])).is_ok());
        assert!(checks_green(&page(vec![])).is_err());
        // A small workflow alone, or a CI result from another app, isn't CI.
        assert!(
            checks_green(&page(vec![run(
                "Agent Skills",
                "completed",
                Some("success")
            )]))
            .is_err()
        );
        let mut fake = ci();
        fake["app"]["slug"] = json!("someone-else");
        assert!(checks_green(&page(vec![fake])).is_err());
        assert!(checks_green(&page(vec![ci(), run("x", "in_progress", None)])).is_err());
        assert!(checks_green(&page(vec![ci(), run("x", "completed", Some("failure"))])).is_err());
        assert!(checks_green(&json!({"total_count": 101, "check_runs": [ci()]})).is_err());
    }

    fn run_at(name: &str, status: &str, conclusion: Option<&str>, started_at: &str) -> Value {
        json!({
            "name": name,
            "status": status,
            "conclusion": conclusion,
            "started_at": started_at,
            "app": {"slug": "github-actions"},
        })
    }

    fn ci_ok() -> Value {
        run_at(
            REQUIRED_CHECK,
            "completed",
            Some("success"),
            "2026-12-02T10:00:00Z",
        )
    }

    fn page(runs: &[Value]) -> Value {
        json!({"total_count": runs.len(), "check_runs": runs})
    }

    #[test]
    fn superseded_cancelled_run_is_ignored() {
        let earlier = run_at(
            "Human review label",
            "completed",
            Some("cancelled"),
            "2026-12-02T10:00:00Z",
        );
        let newer = run_at(
            "Human review label",
            "completed",
            Some("success"),
            "2026-12-02T10:00:04Z",
        );
        // Works regardless of the order GitHub returns check runs in.
        assert!(checks_green(&page(&[ci_ok(), earlier.clone(), newer.clone()])).is_ok());
        assert!(checks_green(&page(&[ci_ok(), newer, earlier])).is_ok());

        // Superseded cancelled run of CI result itself also passes.
        let cancelled_ci = run_at(
            REQUIRED_CHECK,
            "completed",
            Some("cancelled"),
            "2026-12-02T09:59:00Z",
        );
        assert!(checks_green(&page(&[cancelled_ci, ci_ok()])).is_ok());
    }

    #[test]
    fn rerun_passing_after_failure_is_green() {
        let failed = run_at(
            "Audit",
            "completed",
            Some("failure"),
            "2026-12-02T10:00:00Z",
        );
        let passed = run_at(
            "Audit",
            "completed",
            Some("success"),
            "2026-12-02T10:05:00Z",
        );
        assert!(checks_green(&page(&[ci_ok(), failed, passed])).is_ok());

        let failed_lint = run_at("Lint", "completed", Some("failure"), "2026-12-02T10:00:00Z");
        let neutral = run_at("Lint", "completed", Some("neutral"), "2026-12-02T10:01:00Z");
        assert!(checks_green(&page(&[ci_ok(), failed_lint, neutral])).is_ok());
    }

    #[test]
    fn newer_non_green_run_fails_even_if_earlier_succeeded() {
        let earlier_ok = run_at(
            "Human review label",
            "completed",
            Some("success"),
            "2026-12-02T10:00:00Z",
        );
        let cancelled = run_at(
            "Human review label",
            "completed",
            Some("cancelled"),
            "2026-12-02T10:01:00Z",
        );
        let failed = run_at(
            "Human review label",
            "completed",
            Some("failure"),
            "2026-12-02T10:01:00Z",
        );
        let running = run_at(
            "Human review label",
            "in_progress",
            None,
            "2026-12-02T10:01:00Z",
        );
        let queued = json!({
            "id": 99,
            "name": "Human review label",
            "status": "queued",
            "conclusion": null,
            "started_at": null,
            "app": {"slug": "github-actions"},
        });

        assert!(checks_green(&page(&[ci_ok(), earlier_ok.clone(), cancelled])).is_err());
        assert!(checks_green(&page(&[ci_ok(), earlier_ok.clone(), failed])).is_err());
        assert!(checks_green(&page(&[ci_ok(), earlier_ok.clone(), running])).is_err());
        assert!(checks_green(&page(&[ci_ok(), earlier_ok, queued])).is_err());
    }

    #[test]
    fn dedup_keys_by_app_slug_and_falls_back_to_name() {
        // Another app with the same check name must not supersede a failed GitHub Actions check.
        let failed_ci = run_at(
            REQUIRED_CHECK,
            "completed",
            Some("failure"),
            "2026-12-02T10:00:00Z",
        );
        let mut other_app_ci = run_at(
            REQUIRED_CHECK,
            "completed",
            Some("success"),
            "2026-12-02T10:05:00Z",
        );
        other_app_ci["app"]["slug"] = json!("someone-else");
        assert!(checks_green(&page(&[failed_ci, other_app_ci])).is_err());

        // Checks without app.slug still deduplicate by name.
        let no_app_old = json!({"name": "External", "status": "completed", "conclusion": "failure", "started_at": "2026-12-02T10:00:00Z"});
        let no_app_new = json!({"name": "External", "status": "completed", "conclusion": "success", "started_at": "2026-12-02T10:01:00Z"});
        assert!(checks_green(&page(&[ci_ok(), no_app_old, no_app_new])).is_ok());
    }

    #[test]
    fn dedup_tie_breaks_by_id_completed_at_and_running_status() {
        // Same started_at breaks ties by id.
        let mut old_id = run_at(
            "Human review label",
            "completed",
            Some("cancelled"),
            "2026-12-02T10:00:00Z",
        );
        old_id["id"] = json!(100);
        let mut new_id = run_at(
            "Human review label",
            "completed",
            Some("success"),
            "2026-12-02T10:00:00Z",
        );
        new_id["id"] = json!(101);
        assert!(checks_green(&page(&[ci_ok(), new_id, old_id])).is_ok());

        // Same started_at without id breaks ties by completed_at.
        let mut old_done = run_at(
            "Human review label",
            "completed",
            Some("cancelled"),
            "2026-12-02T10:00:00Z",
        );
        old_done["completed_at"] = json!("2026-12-02T10:00:01Z");
        let mut new_done = run_at(
            "Human review label",
            "completed",
            Some("success"),
            "2026-12-02T10:00:00Z",
        );
        new_done["completed_at"] = json!("2026-12-02T10:00:10Z");
        assert!(checks_green(&page(&[ci_ok(), new_done, old_done])).is_ok());

        // checks_running evaluates only the latest run per check.
        let stale_running = run_at(
            "Human review label",
            "in_progress",
            None,
            "2026-12-02T10:00:00Z",
        );
        let newer_done = run_at(
            "Human review label",
            "completed",
            Some("success"),
            "2026-12-02T10:01:00Z",
        );
        assert!(!checks_running(&page(&[stale_running, newer_done])));
    }
}
