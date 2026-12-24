//! Runs the `pane_snapshot` binary over the fixture repo: its flags, the
//! optional eval results and sweep report, and how it fails on bad input.

use std::fs;
use std::process::Command;

use pane_model::Snapshot;
use pane_model::system_map::page::MapPage;

mod common;
use common::FixtureRepo;

type TestResult = Result<(), Box<dyn std::error::Error>>;

#[test]
fn binary_writes_a_readable_snapshot() -> TestResult {
    let repo_dir = FixtureRepo::new("binary")?;
    let out = repo_dir.0.join("out/data/snapshot.json");
    let status = Command::new(env!("CARGO_BIN_EXE_pane_snapshot"))
        .arg("--repo")
        .arg(&repo_dir.0)
        .arg("--out")
        .arg(&out)
        .args(["--commit", "deadbeef"])
        .status()?;
    assert!(status.success());
    let s = Snapshot::from_json(&fs::read_to_string(&out)?)?;
    assert_eq!(s.commit, "deadbeef");
    assert_eq!(s.projects.len(), 3);
    assert_eq!(s.taken_at.len(), 20, "defaults to now as RFC 3339");
    let map = fs::read_to_string(repo_dir.0.join("out/data/system-map.json"))?;
    let map: MapPage = serde_json::from_str(&map)?;
    assert_eq!(map.commit, "deadbeef");
    assert_eq!(map.levels[0].boxes.len(), 3, "opens on the three planes");
    Ok(())
}

#[test]
fn binary_rejects_unknown_arguments() -> TestResult {
    let status = Command::new(env!("CARGO_BIN_EXE_pane_snapshot"))
        .arg("--nope")
        .status()?;
    assert!(!status.success());
    Ok(())
}

#[test]
fn binary_reads_eval_results_and_the_sweep_report() -> TestResult {
    let repo_dir = FixtureRepo::new("binary_inputs")?;
    let evals = repo_dir.0.join("evals-results");
    fs::create_dir_all(evals.join("results/pane"))?;
    fs::write(
        evals.join("verdicts.json"),
        r#"{"generated_at":"2026-12-08T04:00:00Z","projects":[{"project":"app","musts":0,"musts_in_production":0,
          "coverage":{"requirements":1,"met":1,"percent":100.0,"musts_met":0,"musts_percent":0.0,"warning":false},
          "requirements":[{"requirement":"APP-001","title":"Works","priority":"should","verdict":"met"}]}]}"#,
    )?;
    fs::write(
        evals.join("results/pane/2026-12.jsonl"),
        r#"{"project":"app","requirement":"APP-001","eval":"works","stage":"ci","kind":"cargo","commit":"abc","status":"pass","evidence":"https://e/1","at":"2026-12-08T01:00:00Z","by":"ci"}"#,
    )?;
    let sweep = repo_dir.0.join("report.json");
    fs::write(&sweep, r#"{"today":"2026-12-07","rows":[]}"#)?;
    let out = repo_dir.0.join("snapshot.json");
    let status = Command::new(env!("CARGO_BIN_EXE_pane_snapshot"))
        .arg("--repo")
        .arg(&repo_dir.0)
        .arg("--out")
        .arg(&out)
        .args(["--commit", "deadbeef", "--taken-at", "2026-12-09T00:00:00Z"])
        .arg("--evals")
        .arg(&evals)
        .arg("--resources")
        .arg(&sweep)
        .status()?;
    assert!(status.success());
    let s = Snapshot::from_json(&fs::read_to_string(&out)?)?;
    assert_eq!(s.taken_at, "2026-12-09T00:00:00Z");
    let reqs = s.requirements.ok_or("no requirements in the snapshot")?;
    assert_eq!(reqs.projects[0].requirements[0].evals[0].runs.len(), 1);
    assert_eq!(
        s.resources.live.map(|l| l.date).as_deref(),
        Some("2026-12-07")
    );
    Ok(())
}

#[test]
fn binary_keeps_requirements_grey_without_verdicts() -> TestResult {
    let repo_dir = FixtureRepo::new("binary_grey")?;
    let evals = repo_dir.0.join("empty-evals");
    fs::create_dir_all(&evals)?;
    let out = repo_dir.0.join("snapshot.json");
    let output = Command::new(env!("CARGO_BIN_EXE_pane_snapshot"))
        .arg("--repo")
        .arg(&repo_dir.0)
        .arg("--out")
        .arg(&out)
        .args(["--commit", "deadbeef"])
        .arg("--evals")
        .arg(&evals)
        .output()?;
    assert!(output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("Requirements stays grey"));
    let s = Snapshot::from_json(&fs::read_to_string(&out)?)?;
    assert!(s.requirements.is_none());
    Ok(())
}

#[test]
fn binary_fails_on_an_unreadable_sweep_report() -> TestResult {
    let repo_dir = FixtureRepo::new("binary_bad_sweep")?;
    let sweep = repo_dir.0.join("report.json");
    fs::write(&sweep, "{not json")?;
    let output = Command::new(env!("CARGO_BIN_EXE_pane_snapshot"))
        .arg("--repo")
        .arg(&repo_dir.0)
        .arg("--out")
        .arg(repo_dir.0.join("snapshot.json"))
        .args(["--commit", "deadbeef"])
        .arg("--resources")
        .arg(&sweep)
        .output()?;
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("report.json"));
    assert!(
        !repo_dir.0.join("snapshot.json").exists(),
        "no snapshot from bad input"
    );
    Ok(())
}
