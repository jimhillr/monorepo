//! `chores spelling`: the spell check (SPL rules in
//! standards/docs/spelling.md). Text we write is American English (Jim,
//! 2026-12-08: Blue Eel used the British spelling of "practice").
//!
//! It runs [typos](https://github.com/crate-ci/typos) over the repo with
//! the root `.typos.toml` (US locale, plus the British forms typos lets
//! through), then applies each top-level project's own
//! `<project>/docs/spelling.toml`:
//!
//!   SPL-001  A misspelling or a British spelling. An error, unless the
//!            project's file sets `pending` (still being cleaned up), when
//!            it is a warning.
//!   SPL-002  A project's `docs/spelling.toml` doesn't parse.
//!   SPL-003  A project sets `pending` but has no findings left: delete
//!            the line, so new findings fail. A warning.
//!   SPL-004  typos isn't installed and can't be fetched: a warning outside
//!            CI, an error in CI.

mod project;
mod typos;

#[cfg(test)]
mod tests;

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;

use anyhow::Result;
use serde::Serialize;

pub use project::ProjectWords;
pub use typos::Typo;

#[derive(Debug, clap::Args)]
pub struct Args {
    /// Print JSON instead of text.
    #[arg(long)]
    pub json: bool,
    /// Print every finding, also those of projects still `pending`
    /// (by default those are counted per project).
    #[arg(long)]
    pub all: bool,
    /// Check only these top-level projects (directory names).
    pub projects: Vec<String>,
}

/// The project a path belongs to: its top-level directory, or `.` for a
/// file at the repo root.
pub fn project_of(path: &str) -> &str {
    let path = path.strip_prefix("./").unwrap_or(path);
    path.split_once('/').map_or(".", |(top, _)| top)
}

/// The check's result.
#[derive(Debug, Default, Serialize, PartialEq, Eq)]
pub struct Report {
    /// Findings that fail the check (SPL-001 errors).
    pub errors: Vec<Typo>,
    /// Findings in projects still `pending`, by project (SPL-001 warnings).
    pub pending: BTreeMap<String, Vec<Typo>>,
    /// Projects that set `pending` but are clean (SPL-003).
    pub clean_but_pending: Vec<String>,
    /// Projects whose `docs/spelling.toml` doesn't parse (SPL-002).
    pub broken: Vec<String>,
}

impl Report {
    pub fn ok(&self) -> bool {
        self.errors.is_empty() && self.broken.is_empty()
    }
}

/// Sort typos found into the report, using each project's words.
pub fn classify(found: Vec<Typo>, projects: &BTreeMap<String, ProjectWords>) -> Report {
    let mut report = Report::default();
    for typo in found {
        let name = project_of(&typo.path).to_string();
        let words = projects.get(&name);
        if words.is_some_and(|w| w.allows(&typo.word)) {
            continue;
        }
        if words.is_some_and(|w| w.pending.is_some()) {
            report.pending.entry(name).or_default().push(typo);
        } else {
            report.errors.push(typo);
        }
    }
    for (name, words) in projects {
        if words.broken {
            report.broken.push(name.clone());
        } else if words.pending.is_some() && !report.pending.contains_key(name) {
            report.clean_but_pending.push(name.clone());
        }
    }
    report
}

fn line(out: &mut String, level: &str, t: &Typo) {
    let fix = t.corrections.join(" or ");
    let _ = writeln!(
        out,
        "{level}[SPL-001] {}:{}: `{}` should be `{fix}`",
        t.path, t.line_num, t.word
    );
}

/// The report as audit lines.
pub fn render(report: &Report, all: bool) -> String {
    let mut out = String::new();
    for t in &report.errors {
        line(&mut out, "error", t);
    }
    for (name, typos) in &report.pending {
        if all {
            for t in typos {
                line(&mut out, "warning", t);
            }
        } else {
            let _ = writeln!(
                out,
                "warning[SPL-001] {name}: {} spelling finding(s) still to fix \
                 (`chores spelling --all {name}` lists them)",
                typos.len()
            );
        }
    }
    for name in &report.broken {
        let _ = writeln!(
            out,
            "error[SPL-002] {name}/docs/spelling.toml doesn't parse"
        );
    }
    for name in &report.clean_but_pending {
        let _ = writeln!(
            out,
            "warning[SPL-003] {name} has no spelling findings left: delete `pending` \
             from {name}/docs/spelling.toml"
        );
    }
    if !report.errors.is_empty() {
        let _ = writeln!(
            out,
            "spelling: fix the spelling (American English), or add a word used on \
             purpose to the project's docs/spelling.toml (standards/docs/spelling.md)"
        );
    }
    let _ = writeln!(
        out,
        "spelling: {} error(s), {} pending project(s)",
        report.errors.len() + report.broken.len(),
        report.pending.len()
    );
    out
}

/// Run the check. Returns whether it passed.
pub fn run(root: &Path, args: &Args) -> Result<bool> {
    let Some(found) = typos::run(root, &args.projects)? else {
        return Ok(typos::missing_is_ok());
    };
    let projects = project::load_all(root, &args.projects)?;
    let report = classify(found, &projects);
    if args.json {
        println!("{}", serde_json::to_string_pretty(&report)?);
    } else {
        print!("{}", render(&report, args.all));
    }
    Ok(report.ok())
}
