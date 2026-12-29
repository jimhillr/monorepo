//! The whole audit over one [`Repo`]: every package in the lockfiles it is
//! given and every vendored asset, against the policy.

use std::collections::{BTreeMap, BTreeSet};

use anyhow::{Context as _, Result};
use serde::Serialize;

use crate::policy::{Exception, Owes, Policy, ProjectFile};
use crate::{Package, Repo, assets, built, lockfile, npm, spdx};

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
pub fn project_of(path: &str) -> &str {
    path.split_once('/').map_or(".", |(p, _)| p)
}

/// Which lockfiles one run reads.
#[derive(Debug, Clone, Default)]
pub struct Lockfiles {
    pub cargo: Vec<String>,
    pub npm: Vec<String>,
    /// Don't read the licenses in the `cargo` ones, and say so. Whether each
    /// is up to date (LIC-006) is still checked.
    pub offline: bool,
    /// These are every lockfile in the repo, so an exception no package in
    /// them needs is stale.
    pub all: bool,
}

impl Lockfiles {
    /// Every lockfile among `tracked`.
    #[must_use]
    pub fn every(tracked: &[String]) -> Self {
        let named = |name: &str| {
            tracked
                .iter()
                .filter(|t| t.rsplit('/').next() == Some(name))
                .cloned()
                .collect()
        };
        Self {
            cargo: named("Cargo.lock"),
            npm: named("package-lock.json"),
            offline: false,
            all: true,
        }
    }
}

/// What one run reads: the files, the policy and each project's
/// `docs/licenses.toml`.
struct Ctx<'a> {
    repo: &'a dyn Repo,
    policy: Policy,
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

/// Loads every project file a run may need (LIC-004 on a bad one).
fn load_files(audit: &mut Audit, ctx: &mut Ctx, lockfiles: &[&String]) {
    let mut projects: BTreeSet<String> = ctx
        .repo
        .tracked()
        .iter()
        .filter(|t| t.ends_with("/docs/licenses.toml") || assets::is_asset(&ctx.policy, t))
        .map(|t| project_of(t).to_string())
        .collect();
    projects.extend(lockfiles.iter().map(|l| project_of(l).to_string()));
    for p in projects {
        let file = ProjectFile::load(ctx.repo, &p).unwrap_or_else(|e| {
            audit.find("LIC-004", &p, "docs/licenses.toml", format!("{e:#}"));
            ProjectFile::default()
        });
        ctx.files.insert(p, file);
    }
}

/// Runs every check on `lockfiles` and on every vendored asset. `cargo`
/// answers the third-party packages of the `Cargo.lock` at a path.
///
/// # Errors
///
/// When the policy or an npm lockfile can't be read. A `Cargo.lock` that
/// can't be is a finding (LIC-006).
pub fn audit(
    repo: &dyn Repo,
    lockfiles: &Lockfiles,
    cargo: &mut dyn FnMut(&str) -> Result<Vec<Package>>,
) -> Result<Audit> {
    let mut ctx = Ctx {
        repo,
        policy: Policy::load(repo)?,
        files: BTreeMap::new(),
    };
    let mut audit = Audit::default();
    let both: Vec<&String> = lockfiles.cargo.iter().chain(&lockfiles.npm).collect();
    load_files(&mut audit, &mut ctx, &both);

    let mut seen: BTreeSet<(String, String)> = BTreeSet::new();
    if lockfiles.offline {
        audit.skipped.clone_from(&lockfiles.cargo);
        for lock in &lockfiles.cargo {
            if let Err(e) = lockfile::read(repo, lock) {
                audit.find("LIC-006", project_of(lock), lock, format!("{e:#}"));
            }
        }
    } else {
        for lock in &lockfiles.cargo {
            let pkgs =
                cargo(lock).map_err(|e| anyhow::anyhow!("couldn't read crate licenses: {e:#}"));
            check_lockfile(&mut audit, &ctx, lock, pkgs, &mut seen);
        }
    }
    for lock in &lockfiles.npm {
        let text = repo
            .read(lock)?
            .with_context(|| format!("reading {lock}: no such file"))?;
        check_lockfile(&mut audit, &ctx, lock, npm::packages(&text), &mut seen);
    }
    check_assets(&mut audit, &ctx);
    fuzzing_stays_off(&mut audit, &ctx)?;
    if lockfiles.all && !lockfiles.offline {
        stale_exceptions(&mut audit, &ctx, &seen);
    }
    Ok(audit)
}

/// LIC-007: no build turns on what an approved package is only there for.
fn fuzzing_stays_off(audit: &mut Audit, ctx: &Ctx) -> Result<()> {
    let relied_on = |f: &ProjectFile| f.exception.iter().any(|e| e.never_built);
    if !ctx.files.values().any(relied_on) {
        return Ok(());
    }
    for path in built::turned_on(ctx.repo)? {
        let msg =
            "turns on cfg(fuzzing), which would build in packages we may only keep in a lockfile";
        audit.find("LIC-007", project_of(&path), &path, msg.to_string());
    }
    Ok(())
}

/// Why a package the policy doesn't allow, but Jim approved, can't be used
/// the way it is (LIC-007).
fn misused(e: &Exception, p: &Package) -> Option<String> {
    if !e.never_built {
        return Some(format!(
            "`{}` is approved only for a package nothing we build holds; say `never_built = true` in its [[exception]], or ask Jim to add the license to standards/licenses.toml",
            e.license
        ));
    }
    (!p.built_by.is_empty()).then(|| {
        format!(
            "`{}` is approved only while nothing we build holds it, and now {} builds it in; take that out, or ask Jim to allow the license and ship its notice",
            e.license,
            p.built_by.join(", ")
        )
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
    // Approved, and not a license the policy allows anyway.
    let only_approved = approved && judge(&ctx.policy, &license, false).is_err();
    if let Some(e) = exception.filter(|_| only_approved)
        && let Some(msg) = misused(e, p)
    {
        audit.find("LIC-007", project, &what, msg);
        return;
    }
    let (code, msg) = match judge(&ctx.policy, &license, approved) {
        Ok(owes) => {
            audit.entries.push(Entry {
                project: project.to_string(),
                source: lock.to_string(),
                ecosystem: p.ecosystem,
                name: p.name.clone(),
                version: p.version.clone(),
                license,
                shipped: p.shipped && !only_approved,
                owes,
            });
            return;
        }
        Err(found) => found,
    };
    let pending = exception
        .and_then(|e| e.pending.as_deref())
        .filter(|issue| ctx.repo.has(&format!("{project}/{issue}")));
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
        .repo
        .tracked()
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
            for (code, msg) in assets::entry_problems(ctx.repo, project, asset, owes) {
                audit.find(code, project, "docs/licenses.toml", msg);
            }
        }
    }
}
