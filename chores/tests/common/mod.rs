//! A throwaway git repo to run the built `chores` binary in, the way a hook
//! or a CI job does.

#![allow(dead_code, reason = "each test file uses its own part")]

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

pub struct Repo {
    dir: tempfile::TempDir,
}

/// What one command printed, and whether it passed.
pub struct Ran {
    pub ok: bool,
    pub stdout: String,
    pub stderr: String,
}

impl From<Output> for Ran {
    fn from(out: Output) -> Self {
        Ran {
            ok: out.status.success(),
            stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
        }
    }
}

/// Drops what a git hook running these tests leaves in the environment, so
/// the commands see only the throwaway repo.
fn clean(command: &mut Command) -> &mut Command {
    for (name, _) in std::env::vars_os() {
        if name.to_string_lossy().starts_with("GIT_") {
            command.env_remove(name);
        }
    }
    command.env_remove("AFFECTED_BASE")
}

impl Repo {
    pub fn new() -> Self {
        let repo = Repo {
            dir: tempfile::tempdir().unwrap(),
        };
        repo.git(&["init", "--quiet", "--initial-branch=main"]);
        repo
    }

    pub fn root(&self) -> &Path {
        self.dir.path()
    }

    pub fn write(&self, path: &str, text: &str) {
        let path = self.root().join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    pub fn read(&self, path: &str) -> String {
        fs::read_to_string(self.root().join(path)).unwrap()
    }

    pub fn git(&self, args: &[&str]) -> String {
        let ran = Ran::from(
            clean(&mut Command::new("git"))
                .current_dir(self.root())
                .args([
                    "-c",
                    "user.name=Test",
                    "-c",
                    "user.email=test@example.com",
                    "-c",
                    "commit.gpgsign=false",
                    "-c",
                    "core.hooksPath=/dev/null",
                ])
                .args(args)
                .output()
                .unwrap(),
        );
        assert!(ran.ok, "git {args:?}: {}", ran.stderr);
        ran.stdout.trim().to_string()
    }

    /// Stages everything, as `git add` before a commit does.
    pub fn stage(&self) {
        self.git(&["add", "--all"]);
    }

    pub fn commit(&self, message: &str) {
        self.stage();
        self.git(&["commit", "--quiet", "-m", message]);
    }

    /// `chores <args>` on this repo, ready to run.
    pub fn command(&self, args: &[&str]) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_chores"));
        clean(&mut command)
            .current_dir(self.root())
            .arg("--root")
            .arg(self.root())
            .args(args);
        command
    }

    pub fn chores(&self, args: &[&str]) -> Ran {
        self.command(args).output().unwrap().into()
    }
}

/// Writes an executable shell stub named `name` in `dir`. A shell writes it:
/// a file this process has open for writing can't be run while a test on
/// another thread is starting a command ("Text file busy").
pub fn stub(dir: &Path, name: &str, body: &str) {
    fs::create_dir_all(dir).unwrap();
    let status = Command::new("bash")
        .args(["-c", r#"printf '%s' "$2" >"$1" && chmod +x "$1""#, "stub"])
        .arg(dir.join(name))
        .arg(format!("#!/usr/bin/env bash\n{body}"))
        .status()
        .unwrap();
    assert!(status.success());
}
