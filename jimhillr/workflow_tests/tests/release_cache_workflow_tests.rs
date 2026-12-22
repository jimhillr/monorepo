//! Tests for the release cache in .github/workflows/mise-projects.yml: a
//! deploy from main keeps a project's release build, and a `reuse_release`
//! run (Bear Down's game day) starts from it when no commit since affects
//! the project (bear_down/docs/retros/2026-12-22-fast-guide-refresh.md step 2).

use serde_yaml::Value;
use std::fs;
use workflow_tests::*;

fn workflow(name: &str) -> Value {
    let text = fs::read_to_string(get_workflow_path(name)).expect("read the workflow");
    serde_yaml::from_str(&text).expect("parse the workflow")
}

fn steps() -> Vec<Value> {
    workflow("mise-projects.yml")["jobs"]["project"]["steps"]
        .as_sequence()
        .expect("the project job has steps")
        .clone()
}

fn index(steps: &[Value], name: &str) -> usize {
    steps
        .iter()
        .position(|step| step["name"].as_str() == Some(name))
        .unwrap_or_else(|| panic!("no step named {name:?}"))
}

fn condition(step: &Value) -> &str {
    step["if"].as_str().unwrap_or_default()
}

#[test]
fn test_reuse_is_off_unless_a_caller_asks() {
    let wf = workflow("mise-projects.yml");
    let input = &wf["on"]["workflow_call"]["inputs"]["reuse_release"];
    assert_eq!(input["type"].as_str(), Some("boolean"));
    assert_eq!(input["default"].as_bool(), Some(false));
}

#[test]
fn test_only_deploys_from_main_use_the_cache_and_never_a_rollback() {
    let steps = steps();
    let find = &steps[index(&steps, "Find the release cache")];
    let when = condition(find);
    assert!(when.contains("inputs.deploy"), "{when}");
    assert!(when.contains("inputs.ref == ''"), "{when}");
    assert!(when.contains("github.ref == 'refs/heads/main'"), "{when}");
    assert!(
        find["run"]
            .as_str()
            .unwrap_or_default()
            .contains("RELEASE_CACHE"),
        "a project opts in with RELEASE_CACHE in its mise.toml"
    );
}

#[test]
fn test_a_restored_release_is_used_only_when_nothing_since_affects_the_project() {
    let steps = steps();
    let restore = &steps[index(&steps, "Restore the last release")];
    assert!(condition(restore).contains("inputs.reuse_release"));
    assert!(
        restore["uses"]
            .as_str()
            .unwrap_or_default()
            .starts_with("actions/cache/restore@")
    );
    let check = &steps[index(&steps, "Check the restored release")];
    let run = check["run"].as_str().unwrap_or_default();
    assert!(
        run.contains("standards/scripts/affected.sh --files"),
        "the same affected rules as every other run: {run}"
    );
    assert!(run.contains("RELEASE_REUSED=1"), "{run}");
    assert!(
        run.contains("rm -rf \"$CACHED\""),
        "an outdated release must not reach the build: {run}"
    );

    let ci = &steps[index(&steps, "mise run ci")];
    assert!(
        condition(ci).contains("steps.reuse.outputs.hit != 'true'"),
        "ci is skipped only for a reused release"
    );
    assert!(index(&steps, "Check the restored release") < index(&steps, "mise run ci"));
}

#[test]
fn test_only_a_deploy_that_passed_its_cd_evals_is_saved() {
    let steps = steps();
    let save = index(&steps, "Save the release");
    assert!(save > index(&steps, "cd evals"));
    let when = condition(&steps[save]);
    assert!(
        when.contains("steps.cd-evals.outcome == 'success'"),
        "{when}"
    );
    assert!(when.contains("steps.release.outputs.path"), "{when}");
    assert!(
        steps[save]["uses"]
            .as_str()
            .unwrap_or_default()
            .starts_with("actions/cache/save@")
    );
}

#[test]
fn test_game_day_runs_reuse_unless_started_by_hand_to_build_whole() {
    let wf = workflow("bear-down-gameday.yml");
    assert_eq!(
        wf["jobs"]["redeploy"]["with"]["reuse_release"].as_str(),
        Some("${{ !inputs.whole }}")
    );
    let whole = &wf["on"]["workflow_dispatch"]["inputs"]["whole"];
    assert_eq!(whole["default"].as_bool(), Some(false));
}
