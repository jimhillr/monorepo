//! Tests for .github/workflows/bear-down-record.yml, which appends every
//! build the live Bear Down site publishes to the bear-down-record data
//! branch (BEAR-016).

use serde_yaml::Value;
use std::fs;
use workflow_tests::*;

fn workflow() -> Value {
    let text = fs::read_to_string(get_workflow_path("bear-down-record.yml"))
        .expect("read bear-down-record.yml");
    serde_yaml::from_str(&text).expect("parse bear-down-record.yml")
}

#[test]
fn test_it_runs_after_every_workflow_that_deploys_bear_down() {
    let wf = workflow();
    let after: Vec<&str> = wf["on"]["workflow_run"]["workflows"]
        .as_sequence()
        .expect("workflow_run workflows")
        .iter()
        .filter_map(Value::as_str)
        .collect();
    for name in ["Push Main CI/CD", "Nightly CD", "Bear Down game day"] {
        assert!(after.contains(&name), "it should run after {name}");
    }
}

#[test]
fn test_only_its_job_writes_and_only_to_the_data_branch() {
    let wf = workflow();
    assert_eq!(wf["permissions"]["contents"].as_str(), Some("read"));
    let job = &wf["jobs"]["record"];
    assert_eq!(job["permissions"]["contents"].as_str(), Some("write"));
    let run = job["steps"]
        .as_sequence()
        .expect("steps")
        .iter()
        .filter_map(|step| step["run"].as_str())
        .collect::<Vec<_>>()
        .join("\n");
    assert!(run.contains("push --quiet origin HEAD:refs/heads/bear-down-record"));
    for push in run.lines().filter(|line| line.contains(" push ")) {
        assert!(
            !push.contains("--force") && !push.contains(" -f") && !push.contains("+HEAD"),
            "never forced: {push}"
        );
    }
    assert!(!run.contains("refs/heads/main"), "main is never written");
    assert_eq!(
        job["steps"][2]["env"]["BRANCH"].as_str(),
        Some("bear-down-record")
    );
    assert!(
        run.contains("bear_down_cli -- record append --site \"$SITE\""),
        "the record is read from the live site by the CLI, not an inline script: {run}"
    );
}

#[test]
fn test_runs_queue_and_never_cancel_each_other() {
    let wf = workflow();
    assert_eq!(
        wf["concurrency"]["group"].as_str(),
        Some("bear-down-record")
    );
    assert_eq!(
        wf["concurrency"]["cancel-in-progress"].as_bool(),
        Some(false)
    );
}
