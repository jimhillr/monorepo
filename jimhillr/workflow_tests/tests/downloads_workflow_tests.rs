//! Tests for nightly-downloads.yml, standards/scripts/downloads.sh and the
//! game build tasks in standards/tasks/bevy-game.toml.

use std::fs;
use std::path::PathBuf;
use std::process::Command;
use workflow_tests::*;

fn load() -> (String, serde_yaml::Value) {
    let path = get_workflow_path("nightly-downloads.yml");
    let content = fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("Failed to read {}: {}", path.display(), e));
    let parsed = serde_yaml::from_str(&content)
        .unwrap_or_else(|e| panic!("Failed to parse {}: {}", path.display(), e));
    (content, parsed)
}

fn script(name: &str) -> PathBuf {
    get_repo_root().join("standards/scripts").join(name)
}

#[test]
fn test_runs_weekly_and_by_hand_not_on_pull_requests() {
    let (_, parsed) = load();
    assert_eq!(parsed["name"].as_str(), Some("Nightly downloads"));
    let cron = parsed["on"]["schedule"][0]["cron"]
        .as_str()
        .unwrap_or_default();
    assert_eq!(cron, "30 10 * * 0", "weekly Sunday 2:30 AM Pacific");
    assert!(parsed["on"].get("workflow_dispatch").is_some());
    assert!(
        parsed["on"].get("pull_request").is_none(),
        "macOS (10x billed) and Android builds stay off pull requests (decision 0009)"
    );
}

#[test]
fn test_only_the_publish_job_can_write_and_never_on_pull_requests() {
    let (_, parsed) = load();
    assert_eq!(parsed["permissions"]["contents"].as_str(), Some("read"));
    let jobs = parsed["jobs"]
        .as_mapping()
        .unwrap_or_else(|| panic!("workflow has no jobs"));
    for (name, job) in jobs {
        let name = name.as_str().unwrap_or_default();
        let write = job["permissions"]["contents"].as_str() == Some("write");
        assert_eq!(write, name == "publish", "only publish may write ({name})");
    }
    let publish = &parsed["jobs"]["publish"];
    let cond = publish["if"].as_str().unwrap_or_default();
    assert!(
        cond.contains("github.event_name != 'pull_request'") && cond.contains("refs/heads/main"),
        "publish runs only on main, never for a pull request: {cond}"
    );
}

#[test]
fn test_builds_after_ci_and_publishes_after_builds() {
    let (content, parsed) = load();
    let needs = |job: &str| -> Vec<String> {
        parsed["jobs"][job]["needs"]
            .as_sequence()
            .map(|s| {
                s.iter()
                    .filter_map(|v| v.as_str().map(String::from))
                    .collect()
            })
            .unwrap_or_default()
    };
    assert!(needs("build").contains(&"ci".to_string()));
    assert!(needs("publish").contains(&"build".to_string()));
    assert!(content.contains("mise run ci"));
    assert!(content.contains("mise run release:${{ matrix.platform }}"));
    assert!(content.contains("mise run --quiet //:downloads"));
    assert!(content.contains("downloads.sh publish"));
}

#[test]
fn test_macos_builds_on_a_standard_runner() {
    let (_, parsed) = load();
    let runs_on = parsed["jobs"]["build"]["runs-on"]
        .as_str()
        .unwrap_or_default();
    assert!(
        runs_on.contains("'macos-15'") && runs_on.contains("'ubuntu-24.04'"),
        "standard runners only (free on a public repo): {runs_on}"
    );
    let platforms = &parsed["jobs"]["build"]["strategy"]["matrix"]["platform"];
    assert_eq!(
        serde_yaml::to_string(platforms).unwrap_or_default().trim(),
        "- macos\n- android"
    );
}

#[test]
fn test_signing_secrets_are_not_passed_to_pull_requests() {
    let (content, _) = load();
    for secret in ["ANDROID_KEYSTORE_BASE64", "ANDROID_KEYSTORE_PASSWORD"] {
        let guarded = format!("github.event_name != 'pull_request' && secrets.{secret}");
        assert!(
            content.contains(&guarded),
            "{secret} must only reach non-PR builds"
        );
    }
}

/// SEC-009: the build runs dependencies' build code, so only the later
/// signing step, which builds nothing, holds the release key.
#[test]
fn test_the_release_key_is_not_set_while_building() {
    let (_, parsed) = load();
    let job = &parsed["jobs"]["build"];
    assert!(job.get("env").is_none());
    let steps = job["steps"].as_sequence().expect("steps");
    let find = |text: &str| {
        steps
            .iter()
            .position(|s| s["run"].as_str().is_some_and(|r| r.contains(text)))
            .unwrap_or_else(|| panic!("no step runs {text}"))
    };
    let (build, sign) = (find("mise run release:"), find("sign-android"));
    assert!(build < sign);
    for (i, step) in steps.iter().enumerate() {
        let text = serde_yaml::to_string(step).expect("step yaml");
        assert_eq!(text.contains("secrets."), i == sign, "{text}");
    }
}

/// Run `bevy-release.sh sign-android` in a folder holding one APK, with a
/// stub `apksigner` that logs its arguments, and `cargo` made to fail.
/// Returns whether it passed, its output, the stub's log and what it left
/// in the runner's temporary folder.
fn sign_android(case: &str, env: &[(&str, &str)]) -> (bool, String, String, usize) {
    use std::os::unix::fs::PermissionsExt;
    let dir = std::env::temp_dir().join(format!("sign-android-{}-{case}", std::process::id()));
    let tools = dir.join("sdk/build-tools/35.0.0");
    for d in [
        &tools,
        &dir.join("dist"),
        &dir.join("tmp"),
        &dir.join("bin"),
    ] {
        fs::create_dir_all(d).expect("make folder");
    }
    fs::write(dir.join("dist/game-android.apk"), "apk").expect("write apk");
    let log = dir.join("log");
    fs::write(&log, "").expect("write log");
    let stub = |path: &std::path::Path, body: &str| {
        fs::write(path, format!("#!/usr/bin/env bash\n{body}\n")).expect("write stub");
        fs::set_permissions(path, fs::Permissions::from_mode(0o755)).expect("chmod stub");
    };
    stub(
        &tools.join("apksigner"),
        &format!(
            "echo \"$*\" >>'{0}'\nif [ \"$1\" = sign ]; then echo \"key: $(cat \"$3\")\" >>'{0}'; fi",
            log.display()
        ),
    );
    stub(&dir.join("bin/cargo"), "echo cargo ran >&2; exit 1");
    let path = std::env::var("PATH").unwrap_or_default();
    let out = Command::new("bash")
        .arg(script("bevy-release.sh"))
        .arg("sign-android")
        .current_dir(&dir)
        .env_remove("ANDROID_KEYSTORE_BASE64")
        .env_remove("ANDROID_KEYSTORE_PASSWORD")
        .env("PATH", format!("{}:{path}", dir.join("bin").display()))
        .env("ANDROID_HOME", dir.join("sdk"))
        .env("RUNNER_TEMP", dir.join("tmp"))
        .envs(env.iter().copied())
        .output()
        .expect("run bevy-release.sh");
    let text =
        String::from_utf8_lossy(&out.stdout).into_owned() + &String::from_utf8_lossy(&out.stderr);
    let log = fs::read_to_string(&log).expect("read log");
    let left = fs::read_dir(dir.join("tmp")).expect("read tmp").count();
    fs::remove_dir_all(&dir).expect("remove folder");
    (out.status.success(), text, log, left)
}

#[test]
fn test_sign_android_signs_with_the_release_key_and_leaves_no_copy() {
    // "a2V5" is "key" in base64.
    let (ok, out, log, left) = sign_android(
        "release",
        &[
            ("ANDROID_KEYSTORE_BASE64", "a2V5"),
            ("ANDROID_KEYSTORE_PASSWORD", "hunter2"),
        ],
    );
    assert!(ok, "{out}");
    assert!(log.starts_with("sign --ks "), "{log}");
    assert!(
        log.contains("--ks-pass env:ANDROID_KEYSTORE_PASSWORD"),
        "{log}"
    );
    assert!(log.contains("key: key"), "{log}");
    assert!(log.contains("verify dist/game-android.apk"), "{log}");
    assert!(!log.contains("hunter2") && !out.contains("hunter2"));
    assert_eq!(left, 0, "the keystore must not stay on the runner");
}

#[test]
fn test_sign_android_without_a_key_keeps_the_debug_signature() {
    let (ok, out, log, _) = sign_android("debug", &[("ANDROID_KEYSTORE_BASE64", "")]);
    assert!(ok, "{out}");
    assert!(out.contains("keeps its new debug key"), "{out}");
    assert!(log.is_empty(), "{log}");
}

#[test]
fn test_sign_android_needs_the_password() {
    let (ok, out, log, _) = sign_android("nopass", &[("ANDROID_KEYSTORE_BASE64", "a2V5")]);
    assert!(!ok && log.is_empty(), "{out}");
    assert!(
        out.contains("ANDROID_KEYSTORE_PASSWORD is not set"),
        "{out}"
    );
}

#[test]
fn test_downloads_list_names_controlled_chaos() {
    let out = Command::new("bash")
        .arg(script("downloads.sh"))
        .arg("list")
        .current_dir(get_repo_root())
        .output()
        .unwrap_or_else(|e| panic!("run downloads.sh: {e}"));
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        stdout.contains(r#""project": "controlled_chaos""#)
            && stdout.contains(r#""tag": "controlled_chaos-nightly""#)
            && stdout.contains(r#""deploy_url": "https://controlled-chaos.jimhillr.com""#),
        "unexpected list: {stdout}"
    );
}

#[test]
fn test_publish_needs_a_tag_and_files() {
    let out = Command::new("bash")
        .arg(script("downloads.sh"))
        .arg("publish")
        .current_dir(get_repo_root())
        .output()
        .unwrap_or_else(|e| panic!("run downloads.sh: {e}"));
    assert!(!out.status.success(), "publish with no tag should fail");
}

#[test]
fn test_bevy_game_tasks_build_for_players() {
    let tasks = fs::read_to_string(get_repo_root().join("standards/tasks/bevy-game.toml"))
        .unwrap_or_else(|e| panic!("read bevy-game.toml: {e}"));
    for platform in ["web", "macos", "android"] {
        assert!(
            tasks.contains(&format!("[\"release:{platform}\"]"))
                && tasks.contains(&format!("bevy-release.sh\\\" {platform}")),
            "bevy-game.toml should have release:{platform}"
        );
    }
    assert!(
        tasks.contains("if [ ! -f wrangler.toml ]") && tasks.contains("free-tiers.sh"),
        "deploy should do nothing without a wrangler.toml and go through the free-tier guard"
    );
}

#[test]
fn test_bevy_release_rejects_unknown_platforms() {
    let out = Command::new("bash")
        .arg(script("bevy-release.sh"))
        .arg("windows")
        .current_dir(get_repo_root().join("controlled_chaos"))
        .output()
        .unwrap_or_else(|e| panic!("run bevy-release.sh: {e}"));
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("usage"));
}

/// Downloads live in R2 (standards decision 0047), so a publish without the
/// bucket or its token fails instead of quietly writing only a GitHub
/// Release, which goes dark once the repository is private.
#[test]
fn test_publish_needs_the_r2_bucket() {
    let (content, _) = load();
    assert!(content.contains("R2_BUCKET: jimhillr-artifacts"));
    let dir = std::env::temp_dir().join(format!("downloads-test-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir: {e}"));
    fs::write(dir.join("game-android.apk"), b"apk").unwrap_or_else(|e| panic!("write: {e}"));
    let out = Command::new("bash")
        .arg(script("downloads.sh"))
        .args(["publish", "game-nightly"])
        .arg(&dir)
        .env("GITHUB_SHA", "0123456789abcdef")
        .env_remove("R2_BUCKET")
        .env_remove("CLOUDFLARE_API_TOKEN")
        .current_dir(get_repo_root())
        .output()
        .unwrap_or_else(|e| panic!("run downloads.sh: {e}"));
    let _ = fs::remove_dir_all(&dir);
    assert!(!out.status.success(), "publish without R2 should fail");
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("R2_BUCKET"),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}
