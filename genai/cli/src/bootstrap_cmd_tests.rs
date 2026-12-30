//! Tests for `genai bootstrap`: capacity planning, repo checks, task
//! recommendations and the text report.

use super::*;
use crate::test_git::{claude_profile, commit_all, git, init_repo, write};

type TestResult = Result<(), Box<dyn std::error::Error>>;

fn args(u7: Option<f64>, days: Option<f64>, u5: Option<f64>) -> Args {
    Args {
        agent: "claude".to_string(),
        u7,
        days_to_reset: days,
        u5,
        working: None,
        fetch: false,
        offline: false,
    }
}

#[test]
fn explicit_vendor_is_used_as_given() -> TestResult {
    assert_eq!(resolve_vendor("antigravity")?, "antigravity");
    Ok(())
}

#[test]
fn stopped_or_rate_limited_forge_starts_no_workers() -> TestResult {
    let profile = claude_profile();
    for state in ["stopped", "rate_limited"] {
        let (status, plan) = compute_capacity(
            &args(Some(0.1), Some(5.0), None),
            &profile,
            0,
            0,
            Some(state),
        )?;
        assert_eq!(status, state);
        assert_eq!(plan.pr_workers, 0);
        assert_eq!(plan.actor_workers, 0);
        assert!(plan.pacing.is_none());
    }
    Ok(())
}

#[test]
fn without_usage_numbers_capacity_is_conservative() -> TestResult {
    let profile = claude_profile();
    let (status, plan) = compute_capacity(&args(None, None, None), &profile, 2, 1, None)?;
    assert_eq!(status, "ready");
    assert_eq!(plan.mode, PacingMode::Conservative);
    // Cap 5, and the busier of working (2) and active writers (1) fills 2 slots.
    assert_eq!(plan.pr_workers, 3);
    assert_eq!(plan.forge_writer_cap, 5);
    Ok(())
}

#[test]
fn six_day_pacing_maps_each_window_state_to_a_status() -> TestResult {
    let profile = claude_profile();
    let cases = [
        (args(Some(0.20), Some(5.0), None), "ready"),
        (args(Some(0.50), Some(5.0), None), "ahead"),
        (args(Some(0.20), Some(5.0), Some(0.95)), "hold_5h"),
    ];
    for (a, want) in cases {
        let (status, plan) = compute_capacity(&a, &profile, 0, 0, None)?;
        assert_eq!(status, want);
        assert_eq!(plan.mode, PacingMode::SixDayPacing);
        assert!(plan.pacing.is_some());
        if want != "ready" {
            assert_eq!(plan.pr_workers + plan.actor_workers, 0, "{want}");
        }
    }
    Ok(())
}

#[test]
fn offline_override_keeps_its_status_but_still_paces() -> TestResult {
    let profile = claude_profile();
    let a = args(Some(0.20), Some(5.0), None);
    let (status, plan) = compute_capacity(&a, &profile, 0, 0, Some("offline"))?;
    assert_eq!(status, "offline");
    assert_eq!(plan.pr_workers, 5);
    Ok(())
}

#[test]
fn bad_usage_numbers_are_an_error() {
    let profile = claude_profile();
    assert!(compute_capacity(&args(Some(1.5), Some(5.0), None), &profile, 0, 0, None).is_err());
}

#[test]
fn clean_main_with_agent_identity_has_no_warnings() -> TestResult {
    let dir = tempfile::tempdir()?;
    init_repo(dir.path(), "jimhillr-agt", "agt@jimhillr.com");
    let check = inspect_repo(dir.path())?;
    assert_eq!(check.branch, "main");
    assert!(check.on_main && check.clean && check.identity_ok);
    assert!(check.warnings.is_empty(), "{:?}", check.warnings);
    Ok(())
}

#[test]
fn branch_dirty_tree_and_wrong_identity_each_warn() -> TestResult {
    let dir = tempfile::tempdir()?;
    init_repo(dir.path(), "Someone", "someone@example.com");
    git(dir.path(), &["checkout", "--quiet", "-b", "feature"]);
    write(dir.path(), "notes.txt", "draft\n");
    let check = inspect_repo(dir.path())?;
    assert!(!check.on_main && !check.clean && !check.identity_ok);
    assert_eq!(check.dirty_files, vec!["?? notes.txt".to_string()]);
    assert_eq!(check.warnings.len(), 3, "{:?}", check.warnings);
    assert!(check.warnings[0].contains("\"feature\""));
    assert!(check.warnings[1].contains("1 uncommitted"));
    assert!(check.warnings[2].contains("someone@example.com"));
    Ok(())
}

#[test]
fn fetch_remotes_fetches_origin_main() -> TestResult {
    let upstream = tempfile::tempdir()?;
    init_repo(upstream.path(), "jimhillr-agt", "agt@jimhillr.com");
    let clone = tempfile::tempdir()?;
    let clone_path = clone.path().join("c");
    let src = upstream.path().to_string_lossy().into_owned();
    let dst = clone_path.to_string_lossy().into_owned();
    git(upstream.path(), &["clone", "--quiet", &src, &dst]);

    write(upstream.path(), "new.txt", "new\n");
    commit_all(upstream.path(), "second");
    fetch_remotes(&clone_path)?;
    assert_eq!(
        git(&clone_path, &["rev-parse", "origin/main"]),
        git(upstream.path(), &["rev-parse", "HEAD"])
    );
    Ok(())
}

#[test]
fn fetch_remotes_fails_when_origin_is_gone() -> TestResult {
    let dir = tempfile::tempdir()?;
    init_repo(dir.path(), "jimhillr-agt", "agt@jimhillr.com");
    let missing = dir.path().join("no-such-remote");
    git(
        dir.path(),
        &["remote", "add", "origin", &missing.to_string_lossy()],
    );
    let err = fetch_remotes(dir.path()).err().ok_or("fetch should fail")?;
    assert!(err.to_string().contains("git fetch failed"), "{err}");
    Ok(())
}

#[test]
fn next_task_args_skip_open_pr_issues_and_exclude_busy_projects() {
    let args = next_task_args(
        2,
        &["genai/issues/a.md".to_string()],
        &["cookbook".to_string(), "bear_down".to_string()],
    );
    assert_eq!(
        args,
        [
            "next-task",
            "--json",
            "--count",
            "2",
            "--skip",
            "genai/issues/a.md",
            "--exclude",
            "cookbook",
            "--exclude",
            "bear_down",
            "--working",
            "cookbook,bear_down",
        ]
    );
    assert_eq!(
        next_task_args(1, &[], &[]),
        ["next-task", "--json", "--count", "1"]
    );
}

const NEXT_TASK_JSON: &str = r#"{
  "picks": [
    {"issue": {"path": "chores/issues/split-main.md", "kind": "todo", "priority": "priority",
       "tags": [], "added": "2026-12-01", "body": "Split the Rust CLI dispatcher into modules."},
     "key": "chores", "plane": "dev", "reason": "oldest priority issue",
     "batch": [{"path": "chores/issues/next.md", "kind": "todo", "priority": "backlog", "summary": "Next."}]},
    {"issue": {"path": "issues/fix-typo.md", "kind": "todo", "priority": "normal",
       "tags": ["docs"], "added": "2026-12-02", "body": "Fix a typo in the README."},
     "key": "repo", "side": "dev", "reason": "next in line"}
  ],
  "todos": [{"path": "genai/cli/src/main.rs", "line": 3, "text": "TODO: tidy"}]
}"#;

#[test]
fn next_task_picks_get_a_worker_model_each() -> TestResult {
    let profile = claude_profile();
    let (tasks, todos) = recommend_tasks(NEXT_TASK_JSON.as_bytes(), &profile)?;
    assert_eq!(tasks.len(), 2);
    assert_eq!(tasks[0].issue.path, "chores/issues/split-main.md");
    assert_eq!(tasks[0].selection_reason, "oldest priority issue");
    assert_eq!(tasks[0].model.model, "opus", "chores work is complex");
    assert_eq!(tasks[0].batch[0].path, "chores/issues/next.md");
    assert!(tasks[1].batch.is_empty());
    assert_eq!(tasks[1].model.model, "sonnet", "a docs typo is simple");
    assert_eq!(todos.len(), 1);
    assert_eq!(todos[0].line, 3);
    Ok(())
}

#[test]
fn malformed_next_task_output_is_an_error() {
    let profile = claude_profile();
    assert!(recommend_tasks(b"not json", &profile).is_err());
}

#[test]
fn issue_project_is_the_top_folder_except_for_root_issues() {
    assert_eq!(issue_project("issues/x.md"), None);
    assert_eq!(issue_project("genai/issues/x.md").as_deref(), Some("genai"));
}

fn repo_check() -> RepoCheck {
    RepoCheck {
        root: "/repo".to_string(),
        branch: "feature".to_string(),
        on_main: false,
        clean: true,
        dirty_files: Vec::new(),
        user_name: "jimhillr-agt".to_string(),
        user_email: "agt@jimhillr.com".to_string(),
        identity_ok: true,
        warnings: vec!["checkout is on branch \"feature\", not main".to_string()],
    }
}

#[test]
fn needs_login_report_tells_the_agent_how_to_sign_in() -> TestResult {
    let report = needs_login_report(claude_profile(), repo_check());
    assert_eq!(report.status, "needs_login");
    assert_eq!(report.capacity.pr_workers, 0);
    let text = render_text(&report);
    assert!(
        text.starts_with("status: needs_login | agent: claude"),
        "{text}"
    );
    assert!(text.contains("  warning: checkout is on branch \"feature\""));
    assert!(text.contains("next: run `chores creds login --label claude`"));
    assert!(text.contains("pr_workers=0, actor_workers=0"));
    assert!(!text.contains("forge_budget"));
    let json = serde_json::to_value(&report)?;
    assert_eq!(json["auth"]["authenticated"], false);
    Ok(())
}

#[test]
fn text_report_lists_inventory_and_tasks() -> TestResult {
    let profile = claude_profile();
    let (next_tasks, next_task_todos) = recommend_tasks(NEXT_TASK_JSON.as_bytes(), &profile)?;
    let mut report = needs_login_report(profile, repo_check());
    report.status = "ready".to_string();
    report.auth.authenticated = true;
    report.forge_budget = Some("github: 3 of 20 PRs today".to_string());
    report.conflicting_projects = vec!["cookbook".to_string(), "repo".to_string()];
    report.hot_files_in_flight = vec!["AGENTS.md (#12 x)".to_string()];
    report.open_pr_issues = vec!["genai/issues/a.md".to_string()];
    report.next_tasks = next_tasks;
    report.next_task_todos = next_task_todos;
    let text = render_text(&report);
    assert!(!text.contains("next: run"), "signed in, so no login hint");
    for want in [
        "forge_budget: github: 3 of 20 PRs today",
        "excluding projects: cookbook, repo",
        "hot files in flight: AGENTS.md (#12 x)",
        "skipping open-PR issues: genai/issues/a.md",
        "task 1: chores/issues/split-main.md [priority todo | dev] -> model=opus",
        "task 2: issues/fix-typo.md [normal todo | dev] -> model=sonnet",
    ] {
        assert!(text.contains(want), "missing {want:?} in:\n{text}");
    }
    Ok(())
}
