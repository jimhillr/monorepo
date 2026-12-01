//! What the merger reads from a GitHub pull request: human approvals on
//! its exact head commit, and whether Pull Request CI passed there. Pure,
//! so `cargo test` checks it natively; `github_glue.rs` does the reads.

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

/// Every check run on the head commit finished and passed (GitHub's
/// `commits/:sha/check-runs`), and GitHub Actions' `REQUIRED_CHECK` is one
/// of them. None yet, one pending or more than a page all mean wait.
pub fn checks_green(runs: &Value) -> Result<(), String> {
    let list = runs
        .get("check_runs")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let total = runs.get("total_count").and_then(Value::as_u64).unwrap_or(0);
    if list.is_empty() {
        return Err("no checks have run on the head yet".into());
    }
    if total as usize != list.len() {
        return Err(format!("{total} check runs, more than one page"));
    }
    let required = list.iter().any(|r| {
        s(r, "name") == Some(REQUIRED_CHECK)
            && r.get("app").and_then(|a| s(a, "slug")) == Some("github-actions")
    });
    if !required {
        return Err(format!("no {REQUIRED_CHECK} check from GitHub Actions yet"));
    }
    for r in &list {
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

/// Whether some check run on the commit hasn't finished yet, so green may
/// still come. No runs at all means nothing is coming.
pub fn checks_running(runs: &Value) -> bool {
    runs.get("check_runs")
        .and_then(Value::as_array)
        .is_some_and(|l| l.iter().any(|r| s(r, "status") != Some("completed")))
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
}
