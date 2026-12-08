use std::path::PathBuf;
use std::process::Command;

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn genai_bin() -> &'static str {
    env!("CARGO_BIN_EXE_genai")
}

#[test]
fn agents_check_passes_for_committed_profiles() -> Result<(), Box<dyn std::error::Error>> {
    let out = Command::new(genai_bin())
        .args(["--root"])
        .arg(repo_root())
        .args(["agents", "--check", "--json"])
        .output()?;
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let parsed: serde_json::Value = serde_json::from_slice(&out.stdout)?;
    assert_eq!(parsed["ok"], true);
    let profiles = parsed["profiles"]
        .as_array()
        .ok_or("profiles must be array")?;
    assert!(profiles.iter().any(|p| p["id"] == "antigravity"));
    assert!(profiles.iter().any(|p| p["id"] == "claude"));
    Ok(())
}

#[test]
fn pace_cli_covers_behind_ahead_hold_and_stop() -> Result<(), Box<dyn std::error::Error>> {
    let run_pace = |extra: &[&str]| -> Result<serde_json::Value, Box<dyn std::error::Error>> {
        let mut args = vec!["pace"];
        args.extend_from_slice(extra);
        args.push("--json");
        let out = Command::new(genai_bin()).args(&args).output()?;
        assert!(
            out.status.success(),
            "stderr: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        Ok(serde_json::from_slice(&out.stdout)?)
    };

    let behind = run_pace(&["--u7", "0.20", "--days-to-reset", "5.0", "--working", "0"])?;
    assert_eq!(behind["status"], "BEHIND");
    assert_eq!(behind["w_star"], 13);
    assert_eq!(behind["pr_workers"], 5);
    assert_eq!(behind["actor_workers"], 3);

    let ahead = run_pace(&["--u7", "0.50", "--days-to-reset", "5.0"])?;
    assert_eq!(ahead["status"], "AHEAD");
    assert_eq!(ahead["total_to_start"], 0);

    let hold = run_pace(&["--u7", "0.20", "--days-to-reset", "5.0", "--u5", "0.90"])?;
    assert_eq!(hold["status"], "HOLD_5H");

    let stop = run_pace(&["--u7", "0.20", "--days-to-reset", "5.0", "--overage"])?;
    assert_eq!(stop["status"], "STOP");
    Ok(())
}

#[test]
fn bootstrap_offline_recommends_vendor_models_for_next_tasks()
-> Result<(), Box<dyn std::error::Error>> {
    let out = Command::new(genai_bin())
        .args(["--root"])
        .arg(repo_root())
        .args([
            "bootstrap",
            "--agent",
            "claude",
            "--u7",
            "0.20",
            "--days-to-reset",
            "5.0",
            "--working",
            "0",
            "--offline",
            "--json",
        ])
        .output()?;
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let parsed: serde_json::Value = serde_json::from_slice(&out.stdout)?;
    assert_eq!(parsed["status"], "offline");
    assert_eq!(parsed["agent"]["id"], "claude");
    assert_eq!(parsed["capacity"]["mode"], "six_day_pacing");
    assert_eq!(parsed["capacity"]["pr_workers"], 5);
    assert_eq!(parsed["capacity"]["actor_workers"], 3);
    let tasks = parsed["next_tasks"]
        .as_array()
        .ok_or("next_tasks must be array")?;
    for task in tasks {
        let model = task["model"]["model"].as_str().unwrap_or_default();
        assert!(
            model == "opus" || model == "sonnet",
            "unexpected model {model}"
        );
    }
    Ok(())
}
