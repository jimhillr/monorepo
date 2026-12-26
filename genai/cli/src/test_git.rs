//! Test helpers: throwaway git repositories and a fixture agent profile.

use std::fs;
use std::path::Path;
use std::process::Command;

use genai_model::profile::{AgentProfile, parse_profile};

/// The committed Claude profile, parsed, so tests use real model names.
pub fn claude_profile() -> AgentProfile {
    let text = include_str!("../../agents/claude.toml");
    parse_profile(Some("claude"), text).unwrap_or_else(|e| panic!("claude.toml: {e}"))
}

/// Run git in `dir`, panicking with its stderr if it fails.
pub fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .output()
        .unwrap_or_else(|e| panic!("spawning git {args:?}: {e}"));
    assert!(
        out.status.success(),
        "git {args:?} failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

/// A new repository on `main` with one commit, as `user` <`email`>.
pub fn init_repo(dir: &Path, user: &str, email: &str) {
    git(dir, &["init", "--quiet", "--initial-branch=main"]);
    git(dir, &["config", "user.name", user]);
    git(dir, &["config", "user.email", email]);
    git(dir, &["config", "commit.gpgsign", "false"]);
    write(dir, "README.md", "fixture\n");
    commit_all(dir, "initial");
}

/// Write `contents` to `rel` under `dir`, creating parent folders.
pub fn write(dir: &Path, rel: &str, contents: &str) {
    let path = dir.join(rel);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).unwrap_or_else(|e| panic!("mkdir {}: {e}", parent.display()));
    }
    fs::write(&path, contents).unwrap_or_else(|e| panic!("write {}: {e}", path.display()));
}

/// Write an executable script to `rel` under `dir`. A shell writes it: a file
/// this process has open for writing can't be run while a test on another
/// thread is starting a command ("Text file busy").
pub fn write_script(dir: &Path, rel: &str, contents: &str) {
    let path = dir.join(rel);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).unwrap_or_else(|e| panic!("mkdir {}: {e}", parent.display()));
    }
    let status = Command::new("sh")
        .args(["-c", r#"printf '%s' "$2" >"$1" && chmod +x "$1""#, "script"])
        .arg(&path)
        .arg(contents)
        .status()
        .unwrap_or_else(|e| panic!("spawning sh: {e}"));
    assert!(status.success(), "writing {} failed", path.display());
}

/// Stage everything and commit with `message`.
pub fn commit_all(dir: &Path, message: &str) {
    git(dir, &["add", "-A"]);
    git(dir, &["commit", "--quiet", "--no-verify", "-m", message]);
}
