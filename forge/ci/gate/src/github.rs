//! GitHub pull requests: each reviewer's latest decision (Approve, Request
//! changes or a dismissal; comments and pending reviews don't count) counts
//! only when it approves exactly the head commit. GitHub has no patch id,
//! so an earlier approval never carries over; the gate rebases at merge
//! time itself, so the head moves only when someone pushes a change.
//!
//! This mode only reads. On GitHub the required `jimhillr/gate` status is
//! posted by the gate Worker (`forge/gate`) as the `jimhillr-gate` App,
//! which alone holds the App's key.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;

use crate::policy::{Policy, parse_time};
use crate::{Result, no};

const DECISIONS: [&str; 3] = ["APPROVED", "CHANGES_REQUESTED", "DISMISSED"];

fn s<'a>(v: &'a Value, k: &str) -> Option<&'a str> {
    v.get(k).and_then(Value::as_str)
}

fn at<'a>(v: &'a Value, path: &[&str]) -> Option<&'a Value> {
    path.iter().try_fold(v, |v, k| v.get(*k))
}

/// The open pull request into main whose head is `sha`.
pub fn pr_for_head<'a>(pulls: &'a [Value], sha: &str) -> Result<&'a Value> {
    pulls
        .iter()
        .find(|p| {
            s(p, "state") == Some("open")
                && at(p, &["base", "ref"]).and_then(Value::as_str) == Some("main")
                && at(p, &["head", "sha"]).and_then(Value::as_str) == Some(sha)
        })
        .map_or_else(
            || {
                no(format!(
                    "no open pull request into main has {sha} as its head"
                ))
            },
            Ok,
        )
}

/// Logins whose latest review decision approves exactly `sha`.
pub fn approvals(reviews: &[Value], sha: &str) -> BTreeSet<String> {
    let mut decided: Vec<(i64, u64, &Value)> = reviews
        .iter()
        .filter(|r| s(r, "state").is_some_and(|x| DECISIONS.contains(&x)))
        .filter_map(|r| {
            let t = parse_time(s(r, "submitted_at")?)?;
            Some((t, r.get("id").and_then(Value::as_u64).unwrap_or(0), r))
        })
        .collect();
    decided.sort_by_key(|(t, id, _)| (*t, *id));
    let mut latest: BTreeMap<&str, &Value> = BTreeMap::new();
    for (_, _, r) in decided {
        if let Some(login) = at(r, &["user", "login"]).and_then(Value::as_str) {
            latest.insert(login, r);
        }
    }
    latest
        .into_iter()
        .filter(|(_, r)| s(r, "state") == Some("APPROVED") && s(r, "commit_id") == Some(sha))
        .map(|(who, _)| who.to_string())
        .collect()
}

/// Every path the pull request touches, renames' old names included.
pub fn paths(files: &[Value], changed_files: u64) -> Result<Vec<String>> {
    if files.len() as u64 != changed_files {
        return no(format!(
            "the pull request lists {} of {changed_files} files, so its paths can't all be checked",
            files.len()
        ));
    }
    let mut out = BTreeSet::new();
    for f in files {
        for k in ["filename", "previous_filename"] {
            if let Some(p) = s(f, k) {
                out.insert(p.to_string());
            }
        }
    }
    Ok(out.into_iter().collect())
}

/// The repo's owner when it is a person: a user namespace's owner holds
/// every role.
pub fn owner(pr: &Value) -> Option<&str> {
    let o = at(pr, &["base", "repo", "owner"])?;
    (s(o, "type") == Some("User"))
        .then(|| s(o, "login"))
        .flatten()
}

/// The pass message for a pull request, or why not. Pure, for the tests.
pub fn decide(
    policy: &Policy,
    sha: &str,
    pulls: &[Value],
    reviews: &[Value],
    files: &[Value],
    collaborators: &[String],
) -> Result<String> {
    let pr = pr_for_head(pulls, sha)?;
    let mut approved = approvals(reviews, sha);
    if let Some(author) = at(pr, &["user", "login"]).and_then(Value::as_str) {
        approved.insert(author.to_string()); // a human author counts; holders() drops machines
    }
    let changed = pr
        .get("changed_files")
        .and_then(Value::as_u64)
        .unwrap_or(u64::MAX);
    let touched = policy.cells(&paths(files, changed)?)?;
    let number = pr.get("number").and_then(Value::as_u64).unwrap_or(0);
    policy.judge(
        &touched,
        &approved,
        owner(pr),
        collaborators,
        "github",
        &format!("#{number}"),
        sha,
        "Approve the pull request on that commit; the gate Worker rechecks on each review",
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::policy::tests::real;
    use serde_json::json;

    const SHA: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    const AT: &str = "2026-11-28T11:00:00Z";

    fn pr(author: &str, changed: usize, owner_type: &str) -> Vec<Value> {
        vec![
            json!({"number": 9, "state": "closed", "base": {"ref": "main"}, "head": {"sha": SHA}}),
            json!({"number": 12, "state": "open",
                   "base": {"ref": "main", "repo": {"owner": {"login": "jimhillr", "type": owner_type}}},
                   "head": {"sha": SHA}, "user": {"login": author}, "changed_files": changed}),
        ]
    }

    fn review(who: &str, state: &str, sha: &str, at: &str, id: u64) -> Value {
        json!({"id": id, "user": {"login": who}, "state": state, "commit_id": sha, "submitted_at": at})
    }

    fn ok(who: &str) -> Value {
        review(who, "APPROVED", SHA, AT, 1)
    }

    fn files(paths: &[&str]) -> Vec<Value> {
        paths.iter().map(|p| json!({"filename": p})).collect()
    }

    fn gh(paths: &[&str], reviews: &[Value], author: &str, owner_type: &str) -> Result<String> {
        decide(
            &real(),
            SHA,
            &pr(author, paths.len(), owner_type),
            reviews,
            &files(paths),
            &["pat".to_string()],
        )
    }

    const BOT: &str = "jimhillr-agt[bot]";

    #[test]
    fn jim_approving_the_head_covers_every_cell() {
        let m = gh(
            &[
                "forge/ci/gate.py",
                "infra/src/stacks/github.rs",
                "standards/reviewers.toml",
            ],
            &[ok("jimhillr")],
            BOT,
            "User",
        );
        let m = m.expect("passes");
        assert!(m.contains("#12 approved") && m.contains("jimhillr"), "{m}");
    }

    #[test]
    fn an_approval_of_an_earlier_commit_never_counts() {
        let e = gh(
            &["cookbook/a.rs"],
            &[review("jimhillr", "APPROVED", "old", AT, 1)],
            BOT,
            "Organization",
        );
        assert!(
            e.expect_err("stale")
                .0
                .contains("change-reviewer for cookbook")
        );
    }

    #[test]
    fn the_owner_holds_every_role_only_as_a_person() {
        let mut p = real();
        p.grants.clear();
        let run = |t: &str| {
            decide(
                &p,
                SHA,
                &pr(BOT, 1, t),
                &[ok("jimhillr")],
                &files(&["infra/a.tf"]),
                &[],
            )
        };
        assert!(run("User").is_ok());
        assert!(run("Organization").is_err());
    }

    #[test]
    fn the_latest_decision_wins_and_comments_do_not_cancel() {
        let later = "2026-11-28T12:00:00Z";
        assert!(
            gh(
                &["cookbook/a.rs"],
                &[
                    ok("jimhillr"),
                    review("jimhillr", "COMMENTED", SHA, later, 2)
                ],
                BOT,
                "User"
            )
            .is_ok()
        );
        for state in ["CHANGES_REQUESTED", "DISMISSED"] {
            let r = gh(
                &["cookbook/a.rs"],
                &[ok("jimhillr"), review("jimhillr", state, SHA, later, 2)],
                BOT,
                "Organization",
            );
            assert!(r.is_err(), "{state}");
        }
        let pending = json!({"id": 3, "user": {"login": "pat"}, "state": "APPROVED", "commit_id": SHA, "submitted_at": null});
        assert!(gh(&["cookbook/a.rs"], &[pending], BOT, "Organization").is_err());
    }

    #[test]
    fn collaborators_approve_product_code_only() {
        assert!(gh(&["cookbook/a.rs"], &[ok("pat")], BOT, "Organization").is_ok());
        let e = gh(
            &["cookbook/a.rs", "forge/ci/gate.py"],
            &[ok("pat")],
            BOT,
            "Organization",
        );
        assert!(
            e.expect_err("needs Jim")
                .0
                .contains("change-reviewer for forge")
        );
    }

    #[test]
    fn apps_never_count_but_a_human_author_does() {
        let bots = [
            "jimhillr-agt[bot]",
            "jimhillr-reviewer[bot]",
            "jimhillr-gate[bot]",
            "dependabot[bot]",
        ];
        let reviews: Vec<Value> = bots
            .iter()
            .enumerate()
            .map(|(i, b)| review(b, "APPROVED", SHA, AT, i as u64))
            .collect();
        let collab: Vec<String> = bots.iter().map(|b| (*b).to_string()).collect();
        let r = decide(
            &real(),
            SHA,
            &pr("dependabot[bot]", 1, "Organization"),
            &reviews,
            &files(&["cookbook/a.rs"]),
            &collab,
        );
        assert!(r.is_err());
        assert!(gh(&["cookbook/a.rs"], &[], "pat", "Organization").is_ok());
    }

    #[test]
    fn renames_short_lists_and_unknown_heads_fail_closed() {
        let f =
            vec![json!({"filename": "cookbook/gate.py", "previous_filename": "forge/ci/gate.py"})];
        assert!(
            decide(
                &real(),
                SHA,
                &pr(BOT, 1, "Organization"),
                &[ok("pat")],
                &f,
                &["pat".to_string()]
            )
            .is_err()
        );
        assert!(
            decide(
                &real(),
                SHA,
                &pr(BOT, 3001, "User"),
                &[ok("jimhillr")],
                &files(&["cookbook/a.rs"]),
                &[]
            )
            .is_err()
        );
        assert!(
            decide(
                &real(),
                "b",
                &pr(BOT, 1, "User"),
                &[ok("jimhillr")],
                &files(&["a"]),
                &[]
            )
            .is_err()
        );
    }
}
