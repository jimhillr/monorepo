//! `chores licenses`: LIC-001 to LIC-006, the license audit
//! (standards/docs/licenses.md). Every third-party crate and npm package in
//! a tracked lockfile, and every vendored asset (fonts), must carry a
//! license `standards/licenses.toml` allows, and the command says what we
//! owe for what we ship (a notice, a NOTICE file, source), the input for
//! each app's third-party notices.
//!
//! Crate licenses come from `cargo metadata`, which needs crates.io the
//! first time; `--offline` skips the Cargo lockfiles (the audit and hooks
//! use it), and the All Licenses workflow runs the whole thing on every PR
//! that changes dependencies and weekly.

mod assets;
mod policy;
mod report;
#[cfg(test)]
mod run_tests;
mod sources;
mod spdx;
#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result};
use serde::Serialize;

use policy::{Owes, Policy, ProjectFile};
use sources::Package;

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

/// One problem.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Finding {
    pub code: &'static str,
    pub error: bool,
    pub project: String,
    pub what: String,
    pub message: String,
}

/// One package or asset that passed, with what it owes.
#[derive(Debug, Clone, Serialize)]
pub struct Entry {
    pub project: String,
    pub source: String,
    pub ecosystem: &'static str,
    pub name: String,
    pub version: String,
    pub license: String,
    pub shipped: bool,
    pub owes: Owes,
}

#[derive(Debug, Default, Serialize)]
pub struct Audit {
    pub entries: Vec<Entry>,
    pub findings: Vec<Finding>,
    pub skipped: Vec<String>,
}

impl Audit {
    fn warn(&mut self, code: &'static str, project: &str, what: &str, message: String) {
        self.find(code, project, what, message);
        if let Some(last) = self.findings.last_mut() {
            last.error = false;
        }
    }

    fn find(&mut self, code: &'static str, project: &str, what: &str, message: String) {
        self.findings.push(Finding {
            code,
            error: code != "LIC-005",
            project: project.to_string(),
            what: what.to_string(),
            message,
        });
    }

    pub fn errors(&self) -> usize {
        self.findings.iter().filter(|f| f.error).count()
    }
}

/// The top-level folder a tracked path belongs to.
fn project_of(path: &str) -> &str {
    path.split_once('/').map_or(".", |(p, _)| p)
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
    let policy_changed = changed
        .iter()
        .any(|c| c == "standards/licenses.toml" || c.starts_with("chores/src/licenses/"));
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

/// What one run reads: the policy, the tracked files and each project's
/// `docs/licenses.toml`.
struct Ctx<'a> {
    root: &'a Path,
    policy: Policy,
    tracked: Vec<String>,
    files: BTreeMap<String, ProjectFile>,
}

impl Ctx<'_> {
    fn file(&self, project: &str) -> &ProjectFile {
        static EMPTY: ProjectFile = ProjectFile {
            asset: Vec::new(),
            exception: Vec::new(),
        };
        self.files.get(project).unwrap_or(&EMPTY)
    }
}

/// The Cargo and npm lockfiles this run checks.
fn pick_lockfiles(
    root: &Path,
    tracked: &[String],
    args: &Args,
) -> Result<(Vec<String>, Vec<String>)> {
    let cargo: Vec<String> = tracked
        .iter()
        .filter(|t| *t == "Cargo.lock" || t.ends_with("/Cargo.lock"))
        .cloned()
        .collect();
    let npm: Vec<String> = tracked
        .iter()
        .filter(|t| t.ends_with("package-lock.json"))
        .cloned()
        .collect();
    if !args.lockfiles.is_empty() {
        let pick = |list: Vec<String>| {
            list.into_iter()
                .filter(|l| args.lockfiles.contains(l))
                .collect::<Vec<_>>()
        };
        return Ok((pick(cargo), pick(npm)));
    }
    if let Some(base) = &args.base {
        let changed = git_lines(root, &["diff", "--name-only", &format!("{base}...HEAD")])?;
        return Ok((changed_lockfiles(&cargo, &changed), npm));
    }
    Ok((cargo, npm))
}

/// Loads every project file a run may need (LIC-004 on a bad one).
fn load_files(audit: &mut Audit, ctx: &mut Ctx, lockfiles: &[&String]) {
    let mut projects: BTreeSet<String> = ctx
        .tracked
        .iter()
        .filter(|t| t.ends_with("/docs/licenses.toml") || assets::is_asset(&ctx.policy, t))
        .map(|t| project_of(t).to_string())
        .collect();
    projects.extend(lockfiles.iter().map(|l| project_of(l).to_string()));
    for p in projects {
        let file = ProjectFile::load(ctx.root, &p).unwrap_or_else(|e| {
            audit.find("LIC-004", &p, "docs/licenses.toml", format!("{e:#}"));
            ProjectFile::default()
        });
        ctx.files.insert(p, file);
    }
}

pub fn run(root: &Path, args: &Args) -> Result<bool> {
    let audit = audit(root, args)?;
    print!("{}", render(&audit, args)?);
    Ok(audit.errors() == 0)
}

/// Runs every check `args` asks for, without printing.
fn audit(root: &Path, args: &Args) -> Result<Audit> {
    let tracked = git_lines(root, &["ls-files"])?;
    let (cargo, npm) = pick_lockfiles(root, &tracked, args)?;
    let mut ctx = Ctx {
        root,
        policy: Policy::load(root)?,
        tracked,
        files: BTreeMap::new(),
    };
    let mut audit = Audit::default();
    load_files(
        &mut audit,
        &mut ctx,
        &cargo.iter().chain(&npm).collect::<Vec<_>>(),
    );

    let mut seen: BTreeSet<(String, String)> = BTreeSet::new();
    if args.offline {
        audit.skipped.clone_from(&cargo);
    } else {
        for lock in &cargo {
            let pkgs = sources::cargo(root, lock)
                .map_err(|e| anyhow::anyhow!("couldn't read crate licenses: {e:#}"));
            check_lockfile(&mut audit, &ctx, lock, pkgs, &mut seen);
        }
    }
    for lock in &npm {
        let text =
            std::fs::read_to_string(root.join(lock)).with_context(|| format!("reading {lock}"))?;
        check_lockfile(&mut audit, &ctx, lock, sources::npm(&text), &mut seen);
    }
    check_assets(&mut audit, &ctx);
    if !args.offline && args.lockfiles.is_empty() && args.base.is_none() {
        stale_exceptions(&mut audit, &ctx, &seen);
    }
    Ok(audit)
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

/// LIC-005: exceptions for packages no lockfile has any more.
fn stale_exceptions(audit: &mut Audit, ctx: &Ctx, seen: &BTreeSet<(String, String)>) {
    for (project, file) in &ctx.files {
        for e in &file.exception {
            if !seen.contains(&(project.clone(), e.package.clone())) {
                let msg = "exception names a package no lockfile in the project has; remove it"
                    .to_string();
                audit.find("LIC-005", project, &e.package, msg);
            }
        }
    }
}

fn check_lockfile(
    audit: &mut Audit,
    ctx: &Ctx,
    lock: &str,
    pkgs: Result<Vec<Package>>,
    seen: &mut BTreeSet<(String, String)>,
) {
    let project = project_of(lock);
    match pkgs {
        Ok(pkgs) => {
            for p in &pkgs {
                seen.insert((project.to_string(), p.name.clone()));
                check_package(audit, ctx, project, lock, p);
            }
        }
        Err(e) => audit.find("LIC-006", project, lock, format!("{e:#}")),
    }
}

fn check_package(audit: &mut Audit, ctx: &Ctx, project: &str, lock: &str, p: &Package) {
    let what = format!("{lock}: {}@{}", p.name, p.version);
    let exception = ctx.file(project).exception(&p.name, &p.version);
    if exception.is_some_and(|e| e.reason.trim().is_empty()) {
        audit.find(
            "LIC-004",
            project,
            &what,
            "its [[exception]] gives no reason".into(),
        );
    }
    let (license, approved) = match (exception, &p.license) {
        (Some(e), _) => (e.license.clone(), e.approved.is_some()),
        (None, Some(l)) => (l.clone(), false),
        (None, None) => {
            let msg = format!(
                "declares no license; read its license file and add an [[exception]] to {project}/docs/licenses.toml"
            );
            audit.find("LIC-002", project, &what, msg);
            return;
        }
    };
    let (code, msg) = match judge(&ctx.policy, &license, approved) {
        Ok(owes) => {
            audit.entries.push(Entry {
                project: project.to_string(),
                source: lock.to_string(),
                ecosystem: p.ecosystem,
                name: p.name.clone(),
                version: p.version.clone(),
                license,
                shipped: p.shipped,
                owes,
            });
            return;
        }
        Err(found) => found,
    };
    let pending = exception
        .and_then(|e| e.pending.as_deref())
        .filter(|issue| ctx.root.join(project).join(issue).is_file());
    match pending {
        Some(issue) => audit.warn(
            code,
            project,
            &what,
            format!("{msg} (pending: {project}/{issue} removes it)"),
        ),
        None => audit.find(code, project, &what, msg),
    }
}

/// What a license owes, or the finding when it can't be used.
pub fn judge(
    policy: &Policy,
    license: &str,
    approved: bool,
) -> std::result::Result<Owes, (&'static str, String)> {
    let Some(expr) = spdx::parse(license) else {
        return Err((
            "LIC-002",
            format!(
                "`{license}` isn't an SPDX license expression; add an [[exception]] naming the real license"
            ),
        ));
    };
    match spdx::cheapest(&expr, &|id| policy.owes(id)) {
        Some(owes) => Ok(owes),
        // Jim approved an exception: owe at least a notice.
        None if approved => Ok(Owes::Notice),
        None => Err((
            "LIC-001",
            format!(
                "`{license}` isn't allowed by standards/licenses.toml; replace the dependency, or ask Jim for an approved [[exception]]"
            ),
        )),
    }
}

fn check_assets(audit: &mut Audit, ctx: &Ctx) {
    for path in ctx
        .tracked
        .iter()
        .filter(|t| assets::is_asset(&ctx.policy, t))
    {
        let project = project_of(path);
        let rel = path.strip_prefix(&format!("{project}/")).unwrap_or(path);
        let Some(asset) = assets::claim(&ctx.file(project).asset, rel) else {
            audit.find("LIC-003", project, path, format!("no [[asset]] in {project}/docs/licenses.toml claims this file; name it, its license, source and license file"));
            continue;
        };
        match judge(&ctx.policy, &asset.license, false) {
            Ok(owes) => audit.entries.push(Entry {
                project: project.to_string(),
                source: path.clone(),
                ecosystem: "asset",
                name: asset.name.clone(),
                version: String::new(),
                license: asset.license.clone(),
                shipped: true,
                owes,
            }),
            Err((code, msg)) => audit.find(code, project, path, msg),
        }
    }
    for (project, file) in &ctx.files {
        for asset in &file.asset {
            let owes = judge(&ctx.policy, &asset.license, false).ok();
            for (code, msg) in assets::entry_problems(ctx.root, project, asset, &ctx.tracked, owes)
            {
                audit.find(code, project, "docs/licenses.toml", msg);
            }
        }
    }
}
