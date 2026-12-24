//! `pane_snapshot`: write `snapshot.json` for a checkout of the monorepo.
//!
//! ```text
//! pane_snapshot [--repo DIR] [--out FILE] [--commit SHA] [--taken-at TIME] [--audit FILE] [--evals DIR] [--resources FILE]
//! ```
//!
//! `--repo` defaults to the git top level of the current directory, `--out`
//! to `snapshot.json`, `--commit` to `git rev-parse HEAD` in the repo, and
//! `--taken-at` to now (UTC). `--audit` is the saved output of
//! `mise run //:audit`; without it the Standards light is grey. `--evals` is a
//! checkout of the `evals-results` branch; without it, or when it has no
//! `verdicts.json`, the Requirements light is grey. `--resources` is the weekly
//! resource sweep's `report.json`; without it the Resources page shows only
//! what the repo declares, each resource "not checked".
//!
//! The System page's `system-map.json` is written beside `--out`.

use std::path::PathBuf;
use std::process::{Command, ExitCode};

use pane_model::system_map::page;
use pane_snapshot::{evals, repo, resources, system_map, time};

struct Args {
    repo: Option<PathBuf>,
    out: PathBuf,
    commit: Option<String>,
    taken_at: Option<String>,
    audit: Option<PathBuf>,
    evals: Option<PathBuf>,
    resources: Option<PathBuf>,
}

fn parse_args(mut args: impl Iterator<Item = String>) -> Result<Args, String> {
    let mut parsed = Args {
        repo: None,
        out: PathBuf::from("snapshot.json"),
        commit: None,
        taken_at: None,
        audit: None,
        evals: None,
        resources: None,
    };
    while let Some(flag) = args.next() {
        let mut value = || args.next().ok_or_else(|| format!("{flag} needs a value"));
        match flag.as_str() {
            "--repo" => parsed.repo = Some(PathBuf::from(value()?)),
            "--out" => parsed.out = PathBuf::from(value()?),
            "--commit" => parsed.commit = Some(value()?),
            "--taken-at" => parsed.taken_at = Some(value()?),
            "--audit" => parsed.audit = Some(PathBuf::from(value()?)),
            "--evals" => parsed.evals = Some(PathBuf::from(value()?)),
            "--resources" => parsed.resources = Some(PathBuf::from(value()?)),
            "-h" | "--help" => {
                return Err(
                    "usage: pane_snapshot [--repo DIR] [--out FILE] [--commit SHA] [--taken-at TIME] [--audit FILE] [--evals DIR] [--resources FILE]"
                        .to_owned(),
                );
            }
            other => return Err(format!("unknown argument: {other}")),
        }
    }
    Ok(parsed)
}

fn git(dir: Option<&PathBuf>, args: &[&str]) -> Option<String> {
    let mut cmd = Command::new("git");
    if let Some(dir) = dir {
        cmd.arg("-C").arg(dir);
    }
    let out = cmd.args(args).output().ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).trim().to_owned())
}

fn run() -> Result<(), String> {
    let args = parse_args(std::env::args().skip(1))?;
    let repo_dir = match args.repo {
        Some(dir) => dir,
        None => git(None, &["rev-parse", "--show-toplevel"])
            .map(PathBuf::from)
            .ok_or("not in a git checkout; pass --repo")?,
    };
    let commit = args
        .commit
        .or_else(|| git(Some(&repo_dir), &["rev-parse", "HEAD"]))
        .unwrap_or_else(|| "unknown".to_owned());
    let taken_at = args.taken_at.unwrap_or_else(time::now_rfc3339);

    let mut snapshot = repo::build(&repo_dir, &commit, &taken_at)?;
    if let Some(file) = &args.audit {
        snapshot.audit = repo::audit(file, &snapshot)?;
    }
    if let Some(dir) = &args.evals {
        snapshot.requirements = evals::read(dir)?;
        if snapshot.requirements.is_none() {
            eprintln!(
                "pane_snapshot: {} has no {}; Requirements stays grey",
                dir.display(),
                evals::VERDICTS
            );
        }
    }
    if let Some(file) = &args.resources {
        snapshot.resources.merge_live(resources::read_sweep(file)?);
    }
    let map = system_map::page(&repo_dir, &commit)?;
    let map = serde_json::to_string(&map).map_err(|e| e.to_string())?;
    let json = snapshot.to_json().map_err(|e| e.to_string())?;
    if let Some(parent) = args.out.parent().filter(|p| !p.as_os_str().is_empty()) {
        std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
    }
    std::fs::write(&args.out, json).map_err(|e| format!("{}: {e}", args.out.display()))?;
    let map_file = args.out.with_file_name(page::FILE);
    std::fs::write(&map_file, map).map_err(|e| format!("{}: {e}", map_file.display()))?;
    eprintln!(
        "pane_snapshot: {} projects, {} work items -> {}",
        snapshot.projects.len(),
        snapshot.work_items.len(),
        args.out.display()
    );
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("pane_snapshot: {e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Result<Args, String> {
        parse_args(list.iter().map(|s| (*s).to_owned()))
    }

    #[test]
    fn defaults_when_no_flags() -> Result<(), String> {
        let a = args(&[])?;
        assert_eq!(a.out, PathBuf::from("snapshot.json"));
        assert!(a.repo.is_none() && a.commit.is_none() && a.taken_at.is_none());
        assert!(a.audit.is_none() && a.evals.is_none() && a.resources.is_none());
        Ok(())
    }

    #[test]
    fn reads_every_flag() -> Result<(), String> {
        let a = args(&[
            "--repo",
            "r",
            "--out",
            "o.json",
            "--commit",
            "abc",
            "--taken-at",
            "2026-12-09T00:00:00Z",
            "--audit",
            "a.txt",
            "--evals",
            "e",
            "--resources",
            "s.json",
        ])?;
        assert_eq!(a.repo, Some(PathBuf::from("r")));
        assert_eq!(a.out, PathBuf::from("o.json"));
        assert_eq!(a.commit.as_deref(), Some("abc"));
        assert_eq!(a.taken_at.as_deref(), Some("2026-12-09T00:00:00Z"));
        assert_eq!(a.audit, Some(PathBuf::from("a.txt")));
        assert_eq!(a.evals, Some(PathBuf::from("e")));
        assert_eq!(a.resources, Some(PathBuf::from("s.json")));
        Ok(())
    }

    #[test]
    fn a_flag_without_a_value_is_an_error() {
        assert_eq!(
            args(&["--evals"]).err().as_deref(),
            Some("--evals needs a value")
        );
    }

    #[test]
    fn unknown_flags_and_help_are_errors_with_usage() {
        assert_eq!(
            args(&["--nope"]).err().as_deref(),
            Some("unknown argument: --nope")
        );
        assert!(args(&["--help"]).is_err_and(|e| e.starts_with("usage: pane_snapshot")));
        assert!(args(&["-h"]).is_err_and(|e| e.starts_with("usage: pane_snapshot")));
    }
}
