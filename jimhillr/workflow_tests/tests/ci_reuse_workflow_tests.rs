//! Tests for reusing a pull request's own passed projects
//! (standards/docs/mise.md): pull-request-ci.yml, push-main.yml and
//! mise-projects.yml. The decision itself is tested in chores
//! (`ci_passes`, `ci_reuse`, `main_deploy`).

use std::fs;
use std::process::Command;
use workflow_tests::*;

const PROJECTS: &str = "./.github/workflows/mise-projects.yml";

fn load(name: &str) -> serde_yaml::Value {
    let path = get_workflow_path(name);
    let content = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{name}: {e}"));
    serde_yaml::from_str(&content).unwrap_or_else(|e| panic!("{name}: {e}"))
}

/// GitHub refuses to start a run whose called workflow asks for a
/// permission the caller didn't grant, which would stop every deploy.
#[test]
fn test_every_caller_grants_what_the_plan_job_asks_for() {
    let called = load("mise-projects.yml");
    let asked = called["jobs"]["plan"]["permissions"]
        .as_mapping()
        .unwrap_or_else(|| panic!("the plan job should declare its permissions"));
    assert_eq!(asked["actions"].as_str(), Some("read"));
    assert_eq!(
        called["permissions"]["contents"].as_str(),
        Some("read"),
        "the project jobs run with contents: read alone"
    );
    let mut callers = 0;
    let dir = get_repo_root().join(".github/workflows");
    for entry in fs::read_dir(&dir).unwrap_or_else(|e| panic!("{e}")) {
        let path = entry.unwrap_or_else(|e| panic!("{e}")).path();
        if path.extension().and_then(|e| e.to_str()) != Some("yml") {
            continue;
        }
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        let parsed = load(name);
        let Some(jobs) = parsed["jobs"].as_mapping() else {
            continue;
        };
        for job in jobs
            .values()
            .filter(|j| j["uses"].as_str() == Some(PROJECTS))
        {
            callers += 1;
            for (scope, level) in asked {
                let scope = scope.as_str().unwrap_or_default();
                assert_eq!(
                    &job["permissions"][scope], level,
                    "{name} must grant {scope}"
                );
            }
        }
    }
    assert!(callers >= 6, "found only {callers} callers");
}

#[test]
fn test_only_pull_requests_reuse_and_a_failed_lookup_runs_everything() {
    let pr = load("pull-request-ci.yml");
    assert_eq!(
        pr["jobs"]["ci"]["with"]["reuse_passes"].as_str(),
        Some("${{ github.event_name == 'pull_request' }}")
    );
    for (name, job) in [
        ("push-main.yml", "ci-cd"),
        ("nightly-ci.yml", "ci"),
        ("weekly-cd.yml", "cd"),
    ] {
        let with = &load(name)["jobs"][job]["with"];
        assert!(with["reuse_passes"].is_null(), "{name} never reuses here");
    }
    let plan = &load("mise-projects.yml")["jobs"]["plan"];
    let steps = plan["steps"].as_sequence().cloned().unwrap_or_default();
    let reuse = steps
        .iter()
        .find(|s| s["id"].as_str() == Some("reuse"))
        .unwrap_or_else(|| panic!("no reuse step"));
    assert_eq!(reuse["continue-on-error"].as_bool(), Some(true));
    assert_eq!(
        plan["outputs"]["projects"].as_str(),
        Some(
            "${{ steps.urls.outputs.projects || steps.reuse.outputs.projects || steps.affected.outputs.projects }}"
        ),
        "without an answer every affected project runs"
    );
}

/// Runs `CI result`'s script: (affected, ran, reused) and whether it passes.
fn ci_result(result: &str, affected: &str, projects: &str, reused: &str) -> bool {
    let pr = load("pull-request-ci.yml");
    let run = pr["jobs"]["ci-result"]["steps"][0]["run"]
        .as_str()
        .unwrap_or_else(|| panic!("CI result has no script"))
        .to_string();
    Command::new("bash")
        .args(["-e", "-c", &run])
        .env("RESULT", result)
        .env("CHECKS", "success")
        .env("AFFECTED", affected)
        .env("PROJECTS", projects)
        .env("REUSED", reused)
        .output()
        .unwrap_or_else(|e| panic!("bash: {e}"))
        .status
        .success()
}

#[test]
fn test_ci_result_fails_a_project_neither_run_nor_reused() {
    let all = r#"["a","b"]"#;
    assert!(ci_result("success", all, all, "[]"));
    assert!(ci_result("success", all, r#"["a"]"#, r#"["b"]"#));
    assert!(ci_result("success", all, "[]", all));
    assert!(ci_result("success", "[]", "[]", "[]"), "a docs-only change");
    assert!(!ci_result("success", all, r#"["a"]"#, "[]"));
    assert!(!ci_result("failure", all, all, "[]"));
    assert!(!ci_result("failure", all, "[]", all));
    assert!(!ci_result("skipped", all, all, "[]"));
    // The plan job said nothing.
    assert!(!ci_result("success", "", "", ""));
    assert!(!ci_result("success", all, "", "[]"));
}

/// The gate moves a landed PR's branch onto main before the deploy starts,
/// so its head no longer has the checks (forge decision 0018).
#[test]
fn test_main_finds_the_passes_by_the_prs_branch() {
    let push = load("push-main.yml");
    let decide = &push["jobs"]["decide"];
    assert_eq!(decide["permissions"]["actions"].as_str(), Some("read"));
    let steps = serde_yaml::to_string(&decide["steps"]).unwrap_or_default();
    assert!(steps.contains(".head.ref") && !steps.contains(".head.sha "));
    assert!(steps.contains("main-deploy") && steps.contains("--runs"));
}
