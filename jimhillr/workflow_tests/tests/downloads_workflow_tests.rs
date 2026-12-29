//! Tests for nightly-downloads.yml, standards/scripts/downloads.sh and the
//! game build tasks in standards/tasks/bevy-game.toml.

use std::fs;
use std::path::PathBuf;
use std::process::Command;
use workflow_tests::*;

const PLATFORMS: [&str; 2] = ["android", "macos"];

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
        let publishes = name.starts_with("publish-");
        assert_eq!(write, publishes, "only publish jobs may write ({name})");
    }
    for platform in PLATFORMS {
        let publish = &parsed["jobs"][format!("publish-{platform}")];
        let cond = publish["if"].as_str().unwrap_or_default();
        assert!(
            cond.contains("github.event_name != 'pull_request'")
                && cond.contains("refs/heads/main"),
            "publish runs only on main, never for a pull request: {cond}"
        );
    }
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
    // A publish needs its own platform's build only: GitHub drops a macOS job
    // it finds no runner for, and Android's downloads must go up without it.
    for platform in PLATFORMS {
        assert_eq!(needs(platform), ["plan", "ci"]);
        assert_eq!(needs(&format!("publish-{platform}")), ["plan", platform]);
    }
    assert!(content.contains("mise run ci"));
    assert!(content.contains("mise run release:${{ matrix.platform }}"));
    assert!(content.contains("mise run --quiet //:downloads"));
    assert!(content.contains("downloads.sh publish"));
}

#[test]
fn test_macos_builds_on_a_standard_runner() {
    let (_, parsed) = load();
    let jobs = &parsed["jobs"];
    for (platform, runner) in [("android", "ubuntu-24.04"), ("macos", "macos-15")] {
        assert_eq!(
            jobs[platform]["runs-on"].as_str(),
            Some(runner),
            "standard runners only (free on a public repo)"
        );
        for job in [platform.to_string(), format!("publish-{platform}")] {
            let matrix = &jobs[job.as_str()]["strategy"]["matrix"]["platform"];
            assert_eq!(matrix.as_sequence().map(Vec::len), Some(1), "{job}");
            assert_eq!(matrix[0].as_str(), Some(platform), "{job}");
        }
    }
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
    let job = &parsed["jobs"]["android"];
    assert_eq!(job["steps"], parsed["jobs"]["macos"]["steps"]);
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

#[test]
fn test_each_platform_publishes_its_own_build_or_says_it_is_missing() {
    let (_, parsed) = load();
    let jobs = &parsed["jobs"];
    for platform in PLATFORMS {
        let publish = &jobs[format!("publish-{platform}")];
        let cond = publish["if"].as_str().unwrap_or_default();
        assert!(
            cond.contains("!cancelled()")
                && cond.contains(&format!("needs.{platform}.result != 'skipped'")),
            "one game's failed build must not stop the others, a failed ci must: {cond}"
        );
        // Both rewrite one manifest.json, so they never run together.
        let queue = &publish["concurrency"];
        assert_eq!(
            queue["group"].as_str(),
            Some("publish-${{ matrix.game.tag }}")
        );
        assert_eq!(queue["cancel-in-progress"].as_bool(), Some(false));
        assert_eq!(publish["steps"], jobs["publish-android"]["steps"]);
    }
    let steps = jobs["publish-android"]["steps"]
        .as_sequence()
        .expect("steps");
    let pattern = steps
        .iter()
        .find_map(|s| s["with"]["pattern"].as_str())
        .expect("a download step");
    assert_eq!(pattern, "${{ matrix.game.slug }}-${{ matrix.platform }}");
    let check = steps.last().expect("a last step");
    assert_eq!(check["if"].as_str(), Some("${{ !cancelled() }}"));
    let run = check["run"].as_str().expect("run");
    let check = |platform: &str| {
        let dir = temp_dir(&format!("missing-{platform}"));
        fs::write(dir.join("game-android.apk"), "build").expect("write build");
        let out = Command::new("bash")
            .args(["-e", "-c", run])
            .env("DIR", &dir)
            .env("PLATFORM", platform)
            .output()
            .expect("run the check");
        fs::remove_dir_all(&dir).expect("remove folder");
        (
            out.status.success(),
            String::from_utf8_lossy(&out.stdout).into_owned(),
        )
    };
    assert!(check("android").0);
    let (ok, out) = check("macos");
    assert!(!ok && out.contains("no macos build"), "{out}");
}

fn temp_dir(case: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("downloads-{}-{case}", std::process::id()));
    fs::create_dir_all(&dir).expect("make folder");
    dir
}

/// A stand-in for `wrangler r2 object get|put KEY --file F` over the folder
/// `$STORE`, which answers a missing key as wrangler 4 does.
const WRANGLER: &str = r#"#!/usr/bin/env bash
[ -z "${R2_DOWN:-}" ] || { echo "fetch failed" >&2; exit 1; }
verb=$3 at="$STORE/$4"
if [ "$verb" = put ]; then mkdir -p "$(dirname "$at")"; cp "$6" "$at"; exit; fi
[ -f "$at" ] || { echo "The specified key does not exist." >&2; exit 1; }
cp "$at" "$6"
"#;

/// Publish `files` as `game-nightly` from the commit "new" over the manifest `old`.
/// Returns whether it passed, its output and the manifest after it.
fn publish(
    case: &str,
    files: &[&str],
    old: Option<&str>,
    env: &[(&str, &str)],
) -> (bool, String, serde_yaml::Value) {
    use std::os::unix::fs::PermissionsExt;
    let dir = temp_dir(case);
    let manifest = dir.join("store/bucket/game-nightly/manifest.json");
    for d in [
        &dir.join("bin"),
        &dir.join("in"),
        &manifest.parent().expect("parent").to_path_buf(),
    ] {
        fs::create_dir_all(d).expect("make folder");
    }
    let wrangler = dir.join("bin/wrangler");
    fs::write(&wrangler, WRANGLER).expect("write stub");
    fs::set_permissions(&wrangler, fs::Permissions::from_mode(0o755)).expect("chmod stub");
    for f in files {
        fs::write(dir.join("in").join(f), "build").expect("write build");
    }
    if let Some(old) = old {
        fs::write(&manifest, old).expect("write manifest");
    }
    let path = std::env::var("PATH").unwrap_or_default();
    let out = Command::new("bash")
        .arg(script("downloads.sh"))
        .args(["publish", "game-nightly"])
        .arg(dir.join("in"))
        .arg("game")
        .current_dir(get_repo_root())
        .env("PATH", format!("{}:{path}", dir.join("bin").display()))
        .env("STORE", dir.join("store"))
        .env("GITHUB_SHA", "new")
        .env("R2_BUCKET", "bucket")
        .env("CLOUDFLARE_API_TOKEN", "x")
        .env("CLOUDFLARE_ACCOUNT_ID", "x")
        .env("DOWNLOADS_GITHUB_MIRROR", "0")
        .env_remove("GITHUB_STEP_SUMMARY")
        .envs(env.iter().copied())
        .output()
        .expect("run downloads.sh");
    let text =
        String::from_utf8_lossy(&out.stdout).into_owned() + &String::from_utf8_lossy(&out.stderr);
    // JSON is YAML, so the crate's YAML parser reads the manifest.
    let after = fs::read_to_string(&manifest).unwrap_or_default();
    fs::remove_dir_all(&dir).expect("remove folder");
    let after = serde_yaml::from_str(&after).expect("parse manifest");
    (out.status.success(), text, after)
}

/// A manifest of both platforms built from "old", `days` days ago.
fn old_manifest(days: u32) -> (String, String) {
    let out = Command::new("jq")
        .args([
            "-nr",
            "--argjson",
            "d",
            &days.to_string(),
            "now - $d * 86400 | todate",
        ])
        .output()
        .expect("run jq");
    let date = String::from_utf8_lossy(&out.stdout).trim().to_string();
    let build = format!(r#"{{"commit": "old", "updated_at": "{date}"}}"#);
    let text = format!(
        r#"{{"commit": "old", "updated_at": "{date}", "files": ["game-android.apk", "game-macos.zip"],
            "builds": {{"game-android.apk": {build}, "game-macos.zip": {build}}}}}"#
    );
    (text, date)
}

fn names(manifest: &serde_yaml::Value) -> Vec<&str> {
    manifest["files"]
        .as_sequence()
        .map(|s| s.iter().filter_map(|v| v.as_str()).collect())
        .unwrap_or_default()
}

#[test]
fn test_first_publish_lists_only_what_was_built() {
    let (ok, out, m) = publish("first", &["game-android.apk"], None, &[]);
    assert!(ok, "{out}");
    assert_eq!(names(&m), ["game-android.apk"]);
    assert_eq!(m["project"].as_str(), Some("game"));
    assert_eq!(m["tag"].as_str(), Some("game-nightly"));
    assert_eq!(m["commit"].as_str(), Some("new"));
    assert_eq!(
        m["updated_at"],
        m["builds"]["game-android.apk"]["updated_at"]
    );
}

#[test]
fn test_a_partial_publish_keeps_the_other_file_and_its_date() {
    let (old, date) = old_manifest(7);
    let (ok, out, m) = publish("partial", &["game-android.apk"], Some(&old), &[]);
    assert!(ok, "{out}");
    assert_eq!(names(&m), ["game-android.apk", "game-macos.zip"]);
    let builds = &m["builds"];
    assert_eq!(builds["game-macos.zip"]["commit"].as_str(), Some("old"));
    assert_eq!(
        builds["game-macos.zip"]["updated_at"].as_str(),
        Some(date.as_str())
    );
    assert_eq!(builds["game-android.apk"]["commit"].as_str(), Some("new"));
    assert_ne!(
        builds["game-android.apk"]["updated_at"].as_str(),
        Some(date.as_str())
    );
    // The freshness eval reads the top date: the oldest build's.
    assert_eq!(m["commit"].as_str(), Some("old"));
    assert_eq!(m["updated_at"].as_str(), Some(date.as_str()));
}

#[test]
fn test_a_full_publish_replaces_every_entry() {
    let (old, date) = old_manifest(7);
    let files = ["game-android.apk", "game-macos.zip"];
    let (ok, out, m) = publish("full", &files, Some(&old), &[]);
    assert!(ok, "{out}");
    assert_eq!(names(&m), files);
    assert_eq!(m["commit"].as_str(), Some("new"));
    assert_ne!(m["updated_at"].as_str(), Some(date.as_str()));
}

#[test]
fn test_a_file_r2_has_deleted_leaves_the_manifest() {
    let (old, _) = old_manifest(31);
    let (ok, out, m) = publish("expired", &["game-android.apk"], Some(&old), &[]);
    assert!(ok, "{out}");
    assert_eq!(names(&m), ["game-android.apk"]);
    assert_eq!(m["commit"].as_str(), Some("new"));
}

#[test]
fn test_an_unreadable_manifest_stops_the_publish() {
    let (old, _) = old_manifest(7);
    let files = ["game-android.apk"];
    let (ok, out, m) = publish("down", &files, Some(&old), &[("R2_DOWN", "1")]);
    assert!(!ok && out.contains("could not read"), "{out}");
    assert_eq!(names(&m), ["game-android.apk", "game-macos.zip"]);
}
