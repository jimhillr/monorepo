//! What the merger does with one GitHub pull request (forge plan
//! 2026-11-github-parallel-forge.md, phase 2). Pure, so `cargo test` checks
//! it natively; the glue in `github_glue.rs` only reads and writes.
//!
//! A pull request into main lands when it has a human approval on its exact
//! head commit, every check run on that commit has passed, GitHub can merge
//! it, and the gate's rules (forge/ci/gate's `github::decide`, the same
//! reviewers.toml as GitLab) pass. The merger then posts `jimhillr/gate`
//! as the `jimhillr-gate` App and squash-merges with the audit trailers.

use serde_json::{Value, json};

use crate::decide::{audit_message, is_machine};

/// The status context main's `Gate` ruleset requires from the gate App
/// (infra `GATE_CHECK`).
pub const GATE_CONTEXT: &str = "jimhillr/gate";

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

/// GitHub can merge it: not a draft, no conflict. `blocked` is expected,
/// because the ruleset waits for the status the merger is about to post.
pub fn mergeable(pr: &Value) -> Result<(), String> {
    if pr.get("draft").and_then(Value::as_bool) == Some(true) {
        return Err("draft".into());
    }
    match pr.get("mergeable").and_then(Value::as_bool) {
        Some(true) => {}
        Some(false) => return Err("conflicts: the owning agent resolves them".into()),
        None => return Err("GitHub is still checking mergeability".into()),
    }
    match s(pr, "mergeable_state") {
        Some("clean" | "blocked" | "unstable" | "has_hooks") => Ok(()),
        other => Err(format!("GitHub says {}", other.unwrap_or("unknown"))),
    }
}

/// The `jimhillr/gate` success status for `verdict`, within GitHub's 140
/// characters.
pub fn status_body(verdict: &str) -> Value {
    let mut d: String = verdict.chars().take(140).collect();
    if d.len() < verdict.len() {
        d = d.chars().take(139).collect::<String>() + "…";
    }
    json!({"state": "success", "context": GATE_CONTEXT, "description": d})
}

/// The squash merge: pinned to `sha`, with the audit record as trailers.
pub fn merge_body(
    pr: &Value,
    sha: &str,
    approvals: &[(String, String, String)],
    verdict: &str,
    commit_messages: &[String],
) -> Value {
    let number = pr.get("number").and_then(Value::as_u64).unwrap_or(0);
    let message = audit_message(
        s(pr, "title").unwrap_or(""),
        &format!("#{number}"),
        s(pr, "html_url").unwrap_or(""),
        "github",
        approvals,
        Some(verdict),
        &format!("Gate-run: forge merger on {sha}"),
        commit_messages,
    );
    let (title, body) = message.split_once("\n\n").unwrap_or((&message, ""));
    json!({
        "sha": sha,
        "merge_method": "squash",
        "commit_title": title,
        "commit_message": body,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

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

    #[test]
    fn mergeable_allows_only_the_gate_block() {
        let pr = |m: Option<bool>, st: &str| json!({"draft": false, "mergeable": m, "mergeable_state": st});
        assert!(mergeable(&pr(Some(true), "blocked")).is_ok());
        assert!(mergeable(&pr(Some(true), "clean")).is_ok());
        assert!(mergeable(&pr(None, "unknown")).is_err());
        assert!(mergeable(&pr(Some(false), "dirty")).is_err());
        assert!(mergeable(&pr(Some(true), "behind")).is_err());
        assert!(
            mergeable(&json!({"draft": true, "mergeable": true, "mergeable_state": "clean"}))
                .is_err()
        );
    }

    #[test]
    fn the_status_fits_and_the_merge_carries_the_audit_record() {
        let long = "x".repeat(200);
        let d = status_body(&long)["description"]
            .as_str()
            .unwrap_or("")
            .to_string();
        assert_eq!(d.chars().count(), 140);
        let pr = json!({"number": 12, "title": "Fix it", "html_url": "https://github.com/jimhillr/monorepo/pull/12"});
        let a = vec![(
            "jimhillr".to_string(),
            "jimhillr".to_string(),
            "2026-11-29T02:00:00Z".to_string(),
        )];
        let b = merge_body(
            &pr,
            SHA,
            &a,
            "#12 approved after its head commit: jimhillr (change-reviewer for forge)",
            &["one\n\nCo-Authored-By: Claude <noreply@anthropic.com>".to_string()],
        );
        assert_eq!(b["sha"], SHA);
        assert_eq!(b["merge_method"], "squash");
        assert_eq!(b["commit_title"], "Fix it (#12)");
        assert_eq!(
            b["commit_message"],
            format!(
                "Merge-request: https://github.com/jimhillr/monorepo/pull/12\n\
                 Approved-by: jimhillr <github:jimhillr> at 2026-11-29T02:00:00Z\n\
                 Gate: #12 approved after its head commit: jimhillr (change-reviewer for forge)\n\
                 Gate-run: forge merger on {SHA}\n\
                 Co-authored-by: Claude <noreply@anthropic.com>\n"
            )
        );
    }
}
