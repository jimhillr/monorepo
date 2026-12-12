use std::fs;
use workflow_tests::*;

fn workflow() -> (String, serde_yaml::Value) {
    let content = fs::read_to_string(get_workflow_path("all-prune-actions-storage.yml"))
        .expect("Failed to read all-prune-actions-storage.yml");
    let parsed = serde_yaml::from_str(&content).expect("Failed to parse workflow YAML");
    (content, parsed)
}

#[test]
fn test_runs_daily_before_the_free_tier_check() {
    let (_, yaml) = workflow();
    let cron = yaml["on"]["schedule"][0]["cron"]
        .as_str()
        .expect("must run on a schedule");
    assert_eq!(cron, "30 6 * * *", "must run before the 07:00 usage check");
}

#[test]
fn test_a_manual_run_is_a_dry_run_by_default() {
    let (content, yaml) = workflow();
    let input = &yaml["on"]["workflow_dispatch"]["inputs"]["dry_run"];
    assert_eq!(input["default"], serde_yaml::Value::Bool(true));
    assert!(content.contains("DRY_RUN: ${{ inputs.dry_run == true }}"));
    assert_eq!(
        content.matches(r#"[ "$DRY_RUN" = "true" ] && {"#).count(),
        2,
        "both delete loops must skip deleting on a dry run"
    );
}

#[test]
fn test_permissions_are_actions_write_only() {
    let (_, yaml) = workflow();
    let perms = yaml["permissions"]
        .as_mapping()
        .expect("permissions must be set");
    assert_eq!(perms.len(), 1, "Only the actions permission is expected");
    assert_eq!(yaml["permissions"]["actions"], "write");
    for (_, job) in yaml["jobs"].as_mapping().expect("jobs must be a mapping") {
        assert!(
            job.get("permissions").is_none(),
            "Jobs must not widen the workflow permissions"
        );
    }
}

#[test]
fn test_deletes_only_caches_and_artifacts() {
    let (content, _) = workflow();
    let deletes: Vec<&str> = content
        .lines()
        .filter(|l| l.contains("-X DELETE"))
        .collect();
    assert_eq!(deletes.len(), 2);
    assert!(deletes[0].contains("actions/caches/$id"));
    assert!(deletes[1].contains("actions/artifacts/$id"));
    assert!(
        !content.contains("--all"),
        "Must never delete every cache in the repo"
    );
}

#[test]
fn test_compares_caches_only_within_a_ref() {
    let (content, _) = workflow();
    assert!(
        content.contains("group_by([.ref, family])"),
        "a cache is superseded only by a newer one of the same ref and family"
    );
    assert!(content.contains(r#"startswith("v0-rust-")"#));
}

#[test]
fn test_does_not_check_out_code() {
    let (content, _) = workflow();
    assert!(
        !content.contains("actions/checkout"),
        "The job needs no code, so it must not check any out"
    );
}

#[test]
fn test_values_reach_the_script_through_env() {
    let (content, _) = workflow();
    let run_start = content.find("run: |").expect("run step missing");
    assert!(
        !content[run_start..].contains("${{"),
        "Values must reach the script through env, not inline expressions"
    );
}
