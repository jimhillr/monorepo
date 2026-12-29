//! What the prebuilt-clis action refuses (forge decision 0006 amendment,
//! 2026-12-29). Each test runs the action's own script against a pretend
//! `gh` that answers from files, with one release of the royalty CLI and
//! one record of its sha256, and changes one fact about where that record
//! came from.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use workflow_tests::get_repo_root;

/// Answers each API path from `$ANSWERS/<path with / as _>`, through the
/// real jq, and hands out `$ANSWERS/binary` as every release asset.
const PRETEND_GH: &str = r#"#!/bin/bash
set -euo pipefail
if [ "$1 $2" = "release download" ]; then
  while [ $# -gt 0 ]; do
    case "$1" in --dir) dir=$2 ;; --pattern) asset=$2 ;; esac
    shift
  done
  cp "$ANSWERS/binary" "$dir/$asset"
  exit 0
fi
[ "$1" = api ]
path=${2%%\?*}
file="$ANSWERS/${path//\//_}"
if [ "${3:-}" = --jq ]; then jq -r "$4" "$file"; else cat "$file"; fi
"#;

const REPO: &str = "repos_jimhillr_monorepo";
const BUILT: &[u8] = b"#!/bin/true\n";

/// Where the one record says it came from.
struct Record {
    /// The sha256 in the record; `None` records the real binary's.
    sha256: Option<String>,
    branch: &'static str,
    head_repository: u64,
    event: &'static str,
    workflow: &'static str,
    /// How main relates to the run's commit in GitHub's compare answer.
    main_is: &'static str,
    expired: bool,
}

impl Default for Record {
    fn default() -> Self {
        Self {
            sha256: None,
            branch: "main",
            head_repository: 1,
            event: "push",
            workflow: ".github/workflows/tools-clis.yml",
            main_is: "ahead",
            expired: false,
        }
    }
}

fn run(program: &str, args: &[&str], dir: &Path) -> String {
    let out = Command::new(program)
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap_or_else(|e| panic!("{program}: {e}"));
    assert!(out.status.success(), "{program} {args:?}: {out:?}");
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

fn write(path: PathBuf, content: impl AsRef<[u8]>) {
    fs::write(&path, content).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
}

fn action_script() -> String {
    let path = get_repo_root().join(".github/actions/prebuilt-clis/action.yml");
    let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{e}"));
    let yaml: serde_yaml::Value = serde_yaml::from_str(&text).unwrap_or_else(|e| panic!("{e}"));
    let script = yaml["runs"]["steps"][0]["run"].as_str();
    script.unwrap_or_else(|| panic!("no script")).to_string()
}

/// Whether the action installs the released binary, given this record.
fn installs(test: &str, record: &Record) -> bool {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("prebuilt-clis-{test}"));
    let _ = fs::remove_dir_all(&dir);
    let (answers, bin) = (dir.join("answers"), dir.join("bin"));
    for folder in [&answers, &bin] {
        fs::create_dir_all(folder).unwrap_or_else(|e| panic!("{e}"));
    }
    let gh = bin.join("gh");
    write(gh.clone(), PRETEND_GH);
    fs::set_permissions(&gh, fs::Permissions::from_mode(0o755)).unwrap_or_else(|e| panic!("{e}"));

    write(answers.join("binary"), BUILT);
    let real = run("sha256sum", &["binary"], &answers);
    let real = real.split(' ').next().unwrap_or_default().to_string();
    write(
        answers.join("sha256"),
        format!("{}\n", record.sha256.as_ref().unwrap_or(&real)),
    );
    let zip = format!("{REPO}_actions_artifacts_7_zip");
    run("zip", &["-q", "record.zip", "sha256"], &answers);
    fs::rename(answers.join("record.zip"), answers.join(zip)).unwrap_or_else(|e| panic!("{e}"));
    write(
        answers.join(format!("{REPO}_git_ref_heads_main")),
        r#"{"object":{"sha":"feed"}}"#,
    );
    write(
        answers.join(format!("{REPO}_compare_beef...feed")),
        format!(r#"{{"status":"{}"}}"#, record.main_is),
    );
    write(
        answers.join(format!("{REPO}_actions_artifacts")),
        format!(
            r#"{{"artifacts":[{{"id":7,"expired":{},"workflow_run":{{"id":9,"repository_id":1,
              "head_repository_id":{},"head_branch":"{}","head_sha":"beef"}}}}]}}"#,
            record.expired, record.head_repository, record.branch
        ),
    );
    write(
        answers.join(format!("{REPO}_actions_runs_9")),
        format!(
            r#"{{"path":"{}","event":"{}","head_branch":"{}","head_sha":"beef",
              "repository":{{"id":1}},"head_repository":{{"id":{}}}}}"#,
            record.workflow, record.event, record.branch, record.head_repository
        ),
    );

    let path = std::env::var("PATH").unwrap_or_default();
    let output = dir.join("output");
    let out = Command::new("bash")
        .args(["-eo", "pipefail", "-c", &action_script()])
        .current_dir(get_repo_root())
        .env("PATH", format!("{}:{path}", bin.display()))
        .env("ANSWERS", &answers)
        .env("TOOLS", "royalty")
        .env("RUNNER_TEMP", &dir)
        .env("GITHUB_REPOSITORY", "jimhillr/monorepo")
        .env("GITHUB_OUTPUT", &output)
        .output()
        .unwrap_or_else(|e| panic!("{e}"));
    assert!(out.status.success(), "{out:?}");
    let missing = fs::read_to_string(&output).unwrap_or_default();
    let installed = dir.join("tools/royalty").exists();
    assert_eq!(
        missing.contains("missing=royalty"),
        !installed,
        "a refused CLI is named as missing: {missing}"
    );
    installed
}

#[test]
fn test_a_binary_main_recorded_is_installed() {
    assert!(installs("good", &Record::default()));
    assert!(installs(
        "good-by-hand",
        &Record {
            event: "workflow_dispatch",
            main_is: "identical",
            ..Record::default()
        }
    ));
}

#[test]
fn test_a_binary_with_another_sha256_is_refused() {
    assert!(!installs(
        "wrong-sha256",
        &Record {
            sha256: Some("0".repeat(64)),
            ..Record::default()
        }
    ));
}

/// Each of these records the binary's real sha256, from somewhere that
/// can't vouch for it.
#[test]
fn test_a_record_from_anywhere_but_main_is_refused() {
    let cases = [
        (
            "pull-request-branch",
            Record {
                branch: "claude/evil",
                event: "pull_request",
                ..Record::default()
            },
        ),
        (
            "fork-branch-named-main",
            Record {
                head_repository: 2,
                event: "pull_request",
                ..Record::default()
            },
        ),
        (
            "pull-request-event",
            Record {
                event: "pull_request",
                ..Record::default()
            },
        ),
        (
            "another-workflow",
            Record {
                workflow: ".github/workflows/pull-request-ci.yml",
                ..Record::default()
            },
        ),
        (
            "tag-named-main",
            Record {
                main_is: "diverged",
                ..Record::default()
            },
        ),
        (
            "commit-ahead-of-main",
            Record {
                main_is: "behind",
                ..Record::default()
            },
        ),
        (
            "expired",
            Record {
                expired: true,
                ..Record::default()
            },
        ),
    ];
    for (name, record) in cases {
        assert!(!installs(name, &record), "{name} was accepted");
    }
}
