//! `chores licenses`: LIC-001 to LIC-007, the license audit
//! (standards/docs/licenses.md). Every third-party crate and npm package in
//! a tracked lockfile, and every vendored asset (fonts), must carry a
//! license `standards/licenses.toml` allows, and the command says what we
//! owe for what we ship (a notice, a NOTICE file, source), the input for
//! each app's third-party notices.
//!
//! The rules are `license_rules`, which the daily audit on the job runner
//! (`operate/job_runner`) shares. Crate licenses come from `cargo metadata`
//! here, which needs crates.io the first time; `--offline` skips the Cargo
//! lockfiles (the audit and hooks use it), and the All Licenses workflow
//! runs the rest on every PR that changes dependencies.

#[cfg(test)]
mod run_tests;
mod sources;
#[cfg(test)]
mod tests;

use std::collections::BTreeSet;
use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result};
use license_rules::audit::project_of;
use license_rules::{Audit, Lockfiles, Repo, report};

#[derive(Debug, clap::Args)]
pub struct Args {
    /// Skip the Cargo lockfiles (they need crates.io); check npm lockfiles,
    /// assets and the config files only.
    #[arg(long)]
    pub offline: bool,
    /// Check only Cargo lockfiles in projects whose dependencies or
    /// docs/licenses.toml changed since this git ref (all of them when the
    /// policy changed).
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
}

impl Repo for Checkout<'_> {
    fn tracked(&self) -> &[String] {
        &self.tracked
    }

    fn read(&self, path: &str) -> Result<Option<String>> {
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

/// Cargo lockfiles to check under `--base`.
pub fn changed_lockfiles(lockfiles: &[String], changed: &[String]) -> Vec<String> {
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
    lockfiles
        .iter()
        .filter(|l| policy_changed || projects.contains(project_of(l)))
        .cloned()
        .collect()
}

/// The Cargo and npm lockfiles this run checks.
fn pick_lockfiles(root: &Path, tracked: &[String], args: &Args) -> Result<Lockfiles> {
    let mut picked = Lockfiles::every(tracked);
    picked.offline = args.offline;
    if !args.lockfiles.is_empty() {
        picked.all = false;
        picked.cargo.retain(|l| args.lockfiles.contains(l));
        picked.npm.retain(|l| args.lockfiles.contains(l));
    } else if let Some(base) = &args.base {
        let changed = git_lines(root, &["diff", "--name-only", &format!("{base}...HEAD")])?;
        picked.all = false;
        picked.cargo = changed_lockfiles(&picked.cargo, &changed);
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
    let tracked = git_lines(root, &["ls-files"])?;
    let lockfiles = pick_lockfiles(root, &tracked, args)?;
    let repo = Checkout { root, tracked };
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
