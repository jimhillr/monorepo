//! What the merger reads from a GitHub pull request: human approvals on
//! its exact head commit, and whether Pull Request CI passed there. Pure,
//! so `cargo test` checks it natively; `github_glue.rs` does the reads.

use ci_gate::checks::latest_runs;
use ci_gate::policy::Policy;
use serde_json::Value;

use crate::decide::is_machine;

/// Known GitHub auto-reviewer login checked before `standards/reviewers.toml`
/// has been fetched on a run so unapproved/other-bot PRs short-circuit without
/// spending subrequests. Once `policy` is loaded from `main`,
/// `Policy::is_auto_reviewer` is authoritative.
pub const GITHUB_AUTO_REVIEWER_CANDIDATE: &str = "jimhillr-reviewer-app[bot]";

fn s<'a>(v: &'a Value, k: &str) -> Option<&'a str> {
    v.get(k).and_then(Value::as_str)
}

fn approval_entries(
    reviews: &[Value],
    sha: &str,
    keep: impl Fn(&str) -> bool,
) -> Vec<(String, String, String)> {
    let logins = ci_gate::github::approvals(reviews, sha);
    let mut out: Vec<(String, String, String)> = logins
        .into_iter()
        .filter(|l| keep(l))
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

/// The humans whose latest review decision approves exactly `sha`, oldest
/// first, as (name, login, at). Machines and every `NAME[bot]` never count.
pub fn human_approvals(reviews: &[Value], sha: &str) -> Vec<(String, String, String)> {
    approval_entries(reviews, sha, |l| !is_machine(l))
}

/// Whether `reviews` contains an approval on `sha` worth evaluating with
/// `ci_gate::github::decide`: any human approval, or an approval from a
/// configured GitHub `auto_reviewer` (or `GITHUB_AUTO_REVIEWER_CANDIDATE`
/// before `standards/reviewers.toml` is loaded). Ignores agent/gate/unknown
/// bots so subrequests aren't spent on unapproved PRs.
#[must_use]
pub fn has_candidate_approval(reviews: &[Value], sha: &str, policy: Option<&Policy>) -> bool {
    ci_gate::github::approvals(reviews, sha).iter().any(|l| {
        !is_machine(l)
            || match policy {
                Some(p) => p.is_auto_reviewer("github", l),
                None => l == GITHUB_AUTO_REVIEWER_CANDIDATE,
            }
    })
}

/// Approvals on `sha` to record in `Approved-by:` trailers: always all human
/// approvals, plus configured GitHub `auto_reviewer` approvals when
/// `include_auto` is true (i.e. `ci_gate::github::is_auto_review_eligible`
/// passed). Oldest first, as `(name, login, at)`.
#[must_use]
pub fn counted_approvals(
    reviews: &[Value],
    sha: &str,
    policy: &Policy,
    include_auto: bool,
) -> Vec<(String, String, String)> {
    approval_entries(reviews, sha, |l| {
        !is_machine(l) || (include_auto && policy.is_auto_reviewer("github", l))
    })
}

/// The Pull Request CI workflow's final job, which passes only when every
/// changed project's CI and the secret scan passed
/// (.github/workflows/pull-request-ci.yml). Without it, a commit whose only
/// check runs were some small workflow would look green.
pub const REQUIRED_CHECK: &str = "CI result";

/// Pages of 100 the gate reads of a pull request's changed files: all of
/// them, since GitHub lists at most 3,000. Three pages (300 files) held
/// #1881 (703 new files) with "more than 300 entries" on Dec 22, 2026, so
/// its approval never counted. The CI gate (`forge/ci/gate`) reads the same.
pub const FILE_PAGES: u32 = 30;

/// Every check's latest run on the head commit finished and passed (GitHub's
/// `commits/:sha/check-runs`), and GitHub Actions' `REQUIRED_CHECK` is one
/// of them. Earlier runs of the same check (for example a run cancelled by
/// `concurrency: cancel-in-progress`) are ignored when a newer run exists
/// ([`ci_gate::checks`]).
///
/// # Errors
///
/// Returns a wait reason when no checks have run, more than one page of
/// runs exists, `REQUIRED_CHECK` from GitHub Actions is missing, or any
/// check's latest run is still running or ended unsuccessfully.
pub fn checks_green(runs: &Value) -> Result<(), String> {
    checks_pass(runs, true)
}

/// [`checks_green`] for a change CI never runs for, because every file in
/// it is a document no code reads (`ci_gate::ci_paths`, forge decision
/// 0024): no check has to exist, but one that ran must still have finished
/// and passed. A `REQUIRED_CHECK` skipped while the change was a draft
/// doesn't count against it.
///
/// # Errors
///
/// Returns a wait reason as [`checks_green`] does, except for a missing or
/// skipped `REQUIRED_CHECK`.
pub fn checks_green_without_ci(runs: &Value) -> Result<(), String> {
    checks_pass(runs, false)
}

/// Whether `REQUIRED_CHECK` never ran on the commit: absent, or only
/// skipped. Only then is it worth reading whether the change gets CI.
#[must_use]
pub fn ci_never_ran(runs: &Value) -> bool {
    let list = runs
        .get("check_runs")
        .and_then(Value::as_array)
        .map_or(&[][..], Vec::as_slice);
    !latest_runs(list)
        .iter()
        .any(|r| s(r, "name") == Some(REQUIRED_CHECK) && s(r, "conclusion") != Some("skipped"))
}

fn checks_pass(runs: &Value, needs_ci: bool) -> Result<(), String> {
    let list = runs
        .get("check_runs")
        .and_then(Value::as_array)
        .map_or(&[][..], Vec::as_slice);
    let total = runs.get("total_count").and_then(Value::as_u64).unwrap_or(0);
    if list.is_empty() && needs_ci {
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
    if needs_ci && !required {
        return Err(format!("no {REQUIRED_CHECK} check from GitHub Actions yet"));
    }
    for r in latest {
        let name = s(r, "name").unwrap_or("a check");
        if s(r, "status") != Some("completed") {
            return Err(format!("{name} is still running"));
        }
        let is_required = needs_ci
            && name == REQUIRED_CHECK
            && r.get("app").and_then(|a| s(a, "slug")) == Some("github-actions");
        let passed = if is_required {
            s(r, "conclusion") == Some("success")
        } else {
            matches!(s(r, "conclusion"), Some("success" | "neutral" | "skipped"))
        };
        if !passed {
            return Err(format!(
                "{name} ended {}",
                s(r, "conclusion").unwrap_or("without a conclusion")
            ));
        }
    }
    Ok(())
}

/// Whether CI never runs for the pull request at `sha`: its whole list of
/// `files` is documents no code reads (`ci_gate::ci_paths`). `detail` must
/// be read after `files`: another head there means the files may be of
/// another commit, so the answer is no.
#[must_use]
pub fn gets_no_ci(detail: &Value, sha: &str, files: &[Value]) -> bool {
    let head = detail.pointer("/head/sha").and_then(Value::as_str);
    let Some(changed) = detail.get("changed_files").and_then(Value::as_u64) else {
        return false;
    };
    head == Some(sha)
        && ci_gate::github::paths(files, changed).is_ok_and(|p| ci_gate::ci_paths::no_ci(&p))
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

/// A pull request's source branch, from the pulls list, when it lives in
/// the same repository as its base: the gate can push to it then. Empty for
/// a fork (whose branch the gate can't write) or when GitHub didn't say.
#[must_use]
pub fn same_repo_branch(pull: &Value) -> String {
    let repo = |side: &str| {
        pull.pointer(&format!("/{side}/repo/full_name"))
            .and_then(Value::as_str)
    };
    match (
        repo("head"),
        repo("base"),
        pull.pointer("/head/ref").and_then(Value::as_str),
    ) {
        (Some(h), Some(b), Some(name)) if h == b && !name.is_empty() => name.to_string(),
        _ => String::new(),
    }
}

/// A merge request's source branch, from GitLab's MR detail, when it lives
/// in the same project as its target: the gate can push to it then. Empty
/// for a fork or when GitLab didn't say. GitLab's twin of
/// [`same_repo_branch`] (forge decision 0018).
#[must_use]
pub fn same_project_branch(mr: &Value) -> String {
    let id = |k: &str| mr.get(k).and_then(Value::as_u64);
    match (
        id("source_project_id"),
        id("target_project_id"),
        mr.get("source_branch").and_then(Value::as_str),
    ) {
        (Some(s), Some(t), Some(name)) if s == t && !name.is_empty() => name.to_string(),
        _ => String::new(),
    }
}

/// Whether a pull request (`GET pulls/{n}`) or a merge request (`GET
/// merge_requests/{iid}`) is already merged: the gate's landing push moved
/// its branch onto main, so the forge marked it so (`SHOW_MERGED`, forge
/// decision 0018), and it must not be closed on top of that.
#[must_use]
pub fn is_merged(pull: &Value) -> bool {
    pull.get("merged").and_then(Value::as_bool).unwrap_or(false)
        || pull.get("merged_at").is_some_and(|v| !v.is_null())
        || pull.get("state").and_then(Value::as_str) == Some("merged")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_branch_in_this_repository_can_be_moved() {
        let pull = |head: &str| {
            json!({
                "head": {"ref": "claude/x", "repo": {"full_name": head}},
                "base": {"ref": "main", "repo": {"full_name": "jimhillr/monorepo"}}
            })
        };
        assert_eq!(same_repo_branch(&pull("jimhillr/monorepo")), "claude/x");
        assert_eq!(same_repo_branch(&pull("someone/fork")), "");
        // A fork that was deleted has no head repo.
        let gone =
            json!({"head": {"ref": "x", "repo": null}, "base": {"repo": {"full_name": "a/b"}}});
        assert_eq!(same_repo_branch(&gone), "");
    }

    #[test]
    fn merged_is_read_from_either_field() {
        assert!(is_merged(&json!({"merged": true})));
        assert!(is_merged(&json!({"merged_at": "2026-12-05T08:00:00Z"})));
        assert!(!is_merged(&json!({"merged": false, "merged_at": null})));
        assert!(!is_merged(&json!({"message": "Not Found"})));
        // GitLab says it with the MR's state.
        assert!(is_merged(&json!({"state": "merged", "merged_at": null})));
        assert!(!is_merged(&json!({"state": "opened", "merged_at": null})));
    }

    #[test]
    fn only_an_mr_branch_in_this_project_can_be_moved() {
        let mr = |source: u64| json!({"source_project_id": source, "target_project_id": 7, "source_branch": "claude/x"});
        assert_eq!(same_project_branch(&mr(7)), "claude/x");
        assert_eq!(same_project_branch(&mr(9)), "", "a fork");
        assert_eq!(same_project_branch(&json!({"message": "Not Found"})), "");
    }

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
            review(
                "jimhillr-reviewer-app[bot]",
                "APPROVED",
                SHA,
                "2026-11-29T02:05:00Z",
                7,
            ),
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
    fn auto_reviewer_candidate_does_not_short_circuit_while_other_bots_do() {
        let policy = Policy::parse(include_str!("../../../standards/reviewers.toml"))
            .unwrap_or_else(|e| panic!("{e}"));
        let auto_only = [review(
            "jimhillr-reviewer-app[bot]",
            "APPROVED",
            SHA,
            "2026-12-03T05:00:00Z",
            1,
        )];
        assert!(human_approvals(&auto_only, SHA).is_empty());
        assert!(has_candidate_approval(&auto_only, SHA, None));
        assert!(has_candidate_approval(&auto_only, SHA, Some(&policy)));

        // Stale auto-reviewer approval on an older commit is ignored.
        let stale = [review(
            "jimhillr-reviewer-app[bot]",
            "APPROVED",
            "old",
            "2026-12-03T05:00:00Z",
            1,
        )];
        assert!(!has_candidate_approval(&stale, SHA, None));
        assert!(!has_candidate_approval(&stale, SHA, Some(&policy)));

        // Agent, gate, dependabot, and random bots still short-circuit.
        for bot in [
            "jimhillr-agt-app[bot]",
            "jimhillr-gate[bot]",
            "jimhillr-reviewer[bot]",
            "dependabot[bot]",
            "random-bot[bot]",
        ] {
            let r = [review(bot, "APPROVED", SHA, "2026-12-03T05:00:00Z", 1)];
            assert!(!has_candidate_approval(&r, SHA, None), "{bot}");
            assert!(!has_candidate_approval(&r, SHA, Some(&policy)), "{bot}");
        }

        // If main's policy removes [auto_reviewer], the post-policy check short-circuits.
        let mut no_auto = policy.clone();
        no_auto.auto_reviewer.clear();
        assert!(!has_candidate_approval(&auto_only, SHA, Some(&no_auto)));
    }

    #[test]
    fn counted_approvals_records_auto_reviewer_only_when_eligible_and_formats_trailer() {
        let policy = Policy::parse(include_str!("../../../standards/reviewers.toml"))
            .unwrap_or_else(|e| panic!("{e}"));
        let r = [
            review(
                "jimhillr-reviewer-app[bot]",
                "APPROVED",
                SHA,
                "2026-12-03T05:00:00Z",
                1,
            ),
            review(
                "jimhillr-agt-app[bot]",
                "APPROVED",
                SHA,
                "2026-12-03T05:01:00Z",
                2,
            ),
        ];
        // When ineligible, auto-reviewer is excluded.
        assert!(counted_approvals(&r, SHA, &policy, false).is_empty());

        // When eligible, jimhillr-reviewer-app[bot] is recorded (and agent bot is still excluded).
        let counted = counted_approvals(&r, SHA, &policy, true);
        assert_eq!(
            counted,
            vec![(
                "jimhillr-reviewer-app[bot]".to_string(),
                "jimhillr-reviewer-app[bot]".to_string(),
                "2026-12-03T05:00:00Z".to_string(),
            )]
        );

        // Verify landing_message writes Approved-by with jimhillr-reviewer-app[bot].
        let mut change = crate::coord::Change {
            head_sha: SHA.into(),
            ..crate::coord::Change::default()
        };
        change.seen.insert(
            "github".into(),
            crate::coord::Seen {
                forge: "github".into(),
                reference: "#42".into(),
                url: "https://github.com/jimhillr/monorepo/pull/42".into(),
                title: "cookbook: fix layout".into(),
                head_sha: SHA.into(),
                approvals: counted
                    .into_iter()
                    .map(|(name, login, at)| crate::coord::Approval {
                        forge: "github".into(),
                        login,
                        name,
                        at,
                    })
                    .collect(),
                checks_ok: true,
                verdict: Ok("#42 approved after its head commit: jimhillr-reviewer-app[bot] (auto-reviewer; change-reviewer for cookbook)".into()),
                ..crate::coord::Seen::default()
            },
        );
        let msg = crate::coord::landing_message(&change, "forge coordinator lease 1 on aaa");
        assert!(
            msg.contains(
                "Approved-by: jimhillr-reviewer-app[bot] <github:jimhillr-reviewer-app[bot]> at 2026-12-03T05:00:00Z"
            ),
            "{msg}"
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
        // A draft PR's skipped CI result must never pass the merge gate.
        assert!(
            checks_green(&page(vec![run(
                REQUIRED_CHECK,
                "completed",
                Some("skipped")
            )]))
            .is_err()
        );
        assert!(
            checks_green(&page(vec![run(
                REQUIRED_CHECK,
                "completed",
                Some("neutral")
            )]))
            .is_err()
        );
        assert!(checks_green(&json!({"total_count": 101, "check_runs": [ci()]})).is_err());
    }

    #[test]
    fn only_a_whole_list_of_documents_gets_no_ci() {
        let doc = json!({"filename": "forge/issues/a.md"});
        let code = json!({"filename": "forge/src/a.rs"});
        let moved = json!({"filename": "forge/docs/a.md", "previous_filename": "forge/src/a.rs"});
        let detail = |n: u64, head: &str| json!({"changed_files": n, "head": {"sha": head}});
        assert!(gets_no_ci(&detail(1, "h"), "h", std::slice::from_ref(&doc)));
        assert!(!gets_no_ci(
            &detail(1, "newer"),
            "h",
            std::slice::from_ref(&doc)
        ));
        assert!(!gets_no_ci(
            &detail(2, "h"),
            "h",
            std::slice::from_ref(&doc)
        ));
        assert!(!gets_no_ci(&detail(2, "h"), "h", &[doc, code]));
        assert!(!gets_no_ci(&detail(1, "h"), "h", &[moved]));
        assert!(!gets_no_ci(&detail(0, "h"), "h", &[]));
        assert!(!gets_no_ci(&json!({"head": {"sha": "h"}}), "h", &[]));
    }

    /// A change of documents only (`ci_gate::ci_paths`) has no CI to wait for.
    #[test]
    fn without_ci_only_checks_that_ran_count() {
        let done = |name: &str, c: &str| run_at(name, "completed", Some(c), "2026-12-30T10:00:00Z");
        let none = page(&[]);
        let skipped = page(&[done(REQUIRED_CHECK, "skipped"), done("ci", "skipped")]);
        for runs in [&none, &skipped] {
            assert!(ci_never_ran(runs));
            assert!(checks_green(runs).is_err());
            assert_eq!(checks_green_without_ci(runs), Ok(()));
        }
        let failed = page(&[done(REQUIRED_CHECK, "failure")]);
        assert!(!ci_never_ran(&failed));
        assert!(checks_green_without_ci(&failed).is_err());
        assert!(checks_green_without_ci(&page(&[done("Lint", "failure")])).is_err());
        let going = page(&[run_at("Lint", "in_progress", None, "2026-12-30T10:00:00Z")]);
        assert!(checks_green_without_ci(&going).is_err());
        assert!(!ci_never_ran(&page(&[run_at(
            REQUIRED_CHECK,
            "queued",
            None,
            ""
        )])));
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

    /// PR #1955's checks on Dec 23, 2026: opened and marked ready in one
    /// second, so two CI runs overlapped and one was cancelled before it
    /// read which projects to check. The other passed.
    fn overlapping_runs() -> Vec<Value> {
        let ended = |name: &str, conclusion: &str, started: &str, ended: &str| {
            let mut r = run_at(name, "completed", Some(conclusion), started);
            r["completed_at"] = json!(ended);
            r
        };
        let (cut, start, end) = (
            "2026-12-23T04:24:23Z",
            "2026-12-23T04:25:00Z",
            "2026-12-23T04:27:40Z",
        );
        vec![
            ended("ci / plan", "cancelled", cut, cut),
            ended("ci / ci (${{ matrix.project }})", "cancelled", cut, cut),
            ended(REQUIRED_CHECK, "failure", cut, "2026-12-23T04:24:30Z"),
            ended("ci / plan", "success", "2026-12-23T04:24:20Z", start),
            ended("ci / ci (forge)", "success", start, end),
            ended(REQUIRED_CHECK, "success", end, "2026-12-23T04:27:49Z"),
        ]
    }

    #[test]
    fn a_run_cancelled_by_its_overlapping_twin_does_not_block() {
        assert_eq!(checks_green(&page(&overlapping_runs())), Ok(()));
    }

    #[test]
    fn an_overlapping_run_that_did_not_pass_still_blocks() {
        // The surviving run's project failed.
        let mut failed = overlapping_runs();
        failed[4]["conclusion"] = json!("failure");
        assert!(checks_green(&page(&failed)).is_err());
        // It hasn't finished.
        let mut running = overlapping_runs();
        running[4] = run_at(
            "ci / ci (forge)",
            "in_progress",
            None,
            "2026-12-23T04:25:00Z",
        );
        assert!(checks_green(&page(&running)).is_err());
        // Only the cancelled run exists: CI never ran on this head.
        assert!(checks_green(&page(&overlapping_runs()[..3])).is_err());
        // Its projects passed but its CI result never came.
        assert!(checks_green(&page(&overlapping_runs()[..5])).is_err());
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
