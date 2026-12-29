//! `chores licenses`: LIC-001 to LIC-007, the license audit
//! (standards/docs/licenses.md). Every third-party crate and npm package in
//! a tracked lockfile, and every vendored asset (fonts), must carry a
//! license `standards/licenses.toml` allows, and the command says what we
//! owe for what we ship (a notice, a NOTICE file, source), the input for
//! each app's third-party notices.
//!
//! The rules are `license_rules`, which the daily audit on the job runner
//! (`operate/job_runner`) shares. Crate licenses come from `cargo metadata`
//! here, which needs crates.io the first time; `--offline` (the audit and
//! hooks) leaves them out and checks only that every Cargo lockfile matches
//! its manifests (LIC-006), and the All Licenses workflow runs the rest on
//! every PR that changes dependencies.

#[cfg(test)]
mod run_tests;
mod sources;
#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result};
use license_rules::audit::project_of;
use license_rules::lockfile;
use license_rules::{Audit, Lockfiles, Repo, report};

use crate::big_files::contents;

#[derive(Debug, clap::Args)]
pub struct Args {
    /// Skip the licenses in Cargo lockfiles (they need crates.io); check only
    /// that each one is up to date, npm lockfiles, assets and config files.
    #[arg(long)]
    pub offline: bool,
    /// Check only Cargo lockfiles in projects whose dependencies or
    /// docs/licenses.toml changed since this git ref, and those that use a
    /// crate whose manifest did (all of them when the policy changed).
    #[arg(long)]
    pub base: Option<String>,
    /// Print JSON instead of text.
    #[arg(long)]
    pub json: bool,
    /// Print a Markdown summary (for a workflow run summary).
    #[arg(long)]
    pub summary: bool,
    /// Print the third-party notices for one project's shipped packages and
    /// assets, as Markdown.
    #[arg(long, value_name = "PROJECT")]
    pub notices: Option<String>,
    /// Check only these lockfiles (paths from the repo root).
    pub lockfiles: Vec<String>,
}

/// The clone the command runs in.
struct Checkout<'a> {
    root: &'a Path,
    tracked: Vec<String>,
    /// Each `Cargo.toml` and `Cargo.lock` as staged, not as on disk: building
    /// `chores` to run this check brings a stale `chores/Cargo.lock` up to
    /// date on disk, and the one that lands would still be stale.
    staged: BTreeMap<String, String>,
}

impl<'a> Checkout<'a> {
    fn open(root: &'a Path) -> Result<Self> {
        Ok(Self {
            root,
            tracked: git_lines(root, &["ls-files"])?,
            staged: staged(root)?,
        })
    }
}

/// Every staged `Cargo.toml` and `Cargo.lock`, by path.
fn staged(root: &Path) -> Result<BTreeMap<String, String>> {
    let args = ["ls-files", "-s", "--", "*Cargo.toml", "*Cargo.lock"];
    let lines = git_lines(root, &args)?;
    // `<mode> <blob> <stage>\t<path>`
    let blobs: Vec<(&str, &str)> = lines
        .iter()
        .filter_map(|line| {
            let (entry, path) = line.split_once('\t')?;
            Some((path, entry.split(' ').nth(1)?))
        })
        .collect();
    let held = contents(root, &blobs.iter().map(|(_, id)| *id).collect())?;
    blobs
        .into_iter()
        .map(|(path, id)| {
            let bytes = held.get(id).with_context(|| format!("git has no {path}"))?;
            let text =
                String::from_utf8(bytes.clone()).with_context(|| format!("{path} isn't text"))?;
            Ok((path.to_string(), text))
        })
        .collect()
}

impl Repo for Checkout<'_> {
    fn tracked(&self) -> &[String] {
        &self.tracked
    }

    fn read(&self, path: &str) -> Result<Option<String>> {
        if let Some(text) = self.staged.get(path) {
            return Ok(Some(text.clone()));
        }
        match std::fs::read_to_string(self.root.join(path)) {
            Ok(text) => Ok(Some(text)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(e).with_context(|| format!("reading {path}")),
        }
    }

    fn has(&self, path: &str) -> bool {
        self.root.join(path).is_file()
    }
}

fn git_lines(root: &Path, args: &[&str]) -> Result<Vec<String>> {
    let out = Command::new("git")
        .current_dir(root)
        .args(args)
        .output()
        .context("running git")?;
    anyhow::ensure!(out.status.success(), "git {} failed", args.join(" "));
    Ok(String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(str::to_string)
        .collect())
}

/// Cargo lockfiles to check under `--base`: those of a project whose
/// dependencies changed, and those that hold a crate of ours whose manifest
/// did, whichever project it is in.
pub fn changed_lockfiles(repo: &dyn Repo, lockfiles: &[String], changed: &[String]) -> Vec<String> {
    let policy_changed = changed.iter().any(|c| {
        c == "standards/licenses.toml"
            || c.starts_with("chores/src/licenses/")
            || c.starts_with("chores/license_rules/src/")
    });
    let projects: BTreeSet<&str> = changed
        .iter()
        .filter(|c| {
            c.ends_with("Cargo.lock")
                || c.ends_with("Cargo.toml")
                || c.ends_with("docs/licenses.toml")
        })
        .map(|c| project_of(c))
        .collect();
    let crates: BTreeSet<&str> = changed
        .iter()
        .filter(|c| c.rsplit('/').next() == Some("Cargo.toml"))
        .map(|c| lockfile::folder(c))
        .collect();
    // One whose manifests can't be read is checked, so that `cargo` says why.
    let uses_one = |lock: &str| {
        !crates.is_empty()
            && lockfile::folders(repo, lock)
                .map_or(true, |f| f.iter().any(|d| crates.contains(d.as_str())))
    };
    lockfiles
        .iter()
        .filter(|l| policy_changed || projects.contains(project_of(l)) || uses_one(l))
        .cloned()
        .collect()
}

/// The Cargo and npm lockfiles this run checks.
fn pick_lockfiles(repo: &Checkout, args: &Args) -> Result<Lockfiles> {
    let mut picked = Lockfiles::every(&repo.tracked);
    picked.offline = args.offline;
    if !args.lockfiles.is_empty() {
        picked.all = false;
        picked.cargo.retain(|l| args.lockfiles.contains(l));
        picked.npm.retain(|l| args.lockfiles.contains(l));
    } else if let Some(base) = &args.base {
        let changed = git_lines(
            repo.root,
            &["diff", "--name-only", &format!("{base}...HEAD")],
        )?;
        picked.all = false;
        picked.cargo = changed_lockfiles(repo, &picked.cargo, &changed);
    }
    Ok(picked)
}

pub fn run(root: &Path, args: &Args) -> Result<bool> {
    let audit = audit(root, args)?;
    print!("{}", render(&audit, args)?);
    Ok(audit.errors() == 0)
}

/// Runs every check `args` asks for, without printing.
fn audit(root: &Path, args: &Args) -> Result<Audit> {
    let repo = Checkout::open(root)?;
    let lockfiles = pick_lockfiles(&repo, args)?;
    license_rules::audit(&repo, &lockfiles, &mut |lock| sources::cargo(root, lock))
}

fn render(audit: &Audit, args: &Args) -> Result<String> {
    Ok(if let Some(project) = &args.notices {
        report::notices(audit, project)
    } else if args.json {
        serde_json::to_string_pretty(audit)? + "\n"
    } else if args.summary {
        report::summary(audit)
    } else {
        report::text(audit)
    })
}
