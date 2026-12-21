//! Cuts a `jimhillr-gate` App webhook down to the small event the relay
//! keeps for `claude/*` branches (forge issue
//! `relay-change-status-from-webhooks`). The relay answers threads'
//! `GET /changes/<branch>[/checks|/reviews]` from what it keeps, instead of reading
//! GitHub every time; [`crate::relay_feed_glue`] sends the event over the
//! `RELAY` service binding. The relay's side is
//! `secrets/service/src/change_feed.rs` (moving to `forge/relay`, forge
//! decision 0015). Pure, so `cargo test` checks it.

use serde_json::{Value, json};

/// The branches the relay serves (forge decision 0014).
pub const BRANCH_PREFIX: &str = "claude/";

/// The event to forward, or `None` when the relay has no use for it:
/// another repository, a branch outside `claude/*`, a pull request from a
/// fork, or an event other than `pull_request`, `pull_request_review` and
/// `check_run`.
#[must_use]
pub fn compact(event: &str, payload: &Value, repo: &str) -> Option<Value> {
    let s = |p: &str| payload.pointer(p).and_then(Value::as_str).unwrap_or("");
    if s("/repository/full_name") != repo {
        return None;
    }
    match event {
        "pull_request" => {
            let branch = s("/pull_request/head/ref");
            // A fork could name its branch claude/*; only this repo's count.
            if !branch.starts_with(BRANCH_PREFIX) || s("/pull_request/head/repo/full_name") != repo
            {
                return None;
            }
            let merged = payload
                .pointer("/pull_request/merged")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            Some(json!({
                "kind": "change",
                "branch": branch,
                "number": payload.pointer("/pull_request/number").and_then(Value::as_u64)?,
                "url": s("/pull_request/html_url"),
                "state": if merged { "merged" } else { s("/pull_request/state") },
                "draft": payload.pointer("/pull_request/draft").and_then(Value::as_bool).unwrap_or(false),
                "title": s("/pull_request/title"),
                "head_sha": nonempty(s("/pull_request/head/sha"))?,
                "node_id": s("/pull_request/node_id"),
            }))
        }
        "pull_request_review" => {
            let branch = s("/pull_request/head/ref");
            if !branch.starts_with(BRANCH_PREFIX) || s("/pull_request/head/repo/full_name") != repo
            {
                return None;
            }
            // Only who decided what, on which commit: never the review's text.
            Some(json!({
                "kind": "review",
                "branch": branch,
                "number": payload.pointer("/pull_request/number").and_then(Value::as_u64)?,
                "id": payload.pointer("/review/id").and_then(Value::as_u64)?,
                "login": nonempty(s("/review/user/login"))?,
                "state": review_state(s("/action"), s("/review/state")),
                "commit": s("/review/commit_id"),
                "at": s("/review/submitted_at"),
            }))
        }
        "check_run" => {
            let branch = s("/check_run/check_suite/head_branch");
            if !branch.starts_with(BRANCH_PREFIX) {
                return None;
            }
            Some(json!({
                "kind": "check",
                "branch": branch,
                "head_sha": nonempty(s("/check_run/head_sha"))?,
                "id": payload.pointer("/check_run/id").and_then(Value::as_u64)?,
                "name": nonempty(s("/check_run/name"))?,
                "status": s("/check_run/status"),
                "conclusion": s("/check_run/conclusion"),
                "url": s("/check_run/html_url"),
            }))
        }
        _ => None,
    }
}

/// A review's state as the REST reviews API spells it (`APPROVED`,
/// `CHANGES_REQUESTED`, `COMMENTED`, `DISMISSED`); the webhook spells it in
/// lower case, and a `dismissed` action is what dismissed it.
fn review_state(action: &str, state: &str) -> String {
    if action == "dismissed" {
        "DISMISSED".to_string()
    } else {
        state.to_ascii_uppercase()
    }
}

fn nonempty(s: &str) -> Option<&str> {
    (!s.is_empty()).then_some(s)
}

#[cfg(test)]
mod tests {
    use super::*;

    const REPO: &str = "jimhillr/monorepo";

    fn pr(branch: &str, head_repo: &str, merged: bool) -> Value {
        json!({
            "action": "synchronize",
            "repository": {"full_name": REPO},
            "pull_request": {
                "number": 12, "html_url": "https://github.com/jimhillr/monorepo/pull/12",
                "state": if merged { "closed" } else { "open" }, "merged": merged,
                "draft": true, "title": "T", "node_id": "PR_x",
                "head": {"ref": branch, "sha": "abc", "repo": {"full_name": head_repo}}
            }
        })
    }

    fn run(branch: Option<&str>, conclusion: Value) -> Value {
        json!({
            "action": "completed",
            "repository": {"full_name": REPO},
            "check_run": {
                "id": 99, "name": "CI result", "head_sha": "abc", "status": "completed",
                "conclusion": conclusion, "html_url": "h",
                "check_suite": {"head_branch": branch}
            }
        })
    }

    #[test]
    fn a_claude_pull_request_is_forwarded() {
        let ev = compact("pull_request", &pr("claude/x", REPO, false), REPO);
        let ev = ev.unwrap_or_else(|| panic!("forwarded"));
        assert_eq!(ev["kind"], "change");
        assert_eq!(ev["branch"], "claude/x");
        assert_eq!(ev["number"], 12);
        assert_eq!(ev["state"], "open");
        assert_eq!(ev["head_sha"], "abc");
        let merged = compact("pull_request", &pr("claude/x", REPO, true), REPO);
        assert_eq!(merged.map(|v| v["state"].clone()), Some(json!("merged")));
    }

    #[test]
    fn other_branches_forks_and_repos_are_not() {
        assert!(compact("pull_request", &pr("main", REPO, false), REPO).is_none());
        assert!(
            compact(
                "pull_request",
                &pr("claude/x", "someone/monorepo", false),
                REPO
            )
            .is_none()
        );
        assert!(compact("pull_request", &pr("claude/x", REPO, false), "other/repo").is_none());
        assert!(compact("check_run", &run(Some("feature/y"), json!("success")), REPO).is_none());
        assert!(compact("check_run", &run(None, json!("success")), REPO).is_none());
        assert!(compact("push", &pr("claude/x", REPO, false), REPO).is_none());
    }

    fn review(action: &str, state: &str, head_repo: &str) -> Value {
        json!({
            "action": action,
            "repository": {"full_name": REPO},
            "review": {
                "id": 5, "state": state, "commit_id": "abc", "body": "secret words",
                "submitted_at": "2026-12-20T23:00:00Z", "user": {"login": "jimhillr"}
            },
            "pull_request": {
                "number": 12,
                "head": {"ref": "claude/x", "sha": "abc", "repo": {"full_name": head_repo}}
            }
        })
    }

    #[test]
    fn a_review_is_forwarded_without_its_text() {
        let ev = compact(
            "pull_request_review",
            &review("submitted", "approved", REPO),
            REPO,
        );
        let ev = ev.unwrap_or_else(|| panic!("forwarded"));
        assert_eq!(ev["kind"], "review");
        assert_eq!(ev["branch"], "claude/x");
        assert_eq!(ev["number"], 12);
        assert_eq!(ev["id"], 5);
        assert_eq!(ev["login"], "jimhillr");
        assert_eq!(ev["state"], "APPROVED");
        assert_eq!(ev["commit"], "abc");
        assert!(!ev.to_string().contains("secret words"));
        let gone = compact(
            "pull_request_review",
            &review("dismissed", "approved", REPO),
            REPO,
        );
        assert_eq!(gone.map(|v| v["state"].clone()), Some(json!("DISMISSED")));
        let fork = review("submitted", "approved", "someone/monorepo");
        assert!(compact("pull_request_review", &fork, REPO).is_none());
    }

    #[test]
    fn a_check_run_is_forwarded_with_its_id() {
        let ev = compact("check_run", &run(Some("claude/x"), json!("success")), REPO);
        let ev = ev.unwrap_or_else(|| panic!("forwarded"));
        assert_eq!(ev["kind"], "check");
        assert_eq!(
            (ev["id"].as_u64(), ev["conclusion"].as_str()),
            (Some(99), Some("success"))
        );
        let running = compact("check_run", &run(Some("claude/x"), Value::Null), REPO);
        assert_eq!(running.map(|v| v["conclusion"].clone()), Some(json!("")));
    }
}
