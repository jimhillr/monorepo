//! Tests for the docs rule in standards/scripts/affected.sh: a change to a
//! project's docs (docs/, issues/, a top-level Markdown file) builds no
//! project, except the projects whose code compiles the file in
//! (`include_str!`) or that name it on an `# affected-by:` line
//! (Jim, 2026-12-08).

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use workflow_tests::get_repo_root;

static COUNTER: AtomicUsize = AtomicUsize::new(0);

fn write(path: PathBuf, content: &str) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).unwrap_or_else(|e| panic!("mkdir: {e}"));
    }
    fs::write(&path, content).unwrap_or_else(|e| panic!("write {}: {e}", path.display()));
}

fn git(dir: &Path, args: &[&str]) {
    let out = Command::new("git")
        .args(args)
        .current_dir(dir)
        .env("GIT_AUTHOR_NAME", "t")
        .env("GIT_AUTHOR_EMAIL", "t@example.invalid")
        .env("GIT_COMMITTER_NAME", "t")
        .env("GIT_COMMITTER_EMAIL", "t@example.invalid")
        .output()
        .unwrap_or_else(|e| panic!("git {args:?}: {e}"));
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

/// A repo with these projects:
/// - `app`, with docs, issues and a README, none of which its code reads;
/// - `web`, whose code compiles in `app/docs/cries.md`;
/// - `gen`, whose tests check its own `docs/gen.md` (declared);
/// - `site`, which reads every project's `docs/public.toml` (a glob);
/// - `deployer`, affected by the `app` project as a whole.
fn setup() -> PathBuf {
    let n = COUNTER.fetch_add(1, Ordering::SeqCst);
    let work = std::env::temp_dir().join(format!("affected-docs-{}-{n}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    fs::create_dir_all(&work).unwrap_or_else(|e| panic!("mkdir: {e}"));
    git(&work, &["init", "--quiet", "-b", "main"]);
    let script = fs::read_to_string(get_repo_root().join("standards/scripts/affected.sh"))
        .unwrap_or_else(|e| panic!("read affected.sh: {e}"));
    write(work.join("standards/scripts/affected.sh"), &script);
    write(work.join("mise.toml"), "monorepo_root = true\n");

    write(work.join("app/mise.toml"), "# app\n");
    write(
        work.join("app/src/main.rs"),
        "// see README.md and docs/cries.md\nfn main() {}\n",
    );
    write(work.join("app/README.md"), "# App\n");
    write(work.join("app/docs/cries.md"), "| team | cry |\n");
    write(work.join("app/docs/notes.md"), "notes\n");
    write(work.join("app/docs/public.toml"), "listed = true\n");
    write(work.join("app/issues/fix-it.md"), "# Fix it\n");

    write(work.join("web/mise.toml"), "# web\n");
    write(
        work.join("web/src/cries.rs"),
        "const DOC: &str = include_str!(\"../../app/docs/cries.md\");\n\
         const OWN: &str = include_str!(\"../README.md\");\n",
    );
    write(work.join("web/README.md"), "# Web\n");

    write(work.join("gen/mise.toml"), "# affected-by: docs/gen.md\n");
    write(work.join("gen/docs/gen.md"), "generated\n");
    write(work.join("gen/docs/other.md"), "by hand\n");

    write(
        work.join("site/mise.toml"),
        "# affected-by: ../*/docs/public.toml\n",
    );
    write(work.join("deployer/mise.toml"), "# affected-by: ../app\n");
    git(&work, &["add", "-A"]);
    git(&work, &["commit", "--quiet", "-m", "first"]);
    work
}

/// affected.sh --files over `files`, with extra `args`.
fn affected(work: &Path, args: &[&str], files: &[&str]) -> String {
    let mut child = Command::new("bash")
        .arg("standards/scripts/affected.sh")
        .args(args)
        .arg("--files")
        .current_dir(work)
        .env_remove("AFFECTED_DEPLOY")
        .env_remove("AFFECTED_CHANGED_ONLY")
        .env_remove("AFFECTED_WITH_DOCS")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap_or_else(|e| panic!("run affected.sh: {e}"));
    child
        .stdin
        .take()
        .unwrap_or_else(|| panic!("stdin"))
        .write_all(files.join("\n").as_bytes())
        .unwrap_or_else(|e| panic!("write stdin: {e}"));
    let out = child
        .wait_with_output()
        .unwrap_or_else(|e| panic!("wait affected.sh: {e}"));
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

#[test]
fn test_docs_only_changes_build_nothing() {
    let work = setup();
    let files = ["app/README.md", "app/docs/notes.md", "app/issues/fix-it.md"];
    assert_eq!(affected(&work, &[], &files), "[]");
}

#[test]
fn test_with_docs_lists_the_owner_as_before() {
    let work = setup();
    let files = ["app/docs/notes.md", "gen/docs/other.md"];
    assert_eq!(
        affected(&work, &["--with-docs"], &files),
        r#"["app","deployer","gen"]"#
    );
}

#[test]
fn test_code_changes_still_build() {
    let work = setup();
    assert_eq!(
        affected(&work, &[], &["app/src/main.rs"]),
        r#"["app","deployer"]"#
    );
}

#[test]
fn test_a_requirement_builds_its_project_in_either_layout() {
    let work = setup();
    for file in [
        "app/docs/requirements.md",
        "app/docs/requirements/APP-001.md",
    ] {
        assert_eq!(
            affected(&work, &[], &[file]),
            r#"["app","deployer"]"#,
            "{file}"
        );
    }
}

#[test]
fn test_a_doc_compiled_in_builds_the_project_that_includes_it() {
    let work = setup();
    assert_eq!(affected(&work, &[], &["app/docs/cries.md"]), r#"["web"]"#);
    // web includes its own README.md, not app's.
    assert_eq!(affected(&work, &[], &["app/README.md"]), "[]");
    assert_eq!(affected(&work, &[], &["web/README.md"]), r#"["web"]"#);
}

#[test]
fn test_a_declared_doc_builds_its_project() {
    let work = setup();
    assert_eq!(affected(&work, &[], &["gen/docs/gen.md"]), r#"["gen"]"#);
    assert_eq!(affected(&work, &[], &["gen/docs/other.md"]), "[]");
}

#[test]
fn test_a_glob_names_files_in_other_projects() {
    let work = setup();
    assert_eq!(
        affected(&work, &[], &["app/docs/public.toml"]),
        r#"["site"]"#
    );
}
