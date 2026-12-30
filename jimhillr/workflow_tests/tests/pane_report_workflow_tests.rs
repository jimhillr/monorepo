//! The Threats: Dependabot light in pane-report.yml, run as the workflow
//! runs it, with a stub `gh` in place of GitHub.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::Command;
use workflow_tests::*;

/// Answers the three calls the light makes: the workflow list, its runs, and
/// a lockfile at a ref (`<ref>/<path>` in the test's folder; a missing one
/// is a 404, and one named `broken` a server error).
const GH: &str = r#"#!/bin/bash
case "$*" in
  *actions/workflows\?*) echo 7 ;;
  *actions/workflows/7/runs*) cat runs.jsonl ;;
  *contents/*)
    path=${2#*contents/}; file=${path%%\?ref=*}; ref=${path##*\?ref=}
    if [ -e "$ref/broken" ]; then echo 'gh: Server Error (HTTP 502)' >&2; exit 1; fi
    if [ -f "$ref/$file" ]; then cat "$ref/$file"
    else echo 'gh: Not Found (HTTP 404)' >&2; exit 1; fi ;;
  *) exit 9 ;;
esac
"#;

fn cargo_lock(rsa: &[&str]) -> String {
    let mut text = "version = 4\n".to_string();
    for version in rsa {
        text += &format!("\n[[package]]\nname = \"rsa\"\nversion = \"{version}\"\n");
    }
    text
}

fn npm_lock(tar: &str) -> String {
    format!(r#"{{"packages":{{"":{{}},"node_modules/a/node_modules/tar":{{"version":"{tar}"}}}}}}"#)
}

/// What the light reports for `runs` (title, conclusion), all tried at the
/// commit `old`, with these lockfiles (path from the test's folder, text).
fn light(runs: &[(&str, &str)], files: &[(&str, String)]) -> String {
    let workflow = fs::read_to_string(get_workflow_path("pane-report.yml"))
        .expect("Failed to read pane-report.yml");
    let yaml: serde_yaml::Value =
        serde_yaml::from_str(&workflow).expect("Failed to parse workflow YAML");
    let script = yaml["jobs"]["report"]["steps"][0]["run"]
        .as_str()
        .expect("the report step must have a script");
    let start = script.find("# lock_at FILE REF").expect("lock_at is there");
    let end = script
        .find("echo \"| Workflow | Result |")
        .expect("the summary's heading follows the Dependabot light");

    let dir = std::env::temp_dir().join(format!(
        "pane-report-{}-{:?}",
        std::process::id(),
        std::thread::current().id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("Failed to make a temp folder");
    let write = |path: &Path, text: &str| {
        fs::create_dir_all(path.parent().expect("a parent folder")).expect("Failed to make it");
        fs::write(path, text).expect("Failed to write a file");
    };
    for (path, text) in files {
        write(&dir.join(path), text);
    }
    let lines: String = runs
        .iter()
        .enumerate()
        .map(|(n, (title, conclusion))| {
            format!(
                r#"{{"display_title":"{title} - Update #{n}","conclusion":"{conclusion}","updated_at":"2026-12-28T00:00:{n:02}Z","html_url":"https://github.com/o/r/actions/runs/{n}","head_sha":"old"}}"#
            ) + "\n"
        })
        .collect();
    write(&dir.join("runs.jsonl"), &lines);
    write(&dir.join("gh"), GH);
    fs::set_permissions(dir.join("gh"), fs::Permissions::from_mode(0o755)).expect("chmod");

    let run = format!(
        "set -euo pipefail\nreport() {{ echo \"REPORT $2 $5\"; }}\n{}\nfailed=0\ndependabot || failed=1\nexit \"$failed\"\n",
        &script[start..end]
    );
    let out = Command::new("bash")
        .args(["-c", &run])
        .current_dir(&dir)
        .env(
            "PATH",
            format!(
                "{}:{}",
                dir.display(),
                std::env::var("PATH").unwrap_or_default()
            ),
        )
        .env("GH_REPO", "o/r")
        .env("GITHUB_STEP_SUMMARY", dir.join("summary.md"))
        .output()
        .expect("Failed to run the script");
    fs::remove_dir_all(&dir).expect("Failed to remove the temp folder");
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    assert!(
        out.status.success(),
        "{text}{}",
        String::from_utf8_lossy(&out.stderr)
    );
    text.lines()
        .find_map(|l| l.strip_prefix("REPORT "))
        .unwrap_or_else(|| panic!("no report in {text}"))
        .to_string()
}

/// On 2026-12-28 every lockfile had rsa 0.10, yet the light stayed red:
/// GitHub had no reason to try the rsa updates again.
#[test]
fn a_failed_update_is_settled_once_its_versions_are_gone() {
    let said = light(
        &[
            ("cargo in /auth_sdk for rsa", "failure"),
            ("npm_and_yarn in /web for tar", "failure"),
            ("cargo in /pane", "success"),
        ],
        &[
            ("old/auth_sdk/Cargo.lock", cargo_lock(&["0.9.10"])),
            ("main/auth_sdk/Cargo.lock", cargo_lock(&["0.10.0"])),
            ("old/web/package-lock.json", npm_lock("6.0.0")),
            ("main/web/package-lock.json", npm_lock("7.0.0")),
        ],
    );
    assert_eq!(said, "success 1 updates tried in 8 days, none failing");
}

#[test]
fn a_failed_update_is_settled_once_its_lockfile_is_gone() {
    let said = light(
        &[
            ("cargo in /luggage", "failure"),
            ("cargo in /pane", "success"),
        ],
        &[("old/luggage/Cargo.lock", cargo_lock(&[]))],
    );
    assert!(said.starts_with("success "), "{said}");
}

#[test]
fn a_failed_update_stays_red_while_a_version_is_still_there() {
    let red = "failure 1 of 2 updates tried in 8 days failing: cargo in /a for rsa";
    let runs = [
        ("cargo in /a for rsa", "failure"),
        ("cargo in /a", "success"),
    ];
    for now in [&["0.9.10"][..], &["0.9.10", "0.10.0"]] {
        let said = light(
            &runs,
            &[
                ("old/a/Cargo.lock", cargo_lock(&["0.9.10"])),
                ("main/a/Cargo.lock", cargo_lock(now)),
            ],
        );
        assert_eq!(said, red, "main has {now:?}");
    }
}

/// What can't be checked is never called settled.
#[test]
fn a_failed_update_that_cannot_be_checked_stays_red() {
    let fixed = [
        ("old/a/Cargo.lock", cargo_lock(&["0.9.10"])),
        ("main/a/Cargo.lock", cargo_lock(&["0.10.0"])),
    ];
    let mut unreadable = fixed.to_vec();
    unreadable.push(("main/broken", String::new()));
    for (title, files) in [
        ("cargo in /a for rsa", &unreadable[..]),
        ("cargo in /a", &fixed[..]),
        ("cargo in /a for serde", &fixed[..]),
        ("cargo in /b for rsa", &fixed[..]),
        ("docker in /a", &fixed[..]),
    ] {
        let said = light(&[(title, "failure")], files);
        assert!(said.starts_with("failure 1 of 1 "), "{title}: {said}");
    }
}
