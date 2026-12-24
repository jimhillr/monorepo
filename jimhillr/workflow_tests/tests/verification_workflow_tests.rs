//! Tests for weekly-verification.yml: every Kani proof, weekly (FV-006,
//! standards/docs/formal-verification.md).

use std::fs;
use workflow_tests::*;

fn load() -> (String, serde_yaml::Value) {
    let path = get_workflow_path("weekly-verification.yml");
    let content = fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("Failed to read {}: {}", path.display(), e));
    let parsed = serde_yaml::from_str(&content)
        .unwrap_or_else(|e| panic!("Failed to parse {}: {}", path.display(), e));
    (content, parsed)
}

#[test]
fn test_runs_weekly_by_hand_and_when_a_proof_changes() {
    let (_, parsed) = load();
    let on = &parsed["on"];
    assert!(!on["schedule"].is_null(), "should run on a schedule");
    assert!(on.get("workflow_dispatch").is_some(), "should run by hand");
    assert_eq!(
        on["push"]["paths"], on["pull_request"]["paths"],
        "what a pull request proves, main proves again when it lands"
    );
    let paths = on["push"]["paths"]
        .as_sequence()
        .cloned()
        .unwrap_or_default();
    for path in ["**/src/verification.rs", "**/docs/verification.toml"] {
        assert!(paths.iter().any(|p| p.as_str() == Some(path)), "{path}");
    }
}

#[test]
fn test_proves_with_the_pinned_kani_and_only_reads() {
    let (content, parsed) = load();
    let setup = content.find("chores verify setup");
    let run = content.find("chores verify run --summary");
    assert!(
        matches!((setup, run), (Some(s), Some(r)) if s < r),
        "installs the pinned Kani, then proves"
    );
    assert!(
        !content.contains("continue-on-error"),
        "a failed proof must turn the run, and pane's light, red"
    );
    let permissions = parsed["permissions"]
        .as_mapping()
        .cloned()
        .unwrap_or_default();
    assert_eq!(permissions.len(), 1);
    assert_eq!(parsed["permissions"]["contents"].as_str(), Some("read"));
    assert!(!content.contains("{{ secrets."), "it needs no secret");
}
