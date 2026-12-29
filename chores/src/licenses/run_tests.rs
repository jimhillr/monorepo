//! `chores licenses` end to end, on a small repo in a temporary folder.

use std::fs;
use std::path::Path;
use std::process::Command;

use super::{Args, Audit, audit, render, run};

const POLICY: &str = r#"
asset_extensions = ["woff2", "ttf"]
skip_dirs = ["athenaeum"]
[allowed]
MIT = "notice"
"Apache-2.0" = "notice-file"
"OFL-1.1" = "notice"
"#;

const NPM_LOCK: &str = r#"{"lockfileVersion":3,"packages":{
  "":{"name":"app"},
  "node_modules/a":{"version":"1.0.0","license":"MIT"},
  "node_modules/b":{"version":"2.0.0","license":"Apache-2.0","dev":true},
  "node_modules/c":{"version":"3.0.0"},
  "node_modules/d":{"version":"4.0.0","license":"GPL-3.0-only"},
  "node_modules/e":{"version":"5.0.0","license":"BUSL-1.1"},
  "node_modules/f":{"version":"6.0.0","license":"SEE LICENSE IN LICENSE"}}}"#;

const PROJECT_FILE: &str = r#"
[[asset]]
name = "Atkinson"
files = ["fonts/a-*.woff2"]
license = "OFL-1.1"
source = "https://example.com/atkinson"
license_file = "fonts/OFL.txt"

[[asset]]
name = "Missing"
files = ["fonts/none.ttf"]
license = "MIT"

[[exception]]
package = "d"
license = "GPL-3.0-only"
reason = "being replaced"
pending = "issues/remove-d.md"

[[exception]]
package = "f"
license = "MIT"
reason = ""

[[exception]]
package = "gone"
license = "MIT"
reason = "was a dependency once"
"#;

fn git(root: &Path, args: &[&str]) {
    let ok = Command::new("git")
        .current_dir(root)
        .args(["-c", "user.name=t", "-c", "user.email=t@example.com"])
        .args(args)
        .output()
        .unwrap()
        .status
        .success();
    assert!(ok, "git {args:?}");
}

fn write(root: &Path, path: &str, text: &str) {
    let path = root.join(path);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

/// A repo with one npm app, one Cargo lockfile that `cargo metadata` can't
/// read (no manifest), fonts claimed and not, and a broken project file.
fn repo() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    git(root, &["init", "-q"]);
    write(root, "standards/licenses.toml", POLICY);
    write(root, "app/package-lock.json", NPM_LOCK);
    write(root, "app/docs/licenses.toml", PROJECT_FILE);
    write(root, "app/issues/remove-d.md", "remove d\n");
    write(root, "app/fonts/a-latin.woff2", "");
    write(root, "app/fonts/OFL.txt", "license\n");
    write(root, "app/fonts/b.ttf", "");
    write(root, "athenaeum/books/x.ttf", "");
    write(root, "lib/Cargo.lock", "version = 4\n");
    write(root, "bad/docs/licenses.toml", "not = [toml\n");
    git(root, &["add", "-A"]);
    git(root, &["commit", "-q", "-m", "fixture"]);
    dir
}

fn args() -> Args {
    Args {
        offline: false,
        base: None,
        json: false,
        summary: false,
        notices: None,
        lockfiles: Vec::new(),
    }
}

fn codes(audit: &Audit) -> Vec<(&str, &str, bool)> {
    audit
        .findings
        .iter()
        .map(|f| (f.code, f.what.as_str(), f.error))
        .collect()
}

#[test]
fn offline_checks_npm_assets_and_project_files() {
    let dir = repo();
    let a = audit(
        dir.path(),
        &Args {
            offline: true,
            ..args()
        },
    )
    .unwrap();
    assert_eq!(a.skipped, ["lib/Cargo.lock"]);
    let found = codes(&a);
    let lock = "app/package-lock.json";
    for want in [
        ("LIC-004", "docs/licenses.toml", true),
        ("LIC-002", &*format!("{lock}: c@3.0.0"), true),
        ("LIC-001", &*format!("{lock}: d@4.0.0"), false),
        ("LIC-001", &*format!("{lock}: e@5.0.0"), true),
        ("LIC-004", &*format!("{lock}: f@6.0.0"), true),
        ("LIC-003", "app/fonts/b.ttf", true),
    ] {
        assert!(found.contains(&want), "{want:?} not in {found:?}");
    }
    let asset_problems = a
        .findings
        .iter()
        .filter(|f| f.project == "app" && f.what == "docs/licenses.toml")
        .count();
    assert_eq!(asset_problems, 3, "no match, no license_file, no source");
    assert!(!found.iter().any(|(_, w, _)| *w == "gone"));
    let unread = ("LIC-006", "lib/Cargo.lock", true);
    assert!(found.contains(&unread), "no manifest: {found:?}");
    let shipped: Vec<(&str, bool)> = a
        .entries
        .iter()
        .map(|e| (e.name.as_str(), e.shipped))
        .collect();
    assert_eq!(
        shipped,
        [("a", true), ("b", false), ("f", true), ("Atkinson", true)]
    );
    assert!(
        a.findings
            .iter()
            .any(|f| f.message.contains("pending: app/issues/remove-d.md"))
    );
}

/// `app` uses `shared` by path, and both lockfiles are up to date.
fn crates() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    git(root, &["init", "-q"]);
    write(root, "standards/licenses.toml", POLICY);
    let manifest = |name: &str, rest: &str| {
        format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2024\"\n{rest}")
    };
    let locked = |name: &str, rest: &str| {
        format!("[[package]]\nname = \"{name}\"\nversion = \"0.1.0\"\n{rest}")
    };
    let uses = "[dependencies]\nshared = { path = \"../shared\" }\n";
    write(root, "app/Cargo.toml", &manifest("app", uses));
    write(root, "app/src/lib.rs", "");
    let both = locked("app", "dependencies = [\n \"shared\",\n]\n\n") + &locked("shared", "");
    write(root, "app/Cargo.lock", &format!("version = 4\n\n{both}"));
    write(root, "shared/Cargo.toml", &manifest("shared", ""));
    write(root, "shared/src/lib.rs", "");
    write(root, "extra/Cargo.toml", &manifest("extra", ""));
    write(root, "extra/src/lib.rs", "");
    git(root, &["add", "-A"]);
    git(root, &["commit", "-q", "-m", "fixture"]);
    dir
}

/// Gives `shared` a dependency and leaves `app/Cargo.lock` as it was.
fn add_to_shared(root: &Path) {
    let path = root.join("shared/Cargo.toml");
    let text = fs::read_to_string(&path).unwrap();
    let more = "[dependencies]\nextra = { path = \"../extra\" }\n";
    fs::write(path, text + more).unwrap();
    git(root, &["commit", "-q", "-a", "-m", "add a dependency"]);
}

#[test]
fn a_shared_crates_new_dependency_fails_the_lockfile_of_the_crate_that_uses_it() {
    let dir = crates();
    let root = dir.path();
    let offline = Args {
        offline: true,
        ..args()
    };
    let since = Args {
        base: Some("HEAD~1".into()),
        ..args()
    };
    assert_eq!(codes(&audit(root, &offline).unwrap()), []);
    add_to_shared(root);
    for args in [&offline, &since] {
        let a = audit(root, args).unwrap();
        assert_eq!(codes(&a), [("LIC-006", "app/Cargo.lock", true)]);
        let said = &a.findings[0].message;
        assert!(
            said.contains("cargo update --workspace --manifest-path app/Cargo.toml"),
            "{said}"
        );
    }

    // Building with the stale lockfile fixes it on disk only: still stale.
    let ok = Command::new("cargo")
        .current_dir(root)
        .args(["update", "--workspace", "--offline"])
        .args(["--manifest-path", "app/Cargo.toml"])
        .output()
        .unwrap()
        .status
        .success();
    assert!(ok, "cargo update");
    assert_eq!(audit(root, &offline).unwrap().errors(), 1);
    git(root, &["add", "-A"]);
    assert_eq!(audit(root, &offline).unwrap().errors(), 0);
}

#[test]
fn renders_text_summary_json_and_notices() {
    let dir = repo();
    let base = Args {
        offline: true,
        ..args()
    };
    let a = audit(dir.path(), &base).unwrap();

    let text = render(&a, &base).unwrap();
    assert!(text.contains("error[LIC-002] app/package-lock.json: c@3.0.0"));
    assert!(text.contains("warning[LIC-001]"));
    assert!(text.contains("note: the licenses in 1 Cargo lockfiles not checked"));
    assert!(text.contains(&format!(
        "licenses: 4 packages and assets checked, {} errors, 2 warnings",
        a.errors()
    )));

    let summary = render(
        &a,
        &Args {
            summary: true,
            ..args()
        },
    )
    .unwrap();
    assert!(summary.starts_with("## License audit\n"));
    assert!(summary.contains("| app | 4 | 3 | 3 | 0 | 0 |"), "{summary}");
    assert!(
        summary.contains("| bad | 0 | 0 | 0 | 0 | 0 | 1 | 0 |"),
        "{summary}"
    );
    assert!(summary.contains("### Findings"));

    let json: serde_json::Value = serde_json::from_str(
        &render(
            &a,
            &Args {
                json: true,
                ..args()
            },
        )
        .unwrap(),
    )
    .unwrap();
    assert_eq!(json["entries"].as_array().unwrap().len(), 4);
    assert_eq!(json["entries"][0]["owes"], "notice");

    let notices = render(
        &a,
        &Args {
            notices: Some("app".into()),
            ..args()
        },
    )
    .unwrap();
    assert!(notices.starts_with("# Third-party notices: app\n"));
    assert!(
        notices.contains("## MIT\n\n- a 1.0.0 (npm): owes notice\n- f 6.0.0 (npm): owes notice\n")
    );
    assert!(notices.contains("## OFL-1.1\n\n- Atkinson: owes notice\n"));
    assert!(!notices.contains("- b "), "dev packages aren't shipped");
}

#[test]
fn online_reads_cargo_and_flags_stale_exceptions() {
    let dir = repo();
    let a = audit(dir.path(), &args()).unwrap();
    assert!(a.skipped.is_empty());
    let found = codes(&a);
    assert!(
        found.contains(&("LIC-006", "lib/Cargo.lock", true)),
        "{found:?}"
    );
    assert!(found.contains(&("LIC-005", "gone", false)), "{found:?}");
    assert!(
        !found.contains(&("LIC-005", "d", false)),
        "d is still in a lockfile"
    );
    assert!(!run(dir.path(), &args()).unwrap(), "errors fail the run");
}

#[test]
fn lockfiles_and_base_narrow_the_run() {
    let dir = repo();
    let only = Args {
        lockfiles: vec!["lib/Cargo.lock".into()],
        ..args()
    };
    let a = audit(dir.path(), &only).unwrap();
    assert!(!a.entries.iter().any(|e| e.ecosystem == "npm"));
    assert!(codes(&a).contains(&("LIC-006", "lib/Cargo.lock", true)));
    assert!(
        !codes(&a).iter().any(|(_, w, _)| *w == "gone"),
        "no stale check on a partial run"
    );

    let since_head = Args {
        base: Some("HEAD".into()),
        ..args()
    };
    let a = audit(dir.path(), &since_head).unwrap();
    assert!(
        !codes(&a).iter().any(|(c, _, _)| *c == "LIC-006"),
        "no Cargo changes"
    );
    assert!(
        a.entries.iter().any(|e| e.name == "a"),
        "npm is always checked"
    );

    assert!(
        audit(
            dir.path(),
            &Args {
                base: Some("nope".into()),
                ..args()
            }
        )
        .is_err()
    );
}

#[test]
fn a_missing_policy_fails_and_a_clean_repo_passes() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    git(root, &["init", "-q"]);
    assert!(audit(root, &args()).is_err(), "no standards/licenses.toml");
    write(root, "standards/licenses.toml", POLICY);
    write(
        root,
        "app/package-lock.json",
        r#"{"packages":{"node_modules/a":{"version":"1.0.0","license":"MIT"}}}"#,
    );
    git(root, &["add", "-A"]);
    assert!(
        run(
            root,
            &Args {
                offline: true,
                ..args()
            }
        )
        .unwrap()
    );
    write(root, "standards/licenses.toml", "allowed = 1\n");
    assert!(audit(root, &args()).is_err(), "a policy that doesn't parse");
}
