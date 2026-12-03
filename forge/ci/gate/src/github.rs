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

use crate::policy::{Cell, Policy, describe, parse_time};
use crate::{Result, no};

const DECISIONS: [&str; 3] = ["APPROVED", "CHANGES_REQUESTED", "DISMISSED"];

/// Authors eligible for Case 1 auto-review (product-plane agent PRs).
const AGENT_AUTHORS: [&str; 2] = ["jimhillr-agt-app[bot]", "jimhillr-agt"];
/// Author eligible for Case 2 auto-review (Dependabot patch/minor bumps).
const DEPENDABOT_AUTHOR: &str = "dependabot[bot]";

/// Labels that always require a human reviewer (never auto-reviewable).
const BLOCKING_LABELS: [&str; 5] = [
    "needs-human",
    "human-review",
    "cost",
    "credential-change",
    "security",
];

/// Red/orange attention tags in `## Attention` that always require a human.
const BLOCKING_ATTENTION_TAGS: [&str; 3] = [
    "must-requirement-changed",
    "cost-changed",
    "threat-risk-changed",
];

/// Pinned dependencies (AGENTS.md + forge decision 0008): `(dep, path_prefix)`.
/// A Dependabot bump matching `dep` (exact, `<dep>-*`, or `<dep>_*`) touching
/// any file under `path_prefix` is never auto-reviewable.
const PINNED_DEPS: [(&str, &str); 4] = [
    ("dioxus", "cahokia/"),
    ("sycamore", "sparkhill/website/"),
    ("sycamore", "profiles/jimhillr/"),
    ("terrars", "infra/"),
];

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

/// Each reviewer's latest decision (`APPROVED`, `CHANGES_REQUESTED`, or
/// `DISMISSED`), ordered by `(submitted_at, id)`.
fn latest_reviews(reviews: &[Value]) -> BTreeMap<&str, &Value> {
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
}

/// Logins whose latest review decision approves exactly `sha`.
pub fn approvals(reviews: &[Value], sha: &str) -> BTreeSet<String> {
    latest_reviews(reviews)
        .into_iter()
        .filter(|(_, r)| s(r, "state") == Some("APPROVED") && s(r, "commit_id") == Some(sha))
        .map(|(who, _)| who.to_string())
        .collect()
}

/// Whether any reviewer's latest decision is `CHANGES_REQUESTED`.
fn has_changes_requested(reviews: &[Value]) -> bool {
    latest_reviews(reviews)
        .values()
        .any(|r| s(r, "state") == Some("CHANGES_REQUESTED"))
}

fn has_blocking_label(pr: &Value) -> bool {
    match pr.get("labels") {
        None | Some(Value::Null) => false,
        Some(Value::Array(labels)) => labels.iter().any(|l| {
            s(l, "name").is_some_and(|name| {
                BLOCKING_LABELS
                    .iter()
                    .any(|blocked| name.eq_ignore_ascii_case(blocked))
            })
        }),
        Some(_) => true,
    }
}

fn has_blocking_attention_tag(pr: &Value) -> bool {
    let Some(body) = s(pr, "body") else {
        return false;
    };
    let mut in_attention = false;
    for raw_line in body.lines() {
        let line = raw_line.trim();
        if let Some(rest) = line.strip_prefix('#') {
            let heading = rest.trim_start_matches('#').trim();
            in_attention = heading.eq_ignore_ascii_case("attention");
            continue;
        }
        if in_attention && let Some(bullet) = line.strip_prefix("- ") {
            let tag = bullet
                .split_whitespace()
                .find(|tok| tok.chars().any(|c| c.is_ascii_alphanumeric()))
                .map(|tok| tok.trim_matches('`').trim_end_matches(':'));
            if tag.is_some_and(|t| {
                BLOCKING_ATTENTION_TAGS
                    .iter()
                    .any(|b| t.eq_ignore_ascii_case(b))
            }) {
                return true;
            }
        }
    }
    false
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct SemVer {
    major: u64,
    minor: u64,
    patch: u64,
}

/// Parses `v?MAJOR(.MINOR(.PATCH)?)?(+build)?`. Rejects pre-releases (`-`)
/// and non-numeric segments so ambiguous versions fail closed.
fn parse_semver(raw: &str) -> Option<SemVer> {
    let no_v = raw.strip_prefix('v').unwrap_or(raw);
    let core = no_v.split('+').next()?;
    if core.is_empty() || core.contains('-') {
        return None;
    }
    let mut parts = core.split('.');
    let major = parts.next()?.parse::<u64>().ok()?;
    let minor = match parts.next() {
        Some(m) => m.parse::<u64>().ok()?,
        None => 0,
    };
    let patch = match parts.next() {
        Some(p) => p.parse::<u64>().ok()?,
        None => 0,
    };
    if parts.next().is_some() {
        return None;
    }
    Some(SemVer {
        major,
        minor,
        patch,
    })
}

/// True only for a strictly forward patch or minor bump (`0.x` minor and
/// `0.0.x` patch bumps count as major/breaking and return `false`).
fn is_safe_bump(old: SemVer, new: SemVer) -> bool {
    if new <= old || old.major != new.major {
        return false;
    }
    if old.major == 0 {
        old.minor > 0 && old.minor == new.minor
    } else {
        true
    }
}

/// Parses a single-dependency Dependabot PR title (`Bump <dep> from <old> to
/// <new>` with optional conventional-commit prefix and `in <dir>` suffix).
/// Fails closed (`None`) on group PRs with multiple updates or unknown shapes.
fn parse_dependabot_bump(title: &str) -> Option<(&str, SemVer, SemVer)> {
    let trimmed = title.trim();
    let body = match trimmed.find(": ") {
        Some(idx) if !trimmed[..idx].contains(' ') => trimmed[idx + 2..].trim(),
        _ => trimmed,
    };
    let tokens: Vec<&str> = body.split_whitespace().collect();
    if tokens.len() < 6 {
        return None;
    }
    if !tokens[0].eq_ignore_ascii_case("bump")
        || !tokens[2].eq_ignore_ascii_case("from")
        || !tokens[4].eq_ignore_ascii_case("to")
    {
        return None;
    }
    let rest = &tokens[6..];
    if !rest.is_empty()
        && (!rest[0].eq_ignore_ascii_case("in")
            || rest
                .iter()
                .any(|t| t.eq_ignore_ascii_case("from") || t.eq_ignore_ascii_case("with")))
    {
        return None;
    }
    Some((
        tokens[1],
        parse_semver(tokens[3])?,
        parse_semver(tokens[5])?,
    ))
}

fn matches_dep(dep: &str, pin: &str) -> bool {
    let dep = dep.to_ascii_lowercase();
    let pin = pin.to_ascii_lowercase();
    dep == pin || dep.starts_with(&format!("{pin}-")) || dep.starts_with(&format!("{pin}_"))
}

fn touches_pinned_dep(dep: &str, file_paths: &[String]) -> bool {
    PINNED_DEPS.iter().any(|(pin, dir_prefix)| {
        matches_dep(dep, pin) && file_paths.iter().any(|p| p.starts_with(dir_prefix))
    })
}

/// Whether `pr` satisfies the narrow auto-reviewer scope (forge decision 0008):
/// - not a draft, no blocking label or red/orange attention tag, no outstanding
///   `CHANGES_REQUESTED`,
/// - zero protected-domain cells and not `docs`-only (only plain `change`),
/// - author is not an auto-reviewer itself (no self-approval), and
/// - Case 1: agent PR (`jimhillr-agt-app[bot]` or `jimhillr-agt`) touching
///   only `planes.product`, OR
/// - Case 2: Dependabot PR (`dependabot[bot]`) across `product`/`shared`/`dev`
///   whose title is a single safe patch/minor bump touching no pinned dep.
#[must_use]
pub fn auto_review_eligible(
    policy: &Policy,
    pr: &Value,
    reviews: &[Value],
    file_paths: &[String],
    touched: &BTreeSet<Cell>,
) -> bool {
    if pr.get("draft").and_then(Value::as_bool) == Some(true) {
        return false;
    }
    if touched.is_empty() || !touched.iter().all(|(domain, _)| domain == "change") {
        return false;
    }
    if has_blocking_label(pr) || has_blocking_attention_tag(pr) || has_changes_requested(reviews) {
        return false;
    }
    let Some(author) = at(pr, &["user", "login"]).and_then(Value::as_str) else {
        return false;
    };
    if policy.is_auto_reviewer("github", author) {
        return false;
    }
    if AGENT_AUTHORS.contains(&author) {
        return touched
            .iter()
            .all(|(_, proj)| policy.plane_of(proj.as_deref()).ok() == Some("product"));
    }
    if author == DEPENDABOT_AUTHOR {
        let planes_ok = touched.iter().all(|(_, proj)| {
            matches!(
                policy.plane_of(proj.as_deref()).ok(),
                Some("product" | "shared" | "dev")
            )
        });
        if !planes_ok {
            return false;
        }
        let Some(title) = s(pr, "title") else {
            return false;
        };
        let Some((dep, old, new)) = parse_dependabot_bump(title) else {
            return false;
        };
        return is_safe_bump(old, new) && !touches_pinned_dep(dep, file_paths);
    }
    false
}

/// Convenience wrapper for callers (such as `forge/merger`) that have raw PR
/// and file JSON values. Fails closed (`false`) if file paths cannot be checked.
#[must_use]
pub fn is_auto_review_eligible(
    policy: &Policy,
    pr: &Value,
    reviews: &[Value],
    files: &[Value],
) -> bool {
    let changed = pr
        .get("changed_files")
        .and_then(Value::as_u64)
        .unwrap_or(u64::MAX);
    let Ok(file_paths) = paths(files, changed) else {
        return false;
    };
    let Ok(touched) = policy.cells(&file_paths) else {
        return false;
    };
    auto_review_eligible(policy, pr, reviews, &file_paths, &touched)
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
    let review_approvals = approvals(reviews, sha);
    let mut approved = review_approvals.clone();
    if let Some(author) = at(pr, &["user", "login"]).and_then(Value::as_str) {
        approved.insert(author.to_string()); // a human author counts; holders() drops machines
    }
    let changed = pr
        .get("changed_files")
        .and_then(Value::as_u64)
        .unwrap_or(u64::MAX);
    let file_paths = paths(files, changed)?;
    let touched = policy.cells(&file_paths)?;
    let number = pr.get("number").and_then(Value::as_u64).unwrap_or(0);
    let reference = format!("#{number}");
    match policy.judge(
        &touched,
        &approved,
        owner(pr),
        collaborators,
        "github",
        &reference,
        sha,
        "Approve the pull request on that commit; the gate Worker rechecks on each review",
    ) {
        Ok(msg) => Ok(msg),
        Err(err) => {
            let auto_approvers: Vec<&str> = review_approvals
                .iter()
                .filter(|login| policy.is_auto_reviewer("github", login))
                .map(String::as_str)
                .collect();
            if !auto_approvers.is_empty()
                && auto_review_eligible(policy, pr, reviews, &file_paths, &touched)
            {
                let mut cells: Vec<&Cell> = touched.iter().collect();
                cells.sort_by(|a, b| {
                    (&a.0, a.1.as_deref().unwrap_or("")).cmp(&(&b.0, b.1.as_deref().unwrap_or("")))
                });
                let desc: Vec<String> = cells.into_iter().map(describe).collect();
                Ok(format!(
                    "{reference} approved after its head commit: {} (auto-reviewer; {})",
                    auto_approvers.join(", "),
                    desc.join(", ")
                ))
            } else {
                Err(err)
            }
        }
    }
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

    const AUTO_REV: &str = "jimhillr-reviewer-app[bot]";
    const AGT_APP: &str = "jimhillr-agt-app[bot]";

    fn pr_full(
        author: &str,
        title: &str,
        changed: usize,
        labels: &[&str],
        draft: bool,
        body: Option<&str>,
    ) -> Vec<Value> {
        let label_vals: Vec<Value> = labels.iter().map(|l| json!({"name": l})).collect();
        vec![json!({
            "number": 42,
            "state": "open",
            "draft": draft,
            "title": title,
            "body": body,
            "labels": label_vals,
            "base": {"ref": "main", "repo": {"owner": {"login": "jimhillr", "type": "User"}}},
            "head": {"sha": SHA},
            "user": {"login": author},
            "changed_files": changed,
        })]
    }

    #[test]
    fn auto_reviewer_approves_product_plane_agent_change_prs() {
        for author in [AGT_APP, "jimhillr-agt"] {
            let pulls = pr_full(author, "cookbook: fix layout", 2, &[], false, None);
            let res = decide(
                &real(),
                SHA,
                &pulls,
                &[ok(AUTO_REV)],
                &files(&["cookbook/src/main.rs", "cookbook/README.md"]),
                &[],
            )
            .expect("product-plane agent PR should pass");
            assert!(
                res.contains("#42 approved")
                    && res.contains(AUTO_REV)
                    && res.contains("auto-reviewer"),
                "{res}"
            );
        }
    }

    #[test]
    fn auto_reviewer_rejects_dev_and_shared_agent_prs() {
        for path in [
            "forge/merger/src/hub.rs",
            "design_system/src/lib.rs",
            "README.md",
            ".github/workflows/pull-request-ci.yml",
        ] {
            let pulls = pr_full(AGT_APP, "update code", 1, &[], false, None);
            let res = decide(&real(), SHA, &pulls, &[ok(AUTO_REV)], &files(&[path]), &[]);
            assert!(res.is_err(), "should reject non-product agent path {path}");
        }
        // Mixed product + dev path must also be rejected.
        let pulls = pr_full(AGT_APP, "mixed", 2, &[], false, None);
        assert!(
            decide(
                &real(),
                SHA,
                &pulls,
                &[ok(AUTO_REV)],
                &files(&["cookbook/src/a.rs", "forge/merger/src/hub.rs"]),
                &[]
            )
            .is_err()
        );
    }

    #[test]
    fn auto_reviewer_rejects_docs_only_and_protected_domains() {
        for path in [
            "cookbook/docs/guide.md",
            "cookbook/README.md",
            "cookbook/docs/requirements.md",
            "cookbook/docs/cost.toml",
            "cookbook/wrangler.toml",
            "cookbook/docs/threat.toml",
            "cookbook/quality.toml",
            "cookbook/secrets.toml",
            "infra/src/main.rs",
            "standards/reviewers.toml",
            ".github/workflows/infra-mint.yml",
        ] {
            let pulls = pr_full(AGT_APP, "cookbook: change", 1, &[], false, None);
            let res = decide(&real(), SHA, &pulls, &[ok(AUTO_REV)], &files(&[path]), &[]);
            assert!(
                res.is_err(),
                "should reject protected/docs-only path {path}"
            );
        }
        // Even alongside a regular product source file, protected domains fail.
        for protected in [
            "cookbook/docs/requirements.md",
            "cookbook/docs/cost.toml",
            "cookbook/docs/threat.toml",
            "cookbook/quality.toml",
            "cookbook/secrets.toml",
        ] {
            let pulls = pr_full(AGT_APP, "cookbook: change", 2, &[], false, None);
            let res = decide(
                &real(),
                SHA,
                &pulls,
                &[ok(AUTO_REV)],
                &files(&["cookbook/src/a.rs", protected]),
                &[],
            );
            assert!(
                res.is_err(),
                "should reject mixed protected path {protected}"
            );
        }
    }

    #[test]
    fn auto_reviewer_rejects_blocking_labels_attention_tags_draft_self_and_changes_requested() {
        for label in [
            "needs-human",
            "human-review",
            "cost",
            "credential-change",
            "security",
        ] {
            let pulls = pr_full(AGT_APP, "cookbook: fix", 1, &[label], false, None);
            assert!(
                decide(
                    &real(),
                    SHA,
                    &pulls,
                    &[ok(AUTO_REV)],
                    &files(&["cookbook/src/a.rs"]),
                    &[]
                )
                .is_err(),
                "should reject label {label}"
            );
        }
        for tag in [
            "must-requirement-changed",
            "cost-changed",
            "threat-risk-changed",
        ] {
            let body = format!("## Attention\n\n- 🟠 {tag}: details\n");
            let pulls = pr_full(AGT_APP, "cookbook: fix", 1, &[], false, Some(&body));
            assert!(
                decide(
                    &real(),
                    SHA,
                    &pulls,
                    &[ok(AUTO_REV)],
                    &files(&["cookbook/src/a.rs"]),
                    &[]
                )
                .is_err(),
                "should reject attention tag {tag}"
            );
        }
        // Mentioning a tag in Details (outside Attention) does not block.
        let benign_body = "## Attention\n\n- 🟢 cost-unchanged\n\n## Details\n\nMentions cost-changed in prose.\n";
        let pulls = pr_full(AGT_APP, "cookbook: fix", 1, &[], false, Some(benign_body));
        assert!(
            decide(
                &real(),
                SHA,
                &pulls,
                &[ok(AUTO_REV)],
                &files(&["cookbook/src/a.rs"]),
                &[]
            )
            .is_ok()
        );
        // Draft PR is rejected.
        let draft = pr_full(AGT_APP, "cookbook: fix", 1, &[], true, None);
        assert!(
            decide(
                &real(),
                SHA,
                &draft,
                &[ok(AUTO_REV)],
                &files(&["cookbook/src/a.rs"]),
                &[]
            )
            .is_err()
        );
        // Self-approval by auto-reviewer is rejected.
        let self_pr = pr_full(AUTO_REV, "cookbook: fix", 1, &[], false, None);
        assert!(
            decide(
                &real(),
                SHA,
                &self_pr,
                &[ok(AUTO_REV)],
                &files(&["cookbook/src/a.rs"]),
                &[]
            )
            .is_err()
        );
        // External unknown author is rejected.
        let external = pr_full("stranger", "cookbook: fix", 1, &[], false, None);
        assert!(
            decide(
                &real(),
                SHA,
                &external,
                &[ok(AUTO_REV)],
                &files(&["cookbook/src/a.rs"]),
                &[]
            )
            .is_err()
        );
        // Outstanding CHANGES_REQUESTED blocks auto-reviewer.
        let pulls = pr_full(AGT_APP, "cookbook: fix", 1, &[], false, None);
        let reviews = [
            review("jimhillr", "CHANGES_REQUESTED", SHA, AT, 1),
            review(AUTO_REV, "APPROVED", SHA, "2026-11-28T12:00:00Z", 2),
        ];
        assert!(
            decide(
                &real(),
                SHA,
                &pulls,
                &reviews,
                &files(&["cookbook/src/a.rs"]),
                &[]
            )
            .is_err()
        );
    }

    #[test]
    fn auto_reviewer_approves_safe_dependabot_bumps_across_planes() {
        let cases = [
            (
                "Bump serde from 1.0.210 to 1.0.215 in /cookbook",
                "cookbook/Cargo.lock",
            ),
            (
                "chore(deps): bump clap from 4.5.60 to 4.6.10 in /my_lang in the rust-dependencies group across 1 directory",
                "my_lang/Cargo.lock",
            ),
            (
                "chore(deps): bump serde from 1.0.210 to 1.1.0 in /design_system",
                "design_system/Cargo.toml",
            ),
            (
                "chore(deps): bump anyhow from 1.0.104 to 1.0.105 in /forge/merger",
                "forge/merger/Cargo.lock",
            ),
            (
                "chore(deps): bump rustls from 0.23.35 to 0.23.46 in /cahokia",
                "cahokia/Cargo.lock",
            ),
            (
                "chore(deps): bump actions/checkout from v4.1.0 to v4.2.2",
                ".github/workflows/pull-request-ci.yml",
            ),
            (
                "chore(deps): bump toml from 1.2.1+spec-1.1.0 to 1.2.2+spec-1.1.0 in /chores",
                "chores/Cargo.lock",
            ),
        ];
        for (title, path) in cases {
            let pulls = pr_full(DEPENDABOT_AUTHOR, title, 1, &[], false, None);
            let res = decide(&real(), SHA, &pulls, &[ok(AUTO_REV)], &files(&[path]), &[]);
            assert!(
                res.is_ok(),
                "should approve safe dependabot PR: {title} ({path}): {res:?}"
            );
        }
    }

    #[test]
    fn auto_reviewer_rejects_unsafe_dependabot_bumps_pins_and_protected_paths() {
        let cases = [
            // Major bumps
            (
                "Bump serde from 1.0.210 to 2.0.0 in /cookbook",
                "cookbook/Cargo.toml",
            ),
            (
                "chore(deps): bump actions/checkout from 6 to 7",
                ".github/workflows/pull-request-ci.yml",
            ),
            // 0.x minor bumps count as major
            (
                "chore(deps): bump base64 from 0.22.1 to 0.23.1 in /forge/merger",
                "forge/merger/Cargo.toml",
            ),
            (
                "Bump toml from 0.8.23 to 0.9.0 in /chores",
                "chores/Cargo.toml",
            ),
            // 0.0.x patch bumps are breaking
            (
                "Bump alpha-crate from 0.0.1 to 0.0.2 in /cookbook",
                "cookbook/Cargo.toml",
            ),
            // Pre-release or downgrade or multi-update group PR
            (
                "Bump serde from 1.0.210 to 1.0.215-rc.1 in /cookbook",
                "cookbook/Cargo.toml",
            ),
            (
                "Bump serde from 1.0.215 to 1.0.210 in /cookbook",
                "cookbook/Cargo.toml",
            ),
            (
                "chore(deps): bump the rust-dependencies group in /cookbook with 3 updates",
                "cookbook/Cargo.lock",
            ),
            // Pinned dependencies
            (
                "Bump dioxus from 0.6.1 to 0.6.2 in /cahokia",
                "cahokia/Cargo.toml",
            ),
            (
                "Bump dioxus-web from 0.6.1 to 0.6.2 in /cahokia",
                "cahokia/web/Cargo.toml",
            ),
            (
                "Bump sycamore from 0.8.2 to 0.8.3 in /sparkhill/website",
                "sparkhill/website/Cargo.toml",
            ),
            (
                "Bump sycamore-macro from 0.8.2 to 0.8.3 in /profiles/jimhillr",
                "profiles/jimhillr/Cargo.lock",
            ),
            (
                "Bump terrars from 0.1.0 to 0.1.1 in /infra",
                "infra/Cargo.toml",
            ),
            // Protected domains (credential, minting, risk, cost)
            (
                "Bump serde from 1.0.210 to 1.0.215 in /infra",
                "infra/Cargo.lock",
            ),
            (
                "Bump serde from 1.0.210 to 1.0.215 in /tofu_state",
                "tofu_state/Cargo.lock",
            ),
            (
                "Bump serde from 1.0.210 to 1.0.215 in /auth_sdk",
                "auth_sdk/Cargo.lock",
            ),
            (
                "Bump actions/checkout from 4.1.0 to 4.2.0",
                ".github/workflows/infra-mint.yml",
            ),
            (
                "Bump serde from 1.0.210 to 1.0.215",
                "standards/reviewers.toml",
            ),
        ];
        for (title, path) in cases {
            let pulls = pr_full(DEPENDABOT_AUTHOR, title, 1, &[], false, None);
            let res = decide(&real(), SHA, &pulls, &[ok(AUTO_REV)], &files(&[path]), &[]);
            assert!(
                res.is_err(),
                "should reject unsafe dependabot PR: {title} ({path})"
            );
        }
    }

    #[test]
    fn other_bots_never_count_even_on_eligible_prs() {
        let pulls = pr_full(AGT_APP, "cookbook: fix", 1, &[], false, None);
        for bot in [
            "jimhillr-agt-app[bot]",
            "jimhillr-agt[bot]",
            "jimhillr-gate[bot]",
            "jimhillr-reviewer[bot]",
            "dependabot[bot]",
            "random-bot[bot]",
        ] {
            let res = decide(
                &real(),
                SHA,
                &pulls,
                &[ok(bot)],
                &files(&["cookbook/src/a.rs"]),
                &[bot.to_string()],
            );
            assert!(res.is_err(), "bot {bot} must never count");
        }
    }
}
