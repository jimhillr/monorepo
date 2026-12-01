//! GitLab merge requests: approvals are the system notes GitLab writes, and
//! a rebase that keeps the change's patch id keeps them.

use std::collections::BTreeSet;

use serde_json::Value;

use crate::policy::{Policy, parse_time};
use crate::{Result, no};

const APPROVED: &str = "approved this merge request";
const UNAPPROVED: &str = "unapproved this merge request";

fn s<'a>(v: &'a Value, k: &str) -> Option<&'a str> {
    v.get(k).and_then(Value::as_str)
}

fn time(v: &Value, k: &str) -> Option<i64> {
    s(v, k).and_then(parse_time)
}

/// The open MR into main whose head is `sha`.
pub fn mr_for_head<'a>(mrs: &'a [Value], sha: &str) -> Result<&'a Value> {
    mrs.iter()
        .find(|m| {
            s(m, "state") == Some("opened")
                && s(m, "target_branch") == Some("main")
                && s(m, "sha") == Some(sha)
        })
        .map_or_else(
            || {
                no(format!(
                    "no open merge request into main has {sha} as its head"
                ))
            },
            Ok,
        )
}

/// The id of the newest MR version whose head is `sha`: the one whose
/// diff the gate checks.
pub fn newest_version(versions: &[Value], sha: &str) -> Option<u64> {
    versions
        .iter()
        .filter(|v| s(v, "head_commit_sha") == Some(sha))
        .max_by_key(|v| time(v, "created_at"))
        .and_then(|v| v.get("id").and_then(Value::as_u64))
}

/// Active members with at least the Developer role (`members/all`): the
/// `collaborators` of reviewers.toml.
pub fn collaborators(members: &[Value]) -> Vec<String> {
    members
        .iter()
        .filter(|m| m.get("access_level").and_then(Value::as_u64).unwrap_or(0) >= 30)
        .filter(|m| s(m, "state") == Some("active"))
        .filter_map(|m| s(m, "username").map(str::to_string))
        .collect()
}

/// Every path the head version touches, old and new names both. Fails
/// closed on a diff too big to list.
pub fn touched_paths(version: &Value) -> Result<Vec<String>> {
    let diffs = version
        .get("diffs")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let size = match version.get("real_size") {
        Some(Value::String(x)) => x.clone(),
        Some(Value::Number(n)) => n.to_string(),
        _ => diffs.len().to_string(),
    };
    if size.ends_with('+') || size.parse::<usize>().ok() != Some(diffs.len()) {
        return no(format!(
            "the diff lists {} of {size} files, so its paths can't all be checked",
            diffs.len()
        ));
    }
    let mut out = BTreeSet::new();
    for d in &diffs {
        for k in ["old_path", "new_path"] {
            if let Some(p) = s(d, k) {
                out.insert(p.to_string());
            }
        }
    }
    Ok(out.into_iter().collect())
}

/// When `login` last approved, or `None` if an unapprove came after.
pub fn last_approval(notes: &[Value], login: &str) -> Option<i64> {
    notes
        .iter()
        .filter(|n| n.get("system").and_then(Value::as_bool) == Some(true))
        .filter(|n| n.get("author").and_then(|a| s(a, "username")) == Some(login))
        .filter_map(|n| {
            let body = s(n, "body")?;
            (body == APPROVED || body == UNAPPROVED).then(|| (time(n, "created_at"), body))
        })
        .filter_map(|(t, b)| Some((t?, b)))
        .max_by_key(|(t, _)| *t)
        .and_then(|(t, b)| (b == APPROVED).then_some(t))
}

/// When the MR first showed the head's exact change: walk back from the
/// newest version showing `sha` while the patch id stays the same.
pub fn content_since(versions: &[Value], sha: &str) -> Option<i64> {
    let mut vs: Vec<&Value> = versions.iter().collect();
    vs.sort_by_key(|v| std::cmp::Reverse(time(v, "created_at").unwrap_or(i64::MIN)));
    let idx = vs
        .iter()
        .position(|v| s(v, "head_commit_sha") == Some(sha))?;
    let pid = s(vs[idx], "patch_id_sha");
    let mut since = time(vs[idx], "created_at")?;
    for v in &vs[idx + 1..] {
        if pid.is_none() || s(v, "patch_id_sha") != pid {
            break;
        }
        since = time(v, "created_at").unwrap_or(since);
    }
    Some(since)
}

/// The pass message, or why not. Pure, for the tests.
#[allow(clippy::too_many_arguments)]
pub fn decide(
    policy: &Policy,
    sha: &str,
    mrs: &[Value],
    versions: &[Value],
    version: &Value,
    notes: &[Value],
    owner: Option<&str>,
    collaborators: &[String],
) -> Result<String> {
    let mr = mr_for_head(mrs, sha)?;
    let iid = mr.get("iid").and_then(Value::as_u64).unwrap_or(0);
    let Some(head_at) = content_since(versions, sha) else {
        return no(format!("!{iid} never showed {sha} as its head"));
    };
    let mut approved: BTreeSet<String> = notes
        .iter()
        .filter(|n| n.get("system").and_then(Value::as_bool) == Some(true))
        .filter_map(|n| n.get("author").and_then(|a| s(a, "username")))
        .filter(|who| last_approval(notes, who).is_some_and(|at| at > head_at))
        .map(str::to_string)
        .collect();
    if let Some(author) = mr.get("author").and_then(|a| s(a, "username")) {
        approved.insert(author.to_string()); // a human author counts; holders() drops machines
    }
    let touched = policy.cells(&touched_paths(version)?)?;
    policy.judge(
        &touched,
        &approved,
        owner,
        collaborators,
        "gitlab",
        &format!("!{iid}"),
        sha,
        "Tap Approve, then Run or Retry this job",
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::policy::tests::real;
    use serde_json::json;

    const SHA: &str = "abc123";
    const AT: &str = "2026-11-28T11:00:00Z";

    fn mr(author: &str) -> Vec<Value> {
        vec![
            json!({"iid": 7, "state": "opened", "target_branch": "main", "sha": SHA, "author": {"username": author}}),
        ]
    }

    fn versions() -> Vec<Value> {
        vec![json!({"id": 1, "head_commit_sha": SHA, "created_at": "2026-11-28T10:00:00.000Z"})]
    }

    fn version(paths: &[&str]) -> Value {
        let d: Vec<Value> = paths
            .iter()
            .map(|p| json!({"old_path": p, "new_path": p}))
            .collect();
        json!({"real_size": paths.len().to_string(), "diffs": d})
    }

    fn note(who: &str, body: &str, at: &str) -> Value {
        json!({"system": true, "author": {"username": who}, "body": format!("{body} this merge request"), "created_at": at})
    }

    fn ok(who: &str) -> Value {
        note(who, "approved", AT)
    }

    fn run_with(
        policy: &Policy,
        paths: &[&str],
        notes: &[Value],
        author: &str,
        owner: Option<&str>,
    ) -> Result<String> {
        decide(
            policy,
            SHA,
            &mr(author),
            &versions(),
            &version(paths),
            notes,
            owner,
            &["pat".to_string()],
        )
    }

    fn run(paths: &[&str], notes: &[Value]) -> Result<String> {
        run_with(&real(), paths, notes, "project_1_bot_x", None)
    }

    #[test]
    fn jim_approval_covers_every_cell() {
        let m = run(
            &[
                "forge/ci/gate.py",
                "cookbook/docs/cost.toml",
                "standards/reviewers.toml",
            ],
            &[ok("jim.hill.r")],
        );
        assert!(m.expect("passes").contains("jim.hill.r"));
    }

    #[test]
    fn approval_before_head_or_unapproved_fails() {
        assert!(
            run(
                &["cookbook/a.rs"],
                &[note("jim.hill.r", "approved", "2026-11-28T09:00:00Z")]
            )
            .is_err()
        );
        assert!(
            run(
                &["cookbook/a.rs"],
                &[
                    ok("jim.hill.r"),
                    note("jim.hill.r", "unapproved", "2026-11-28T12:00:00Z")
                ]
            )
            .is_err()
        );
    }

    #[test]
    fn collaborators_approve_product_code_only() {
        assert!(
            run(&["cookbook/a.rs"], &[ok("pat")])
                .expect("passes")
                .contains("pat")
        );
        let e = run(
            &["cookbook/a.rs", "forge/ci/gitlab/checks.yml"],
            &[ok("pat")],
        )
        .expect_err("needs Jim");
        assert!(e.0.contains("change-reviewer for forge"), "{e}");
        assert!(!e.0.contains("for cookbook"), "{e}");
        let e = run(&["cookbook/docs/cost.toml"], &[ok("pat")]).expect_err("needs Jim");
        assert!(e.0.contains("cost-reviewer for cookbook"), "{e}");
    }

    #[test]
    fn project_scoped_grant() {
        let mut p = real();
        p.people.insert(
            "sam".into(),
            [("gitlab".to_string(), "sam".to_string())].into(),
        );
        p.grants.push(crate::policy::Grant {
            role: "change-reviewer".into(),
            members: vec!["sam".into()],
            scope: "project:forge".into(),
        });
        assert!(
            run_with(
                &p,
                &["forge/ci/gate.py"],
                &[ok("sam")],
                "project_1_bot_x",
                None
            )
            .is_ok()
        );
        assert!(run_with(&p, &["deploy/a.rs"], &[ok("sam")], "project_1_bot_x", None).is_err());
    }

    #[test]
    fn owner_and_human_author_count_machines_never() {
        let mut p = real();
        p.grants.clear();
        assert!(
            run_with(
                &p,
                &["infra/a.tf"],
                &[ok("jim.hill.r")],
                "project_1_bot_x",
                Some("jim.hill.r")
            )
            .is_ok()
        );
        assert!(run_with(&real(), &["forge/ci/gate.py"], &[], "jim.hill.r", None).is_ok());
        let notes = [ok("project_1_bot_x"), ok("jimhillr-agt")];
        let r = decide(
            &real(),
            SHA,
            &mr("project_1_bot_x"),
            &versions(),
            &version(&["cookbook/a.rs"]),
            &notes,
            None,
            &["project_1_bot_x".to_string(), "jimhillr-agt".to_string()],
        );
        assert!(r.is_err());
    }

    #[test]
    fn renames_and_truncated_diffs_fail_closed() {
        let v = json!({"real_size": "1", "diffs": [{"old_path": "forge/ci/gate.py", "new_path": "cookbook/gate.py"}]});
        assert!(
            decide(
                &real(),
                SHA,
                &mr("x"),
                &versions(),
                &v,
                &[ok("pat")],
                None,
                &["pat".to_string()]
            )
            .is_err()
        );
        let v = json!({"real_size": "1000+", "diffs": [{"old_path": "a", "new_path": "a"}]});
        assert!(
            decide(
                &real(),
                SHA,
                &mr("x"),
                &versions(),
                &v,
                &[ok("jim.hill.r")],
                None,
                &[]
            )
            .is_err()
        );
    }

    #[test]
    fn patch_id_carries_approvals_across_rebases_only() {
        let vs = |p2: &str| {
            vec![
                json!({"id": 1, "head_commit_sha": "old", "patch_id_sha": "p1", "created_at": "2026-11-28T10:00:00Z"}),
                json!({"id": 2, "head_commit_sha": SHA, "patch_id_sha": p2, "created_at": "2026-11-28T12:00:00Z"}),
            ]
        };
        let d = |v: &[Value]| {
            decide(
                &real(),
                SHA,
                &mr("x"),
                v,
                &version(&["cookbook/a.rs"]),
                &[ok("jim.hill.r")],
                None,
                &[],
            )
        };
        assert!(d(&vs("p1")).is_ok());
        assert!(d(&vs("p2")).is_err());
        let undone = vec![
            json!({"id": 1, "head_commit_sha": "a", "patch_id_sha": "p1", "created_at": "2026-11-28T10:00:00Z"}),
            json!({"id": 2, "head_commit_sha": "b", "patch_id_sha": "p2", "created_at": "2026-11-28T10:30:00Z"}),
            json!({"id": 3, "head_commit_sha": SHA, "patch_id_sha": "p1", "created_at": "2026-11-28T12:00:00Z"}),
        ];
        assert!(d(&undone).is_err());
    }

    #[test]
    fn picks_the_newest_head_version_and_active_developers() {
        let vs = vec![
            json!({"id": 1, "head_commit_sha": SHA, "created_at": "2026-11-28T10:00:00Z"}),
            json!({"id": 3, "head_commit_sha": "x", "created_at": "2026-11-28T13:00:00Z"}),
            json!({"id": 2, "head_commit_sha": SHA, "created_at": "2026-11-28T12:00:00Z"}),
        ];
        assert_eq!(newest_version(&vs, SHA), Some(2));
        assert_eq!(newest_version(&vs, "nope"), None);
        let m = vec![
            json!({"username": "pat", "access_level": 30, "state": "active"}),
            json!({"username": "rep", "access_level": 20, "state": "active"}),
            json!({"username": "gone", "access_level": 40, "state": "blocked"}),
        ];
        assert_eq!(collaborators(&m), vec!["pat".to_string()]);
    }

    #[test]
    fn no_open_mr_fails() {
        assert!(
            decide(
                &real(),
                SHA,
                &[],
                &versions(),
                &version(&["a"]),
                &[],
                None,
                &[]
            )
            .is_err()
        );
    }
}
