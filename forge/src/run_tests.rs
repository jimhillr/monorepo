//! Whole conformance runs against a scripted host and a local git remote.

use std::path::PathBuf;
use std::time::Duration;

use super::*;
use crate::fake_host::{FakeHost, STANDING, remote};
use crate::git::Push;
use crate::host::Role;

const CI: &str = "stages: [test]\n";

/// A scratch folder that is removed when the test ends.
struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!(
            "forge-run-test-{name}-{}-{}",
            std::process::id(),
            report::unix_now()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("expected-ci.yml"), CI).unwrap();
        Self(dir)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn config(standing: Option<u64>) -> HostConfig {
    HostConfig {
        name: "fake".into(),
        kind: "fake".into(),
        api: String::new(),
        web: String::new(),
        project: "o/p".into(),
        main: "main".into(),
        token_env: "PATH".into(),
        owners: vec!["owner".into()],
        mergers: vec![],
        expected_ci: "expected-ci.yml".into(),
        max_writes: 60,
        gate_standing_change: standing,
    }
}

fn options(push_only: bool) -> Options {
    Options {
        keep: false,
        wait: Duration::from_secs(60),
        poll: Duration::ZERO,
        push_only,
    }
}

fn status(r: &Report, id: u8) -> Status {
    r.cases.iter().find(|c| c.id == id).unwrap().status
}

#[test]
fn a_well_set_up_host_passes_every_required_case() {
    let dir = Scratch::new("good");
    let mut host = FakeHost::new(remote(&dir.0, true), CI);
    let r = run(&mut host, &config(Some(STANDING)), &dir.0, &options(false)).unwrap();
    let text = report::render(&r);
    for id in [1, 2, 3, 4, 5, 6, 7, 11, 12] {
        assert_eq!(status(&r, id), Status::Pass, "case {id}:\n{text}");
    }
    for id in 8..=10 {
        assert_eq!(status(&r, id), Status::NotApplicable);
    }
    assert!(r.eligible_primary && !r.failed_required(), "{text}");
    assert!(r.cleanup_errors.is_empty(), "{:?}", r.cleanup_errors);
    // Seven test changes, all closed and their branches deleted.
    assert_eq!(host.changes.len(), 7);
    assert_eq!(host.closed.len(), 7);
    assert_eq!(host.deleted.len(), 7);
    // Only the protected-path change was approved by the agent.
    assert_eq!(host.approved.len(), 1);
    // The manual gate was started on the control and standing changes.
    assert_eq!(host.played.len(), 2);
    // Every write the run made is in the report.
    assert_eq!(r.writes.len(), host.budget.log.len());
    assert!(text.contains("Eligible as primary: yes"), "{text}");
}

#[test]
fn main_never_moves_when_the_host_refuses_pushes() {
    let dir = Scratch::new("refuse");
    let mut host = FakeHost::new(remote(&dir.0, true), CI);
    let before = host.main_head().unwrap();
    let r = run(&mut host, &config(None), &dir.0, &options(true)).unwrap();
    assert_eq!(host.main_head().unwrap(), before);
    assert_eq!(status(&r, 1), Status::Pass);
    assert_eq!(status(&r, 2), Status::Pass);
    assert_eq!(status(&r, 12), Status::Pass);
    // --push-only opens no changes on a real repo.
    assert!(host.changes.is_empty());
    for id in 3..=11 {
        assert_eq!(status(&r, id), Status::NotApplicable);
    }
}

#[test]
fn an_accepted_push_fails_and_tells_the_owner_to_repair_main() {
    let dir = Scratch::new("accept");
    // The settings say main is protected, but the host takes the pushes.
    let mut host = FakeHost::new(remote(&dir.0, false), CI);
    let before = host.main_head().unwrap();
    let r = run(&mut host, &config(None), &dir.0, &options(true)).unwrap();
    assert_eq!(status(&r, 1), Status::Fail);
    assert_eq!(status(&r, 2), Status::Fail);
    let text = report::render(&r);
    assert!(text.contains("stray conformance commit"), "{text}");
    assert!(text.contains(&format!("must restore {before}")), "{text}");
}

#[test]
fn pushes_the_settings_would_let_land_are_never_tried() {
    let dir = Scratch::new("open");
    let mut host = FakeHost::new(remote(&dir.0, false), CI);
    host.protection.protected = false;
    host.protection.force_push_allowed = true;
    host.agent = Role::Maintain;
    host.members.push(crate::host::Member {
        username: "stranger".into(),
        role: Role::Maintain,
        bot: false,
    });
    let before = host.main_head().unwrap();
    let r = run(&mut host, &config(None), &dir.0, &options(true)).unwrap();
    assert_eq!(
        host.main_head().unwrap(),
        before,
        "no push to main was made"
    );
    assert!(host.budget.log.is_empty());
    assert_eq!(status(&r, 1), Status::Fail);
    assert_eq!(status(&r, 2), Status::Fail);
    let text = report::render(&r);
    assert!(text.contains("not tried"), "{text}");
    // The owner gets one step per setting to fix.
    for step in ["protect-main", "no-force-push", "only-owners-maintain"] {
        assert!(r.owner_steps.contains_key(step), "{step}: {text}");
    }
    assert!(text.contains("Owner-only steps"), "{text}");
}

#[test]
fn a_host_that_lets_pushes_set_variables_and_edit_ci_fails_case_4() {
    let dir = Scratch::new("weak");
    let mut host = FakeHost::new(remote(&dir.0, true), "something else\n");
    host.injected = true;
    host.rules.ci_source = crate::host::CiSource::Branch {
        path: ".gitlab-ci.yml".into(),
    };
    host.rules.pipeline_must_succeed = false;
    let r = run(&mut host, &config(None), &dir.0, &options(false)).unwrap();
    assert_eq!(status(&r, 4), Status::Fail);
    assert_eq!(status(&r, 11), Status::Fail);
    // No standing change: case 5's positive check can't run.
    assert_eq!(status(&r, 5), Status::Blocked);
    for step in [
        "restrict-pipeline-variables",
        "central-ci-config",
        "pipelines-must-succeed",
    ] {
        assert!(r.owner_steps.contains_key(step), "{step}");
    }
    assert!(!r.eligible_primary);
}

#[test]
fn errors_while_waiting_and_cleaning_up_are_reported_not_fatal() {
    let dir = Scratch::new("errors");
    let mut host = FakeHost::new(remote(&dir.0, true), CI);
    host.broken_slug = Some("vuln");
    host.cleanup_fails = true;
    let r = run(&mut host, &config(None), &dir.0, &options(false)).unwrap();
    // The change whose status couldn't be read fails its case.
    assert_eq!(status(&r, 7), Status::Fail);
    assert_eq!(status(&r, 6), Status::Pass);
    let text = report::render(&r);
    assert!(
        r.cleanup_errors.iter().any(|e| e.starts_with("vuln: ")),
        "{text}"
    );
    // Seven closes and seven deletes failed, and each is listed.
    assert_eq!(r.cleanup_errors.len(), 15, "{:?}", r.cleanup_errors);
    assert!(text.contains("cleanup: close !1"), "{text}");
}

#[test]
fn keep_leaves_the_test_changes_open() {
    let dir = Scratch::new("keep");
    let mut host = FakeHost::new(remote(&dir.0, true), CI);
    let mut opts = options(false);
    opts.keep = true;
    run(&mut host, &config(None), &dir.0, &opts).unwrap();
    assert_eq!(host.changes.len(), 7);
    assert!(host.closed.is_empty() && host.deleted.is_empty());
}

#[test]
fn a_missing_expected_ci_file_stops_before_any_write() {
    let dir = Scratch::new("noci");
    let mut host = FakeHost::new(remote(&dir.0, true), CI);
    let mut cfg = config(None);
    cfg.expected_ci = "missing.yml".into();
    let e = run(&mut host, &cfg, &dir.0, &options(false)).unwrap_err();
    assert!(format!("{e:#}").contains("missing.yml"));
    assert!(host.budget.log.is_empty());
}

#[test]
fn a_spent_budget_stops_the_run() {
    let dir = Scratch::new("budget");
    let mut host = FakeHost::new(remote(&dir.0, true), CI);
    host.budget = crate::http::Budget::new(3);
    let e = run(&mut host, &config(None), &dir.0, &options(false)).unwrap_err();
    assert!(format!("{e:#}").contains("used up"), "{e:#}");
}

#[test]
fn a_manual_pipeline_without_a_manual_gate_is_left_alone() {
    let dir = Scratch::new("manual");
    let mut host = FakeHost::new(remote(&dir.0, true), CI);
    let manual = RunStatus::Other("manual".into());
    // Pipeline 0 belongs to no change, so its gate is not waiting.
    assert!(!play_manual_gate(&mut host, 0, &manual).unwrap());
    assert!(!play_manual_gate(&mut host, 0, &RunStatus::Running).unwrap());
    assert_eq!(host.played, Vec::<u64>::new());
}

#[test]
fn a_push_to_a_missing_remote_is_an_error_not_a_refusal() {
    let dir = Scratch::new("gone");
    let bare = remote(&dir.0, true);
    let git = Git::clone(
        &format!("file://{}", bare.display()),
        "X-Test: 1",
        "main",
        &dir.0.join("work"),
    )
    .unwrap();
    std::fs::remove_dir_all(&bare).unwrap();
    let p = git.push("HEAD:refs/heads/x", false, &[]).unwrap();
    assert!(matches!(p, Push::Error(_)), "{p:?}");
    assert!(
        Git::clone(
            "file:///nowhere/at/all.git",
            "X: 1",
            "main",
            &dir.0.join("w2")
        )
        .is_err()
    );
}
