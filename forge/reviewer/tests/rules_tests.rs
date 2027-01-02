//! Integration tests for `forge_reviewer::rules` against the live
//! `standards/reviewers.toml` policy.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use ci_gate::policy::Policy;
use forge_reviewer::rules::{
    Decision, PullRequestInput, ReviewContext, already_approved, evaluate, worth_a_sweep,
};
use serde_json::{Value, json};

const SHA: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

fn real_policy() -> Policy {
    let mut p = Policy::parse(include_str!("../../../standards/reviewers.toml"))
        .expect("standards/reviewers.toml parses");
    // The Worker reads each project's docs/project.toml from main.
    p.load_project_files(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."))
        .expect("every docs/project.toml names a plane");
    p
}

fn green_checks() -> Value {
    json!({
        "total_count": 2,
        "check_runs": [
            {
                "name": "CI result",
                "status": "completed",
                "conclusion": "cancelled",
                "started_at": "2026-12-02T10:00:00Z",
                "app": {"slug": "github-actions"}
            },
            {
                "name": "CI result",
                "status": "completed",
                "conclusion": "success",
                "started_at": "2026-12-02T10:05:00Z",
                "app": {"slug": "github-actions"}
            }
        ]
    })
}

fn empty_status() -> Value {
    json!({"statuses": []})
}

fn green_attention() -> String {
    "\
## Attention

- 🟢 requirements-unchanged
- 🟢 cost-unchanged
- 🟢 risk-unchanged
- 🟢 docs-unchanged

## What changed

Fixed cookbook search filter.
"
    .to_string()
}

fn agent_pr() -> PullRequestInput {
    PullRequestInput {
        number: 42,
        state: "open".into(),
        draft: false,
        base_ref: "main".into(),
        head_sha: SHA.into(),
        head_ref: "claude/x".into(),
        same_repo: true,
        author: "jimhillr-agt-app[bot]".into(),
        title: "cookbook: fix search filter".into(),
        body: green_attention(),
        mergeable: Some(true),
        mergeable_state: Some("clean".into()),
        labels: vec![],
        additions: 40,
        deletions: 12,
    }
}

fn dependabot_pr(title: &str, body: &str) -> PullRequestInput {
    PullRequestInput {
        number: 99,
        state: "open".into(),
        draft: false,
        base_ref: "main".into(),
        head_sha: SHA.into(),
        head_ref: "claude/x".into(),
        same_repo: true,
        author: "dependabot[bot]".into(),
        title: title.into(),
        body: body.into(),
        mergeable: Some(true),
        mergeable_state: Some("clean".into()),
        labels: vec!["dependencies".into(), "rust".into()],
        additions: 10,
        deletions: 10,
    }
}

fn eval_with(
    policy: &Policy,
    pr: &PullRequestInput,
    files: &[String],
    checks: &Value,
    reviews: &[Value],
) -> Decision {
    let status = empty_status();
    evaluate(
        policy,
        &ReviewContext {
            pr,
            files,
            check_runs: checks,
            combined_status: &status,
            reviews,
            commits: &[],
        },
    )
}

#[test]
fn approves_eligible_product_plane_agent_pr() {
    let p = real_policy();
    let files = vec!["cookbook/src/search.rs".into()];
    let d = eval_with(&p, &agent_pr(), &files, &green_checks(), &[]);
    assert!(matches!(
        d,
        Decision::Approve {
            rule: "product-plane-agent",
            ..
        }
    ));
}

#[test]
fn agent_pr_needs_ci_result_and_every_other_check_green() {
    let p = real_policy();
    let files = vec!["cookbook/src/search.rs".into()];
    let run = |name: &str, conclusion: &str| {
        json!({
            "name": name, "status": "completed", "conclusion": conclusion,
            "started_at": "2026-12-23T10:00:00Z", "app": {"slug": "github-actions"}
        })
    };
    let page = |runs: &[Value]| json!({"total_count": runs.len(), "check_runs": runs});

    // No `PR summary` check: nothing has posted one since 2026-12-17.
    let ci = page(&[run("CI result", "success")]);
    let d = eval_with(&p, &agent_pr(), &files, &ci, &[]);
    assert!(matches!(d, Decision::Approve { .. }), "{d:?}");

    for checks in [
        page(&[run("PR checks", "success")]),
        page(&[run("CI result", "failure")]),
        page(&[run("CI result", "success"), run("PR checks", "failure")]),
    ] {
        let d = eval_with(&p, &agent_pr(), &files, &checks, &[]);
        assert!(matches!(d, Decision::Skip(_)), "{d:?}");
    }
}

#[test]
fn approves_legacy_agent_login_with_docs_changed() {
    let p = real_policy();
    let mut pr = agent_pr();
    pr.author = "jimhillr-agt".into();
    pr.body = pr.body.replace("docs-unchanged", "docs-changed");
    let files = vec!["cookbook/src/search.rs".into(), "cookbook/README.md".into()];
    let d = eval_with(&p, &pr, &files, &green_checks(), &[]);
    assert!(matches!(
        d,
        Decision::Approve {
            rule: "product-plane-agent",
            ..
        }
    ));
}

#[test]
fn skips_agent_pr_in_dev_or_shared_plane() {
    let p = real_policy();
    assert!(matches!(
        eval_with(
            &p,
            &agent_pr(),
            &["forge/reviewer/src/lib.rs".into()],
            &green_checks(),
            &[]
        ),
        Decision::Skip(_)
    ));
    assert!(matches!(
        eval_with(
            &p,
            &agent_pr(),
            &["design_system/src/lib.rs".into()],
            &green_checks(),
            &[]
        ),
        Decision::Skip(_)
    ));
}

#[test]
fn skips_every_protected_domain_and_docs_only() {
    let p = real_policy();
    for bad_files in [
        vec![
            "cookbook/docs/requirements.md".into(),
            "cookbook/src/a.rs".into(),
        ],
        vec![
            "cookbook/docs/requirements/COOK-001.md".into(),
            "cookbook/src/a.rs".into(),
        ],
        vec![
            "cookbook/docs/requirements/README.md".into(),
            "cookbook/src/a.rs".into(),
        ],
        vec!["cookbook/docs/cost.toml".into(), "cookbook/src/a.rs".into()],
        vec![
            "cookbook/docs/risks/COOK-T9.toml".into(),
            "cookbook/src/a.rs".into(),
        ],
        vec![
            "cookbook/docs/threat.toml".into(),
            "cookbook/src/a.rs".into(),
        ],
        vec![
            "cookbook/docs/quality.toml".into(),
            "cookbook/src/a.rs".into(),
        ],
        vec!["cookbook/secrets.toml".into(), "cookbook/src/a.rs".into()],
        vec!["cookbook/README.md".into()],
        vec![
            "cookbook/cloudflare/wrangler.toml".into(),
            "cookbook/src/a.rs".into(),
        ],
    ] {
        let d = eval_with(&p, &agent_pr(), &bad_files, &green_checks(), &[]);
        assert!(
            matches!(d, Decision::Skip(_)),
            "expected Skip for {bad_files:?}, got {d:?}"
        );
    }
}

#[test]
fn skips_blocking_labels_drafts_conflicts_and_non_main_base() {
    let p = real_policy();
    let files = vec!["cookbook/src/a.rs".into()];

    for label in [
        "needs-human",
        "human-review",
        "cost",
        "credential-change",
        "security",
    ] {
        let mut pr = agent_pr();
        pr.labels = vec![label.into()];
        assert!(matches!(
            eval_with(&p, &pr, &files, &green_checks(), &[]),
            Decision::Skip(_)
        ));
    }

    let mut draft = agent_pr();
    draft.draft = true;
    assert!(matches!(
        eval_with(&p, &draft, &files, &green_checks(), &[]),
        Decision::Skip(_)
    ));

    let mut conflict = agent_pr();
    conflict.mergeable = Some(false);
    assert!(matches!(
        eval_with(&p, &conflict, &files, &green_checks(), &[]),
        Decision::Skip(_)
    ));

    let mut non_main = agent_pr();
    non_main.base_ref = "develop".into();
    assert!(matches!(
        eval_with(&p, &non_main, &files, &green_checks(), &[]),
        Decision::Skip(_)
    ));
}

#[test]
fn skips_if_already_approved_on_same_sha_or_changes_requested() {
    let p = real_policy();
    let files = vec!["cookbook/src/a.rs".into()];

    let already = vec![json!({
        "id": 10,
        "user": {"login": "jimhillr-reviewer-app[bot]"},
        "state": "APPROVED",
        "commit_id": SHA,
        "submitted_at": "2026-12-02T10:10:00Z"
    })];
    assert!(matches!(
        eval_with(&p, &agent_pr(), &files, &green_checks(), &already),
        Decision::Skip(ref msg) if msg.contains("already approved")
    ));

    let old_sha = vec![json!({
        "id": 10,
        "user": {"login": "jimhillr-reviewer-app[bot]"},
        "state": "APPROVED",
        "commit_id": "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
        "submitted_at": "2026-12-02T10:00:00Z"
    })];
    assert!(matches!(
        eval_with(&p, &agent_pr(), &files, &green_checks(), &old_sha),
        Decision::Approve { .. }
    ));

    let cr = vec![json!({
        "id": 11,
        "user": {"login": "jimhillr"},
        "state": "CHANGES_REQUESTED",
        "commit_id": SHA,
        "submitted_at": "2026-12-02T10:11:00Z"
    })];
    assert!(matches!(
        eval_with(&p, &agent_pr(), &files, &green_checks(), &cr),
        Decision::Skip(ref msg) if msg.contains("changes requested")
    ));
}

#[test]
fn skips_agent_pr_with_bad_attention_or_over_size_cap() {
    let p = real_policy();
    let files = vec!["cookbook/src/a.rs".into()];

    let mut no_att = agent_pr();
    no_att.body = "Just a description".into();
    assert!(matches!(
        eval_with(&p, &no_att, &files, &green_checks(), &[]),
        Decision::Skip(_)
    ));

    let mut orange = agent_pr();
    orange.body = orange.body.replace("cost-unchanged", "cost-changed");
    assert!(matches!(
        eval_with(&p, &orange, &files, &green_checks(), &[]),
        Decision::Skip(_)
    ));

    let mut big = agent_pr();
    big.additions = 1000;
    big.deletions = 501;
    assert!(matches!(
        eval_with(&p, &big, &files, &green_checks(), &[]),
        Decision::Skip(_)
    ));
}

#[test]
fn approves_dependabot_patch_and_minor_across_product_shared_dev() {
    let p = real_policy();
    let ci_only = json!({
        "total_count": 1,
        "check_runs": [{
            "name": "CI result",
            "status": "completed",
            "conclusion": "success",
            "started_at": "2026-12-02T10:05:00Z",
            "app": {"slug": "github-actions"}
        }]
    });

    for (files, title) in [
        (
            vec!["cookbook/Cargo.toml".into(), "cookbook/Cargo.lock".into()],
            "Bump serde from 1.0.228 to 1.0.229 in /cookbook",
        ),
        (
            vec!["design_system/Cargo.lock".into()],
            "Bump serde from 1.0.228 to 1.1.0 in /design_system",
        ),
        (
            vec!["chores/Cargo.lock".into()],
            "Bump toml from 0.8.22 to 0.8.23 in /chores",
        ),
    ] {
        let pr = dependabot_pr(title, "Bumps crate.");
        let d = eval_with(&p, &pr, &files, &ci_only, &[]);
        assert!(
            matches!(
                d,
                Decision::Approve {
                    rule: "dependabot-patch-minor",
                    ..
                }
            ),
            "expected Approve for {title}, got {d:?}"
        );
    }
}

#[test]
fn approves_dependabot_group_pr_when_every_bump_is_patch_or_minor() {
    let p = real_policy();
    let body = "\
Bumps the rust-dependencies group in /cookbook with 2 updates:

| Package | From | To |
| --- | --- | --- |
| [serde](https://github.com/serde-rs/serde) | `1.0.228` | `1.0.229` |
| [toml](https://github.com/toml-rs/toml) | `0.8.22` | `0.8.23` |
";
    let pr = dependabot_pr(
        "Bump the rust-dependencies group in /cookbook with 2 updates",
        body,
    );
    let files = vec!["cookbook/Cargo.toml".into(), "cookbook/Cargo.lock".into()];
    let d = eval_with(&p, &pr, &files, &green_checks(), &[]);
    assert!(matches!(
        d,
        Decision::Approve {
            rule: "dependabot-patch-minor",
            ..
        }
    ));
}

#[test]
fn rejects_dependabot_major_bump_and_zero_x_minor_bump() {
    let p = real_policy();
    let files = vec!["cookbook/Cargo.lock".into()];

    let major = dependabot_pr("Bump serde from 1.0.229 to 2.0.0", "");
    assert!(matches!(
        eval_with(&p, &major, &files, &green_checks(), &[]),
        Decision::Skip(ref m) if m.contains("major")
    ));

    let zero_minor = dependabot_pr("Bump toml from 0.8.23 to 0.9.0", "");
    assert!(matches!(
        eval_with(&p, &zero_minor, &files, &green_checks(), &[]),
        Decision::Skip(ref m) if m.contains("0.x minor")
    ));

    let group_body = "\
| Package | From | To |
| --- | --- | --- |
| serde | `1.0.228` | `1.0.229` |
| toml | `0.8.22` | `0.9.0` |
";
    let mixed = dependabot_pr(
        "Bump the rust-dependencies group in /cookbook with 2 updates",
        group_body,
    );
    assert!(matches!(
        eval_with(&p, &mixed, &files, &green_checks(), &[]),
        Decision::Skip(_)
    ));
}

#[test]
fn rejects_dependabot_pinned_dependencies_and_protected_domains() {
    let p = real_policy();

    let dioxus = dependabot_pr("Bump dioxus from 0.5.6 to 0.5.7 in /cahokia", "");
    assert!(matches!(
        eval_with(
            &p,
            &dioxus,
            &["cahokia/Cargo.lock".into()],
            &green_checks(),
            &[]
        ),
        Decision::Skip(ref m) if m.contains("pinned")
    ));

    let sycamore = dependabot_pr("Bump sycamore from 0.8.1 to 0.8.2", "");
    assert!(matches!(
        eval_with(
            &p,
            &sycamore,
            &["sparkhill/website/Cargo.lock".into()],
            &green_checks(),
            &[]
        ),
        Decision::Skip(ref m) if m.contains("pinned")
    ));

    let infra_pr = dependabot_pr("Bump serde from 1.0.228 to 1.0.229 in /infra", "");
    assert!(matches!(
        eval_with(
            &p,
            &infra_pr,
            &["infra/Cargo.lock".into()],
            &green_checks(),
            &[]
        ),
        Decision::Skip(_)
    ));

    let auth_pr = dependabot_pr("Bump serde from 1.0.228 to 1.0.229 in /auth_sdk", "");
    assert!(matches!(
        eval_with(
            &p,
            &auth_pr,
            &["auth_sdk/Cargo.lock".into()],
            &green_checks(),
            &[]
        ),
        Decision::Skip(_)
    ));

    let unparseable = dependabot_pr(
        "Bump the rust-dependencies group with 2 updates",
        "no table",
    );
    assert!(matches!(
        eval_with(
            &p,
            &unparseable,
            &["cookbook/Cargo.lock".into()],
            &green_checks(),
            &[]
        ),
        Decision::Skip(_)
    ));
}

#[test]
fn already_approved_only_for_own_approval_of_this_head() {
    let review = |login: &str, state: &str, sha: &str| {
        json!({"id": 1, "user": {"login": login}, "state": state,
               "commit_id": sha, "submitted_at": "2026-12-05T17:08:35Z"})
    };
    let own = review("jimhillr-reviewer-app[bot]", "APPROVED", SHA);
    assert!(already_approved(std::slice::from_ref(&own), SHA));
    assert!(!already_approved(
        &[own],
        "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"
    ));
    assert!(!already_approved(
        &[review("jimhillr", "APPROVED", SHA)],
        SHA
    ));
    assert!(!already_approved(&[], SHA));
}

const PANE: &str = "jimhillr-pane-app[bot]";

fn generator_policy() -> Policy {
    let mut p = real_policy();
    p.generators.insert(
        "pane-claims".into(),
        ci_gate::generated::Generator {
            github: PANE.into(),
            paths: vec!["pane/data/claims/*.toml".into()],
            max_files: 5,
            max_lines: 50,
        },
    );
    p
}

fn generated_pr() -> PullRequestInput {
    PullRequestInput {
        number: 7,
        state: "open".into(),
        draft: false,
        base_ref: "main".into(),
        head_sha: SHA.into(),
        head_ref: "generated/pane-claims/cookbook".into(),
        same_repo: true,
        author: PANE.into(),
        title: "pane: claim cookbook".into(),
        body: "Claim cookbook for a thread.\n\nGenerated-by: pane-claims\n".into(),
        mergeable: Some(true),
        mergeable_state: Some("clean".into()),
        labels: vec![],
        additions: 4,
        deletions: 0,
    }
}

fn eval_generated(
    policy: &Policy,
    pr: &PullRequestInput,
    files: &[&str],
    commits: &[Value],
) -> Decision {
    let files: Vec<String> = files.iter().map(|s| (*s).to_string()).collect();
    let status = empty_status();
    let checks = green_checks();
    evaluate(
        policy,
        &ReviewContext {
            pr,
            files: &files,
            check_runs: &checks,
            combined_status: &status,
            reviews: &[],
            commits,
        },
    )
}

fn pane_commit() -> Value {
    json!({"sha": "1111111aaaa", "author": {"login": PANE}})
}

#[test]
fn a_declared_generated_change_waits_until_signatures_are_verified() {
    // Passes every path, flag and commit-author rule, but signatures can't
    // be verified yet (forge decision 0010 phase 3), so it fails closed.
    let p = generator_policy();
    let d = eval_generated(
        &p,
        &generated_pr(),
        &["pane/data/claims/cookbook.toml"],
        &[pane_commit()],
    );
    assert!(
        matches!(&d, Decision::Skip(reason) if reason.contains("can't be verified yet")),
        "{d:?}"
    );
}

#[test]
fn an_undeclared_bot_is_not_eligible() {
    let p = real_policy();
    let d = eval_generated(
        &p,
        &generated_pr(),
        &["pane/data/claims/cookbook.toml"],
        &[pane_commit()],
    );
    assert!(matches!(d, Decision::Skip(_)), "{d:?}");
}

#[test]
fn generated_changes_outside_their_paths_or_with_other_commits_wait() {
    let p = generator_policy();
    let ok = ["pane/data/claims/cookbook.toml"];
    for files in [
        &["pane/src/lib.rs"][..],
        &["pane/data/claims/cookbook.toml", "standards/reviewers.toml"][..],
        &["pane/docs/data/claims/x.toml"][..],
    ] {
        let d = eval_generated(&p, &generated_pr(), files, &[pane_commit()]);
        assert!(matches!(d, Decision::Skip(_)), "{files:?}: {d:?}");
    }
    let agent = json!({"sha": "2222222bbbb", "author": {"login": "jimhillr-agt-app[bot]"}});
    let d = eval_generated(&p, &generated_pr(), &ok, &[pane_commit(), agent]);
    assert!(matches!(d, Decision::Skip(_)), "{d:?}");
    let d = eval_generated(&p, &generated_pr(), &ok, &[]);
    assert!(matches!(d, Decision::Skip(_)), "{d:?}");
    let mut labelled = generated_pr();
    labelled.labels = vec!["needs-human".into()];
    let d = eval_generated(&p, &labelled, &ok, &[pane_commit()]);
    assert!(matches!(d, Decision::Skip(_)), "{d:?}");
    let mut unflagged = generated_pr();
    unflagged.body = "Claim cookbook.".into();
    let d = eval_generated(&p, &unflagged, &ok, &[pane_commit()]);
    assert!(matches!(d, Decision::Skip(_)), "{d:?}");
}

#[test]
fn a_sweep_reads_only_pull_requests_auto_review_could_approve() {
    let policy = real_policy();
    let listed = |login: &str, draft: bool, label: &str| json!({"draft": draft, "user": {"login": login}, "labels": [{"name": label}]});
    assert!(worth_a_sweep(
        &policy,
        &listed("jimhillr-agt-app[bot]", false, "bear_down")
    ));
    assert!(worth_a_sweep(
        &policy,
        &listed("dependabot[bot]", false, "dependencies")
    ));
    assert!(!worth_a_sweep(
        &policy,
        &listed("jimhillr-agt-app[bot]", true, "bear_down")
    ));
    assert!(!worth_a_sweep(
        &policy,
        &listed("jimhillr", false, "bear_down")
    ));
    assert!(!worth_a_sweep(
        &policy,
        &listed("jimhillr-agt-app[bot]", false, "Human-Review")
    ));
    assert!(!worth_a_sweep(&policy, &json!({"draft": false})));
}
