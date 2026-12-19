//! SEC-010 and SEC-011 over the repo.
//!
//!   SEC-010  A checked project's clippy.toml (and every clippy.toml inside
//!            it) carries the effect list as standards/effects/clippy.toml
//!            has it; the baseline names only projects that exist and don't
//!            carry it yet.
//!   SEC-011  A checked project declares each effect on the item that has
//!            it: `#[expect(clippy::disallowed_methods, reason = "...")]`
//!            (or `disallowed_types`), never `allow` (which stays quiet
//!            once the effect is gone), never without a reason, never a
//!            crate- or module-wide `#![...]`, and no Cargo.toml, mise.toml
//!            or shared task file turns the two lints down.

use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use anyhow::{Context, Result};
use serde::Serialize;

use super::block::{extract, render_block};
use super::{BASELINE, LIST, Projects};

/// One problem.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Finding {
    pub code: &'static str,
    /// The file, from the repo root, with `:line` when there is one.
    pub place: String,
    pub message: String,
}

fn finding(code: &'static str, place: impl Into<String>, message: impl Into<String>) -> Finding {
    Finding {
        code,
        place: place.into(),
        message: message.into(),
    }
}

/// Check the repo at `root`.
pub fn check(root: &Path, projects: &Projects) -> Result<Vec<Finding>> {
    let list = fs::read_to_string(root.join(LIST)).with_context(|| format!("reading {LIST}"))?;
    let block = render_block(&list);
    let read = |file: &str| fs::read_to_string(root.join(file)).ok();
    let mut out = check_configs(projects, &block, &read);
    for file in &projects.sources {
        if projects.is_checked(file)
            && let Some(text) = read(file)
        {
            out.extend(check_source(file, &text));
        }
    }
    let manifests = projects
        .manifests
        .iter()
        .filter(|f| projects.is_checked(f))
        .chain(projects.tasks.iter());
    for file in manifests {
        if let Some(text) = read(file) {
            out.extend(check_manifest(file, &text));
        }
    }
    Ok(out)
}

/// SEC-010 for the clippy.toml files and the baseline.
pub fn check_configs(
    projects: &Projects,
    block: &str,
    read: &dyn Fn(&str) -> Option<String>,
) -> Vec<Finding> {
    let mut out = Vec::new();
    for file in projects.config_files() {
        let message = match read(&file) {
            None => "missing: run `chores effects --sync`".to_string(),
            Some(text) => match extract(&text) {
                None => "has no effect list: run `chores effects --sync`".to_string(),
                Some(found) if found != block => format!(
                    "its effect list differs from {LIST}: run `chores effects --sync` (edit the \
                     shared list, never the copy)"
                ),
                Some(_) => continue,
            },
        };
        out.push(finding("SEC-010", file, message));
    }
    for dir in &projects.baseline {
        if !projects.all.contains(dir) {
            out.push(finding(
                "SEC-010",
                BASELINE,
                format!("`{dir}` is not a Rust project (no tracked Cargo.lock): delete it"),
            ));
        } else if read(&format!("{dir}/clippy.toml")).is_some_and(|t| extract(&t).is_some()) {
            out.push(finding(
                "SEC-010",
                BASELINE,
                format!("`{dir}` carries the effect list now: delete it from the baseline"),
            ));
        }
    }
    out
}

/// SEC-011 in one Rust file.
pub fn check_source(file: &str, text: &str) -> Vec<Finding> {
    let mut out = Vec::new();
    for lint in ["clippy::disallowed_methods", "clippy::disallowed_types"] {
        for (at, _) in text.match_indices(lint) {
            let line_start = text[..at].rfind('\n').map_or(0, |i| i + 1);
            if text[line_start..at].trim_start().starts_with("//") {
                continue;
            }
            let opener = match (text[..at].rfind("#["), text[..at].rfind("#![")) {
                (Some(a), Some(b)) => a.max(b),
                (a, b) => a.or(b).unwrap_or(0),
            };
            let close = text[at..].find(")]").map_or(text.len(), |i| at + i);
            let attr = &text[opener..close];
            let place = format!("{file}:{}", text[..at].matches('\n').count() + 1);
            let problem = if attr.starts_with("#![") {
                Some(
                    "a crate- or module-wide `#![...]` hides every effect below it: put `#[expect]` on each item that has one",
                )
            } else if !attr.contains("expect(") {
                Some("use `expect`, not `allow`, so the line goes when the effect does")
            } else if !attr.contains("reason") {
                Some("say why: `reason = \"...\"`")
            } else {
                None
            };
            if let Some(problem) = problem {
                out.push(finding("SEC-011", place, format!("`{lint}`: {problem}")));
            }
        }
    }
    out
}

/// SEC-011 in a Cargo.toml, mise.toml or shared task file.
pub fn check_manifest(file: &str, text: &str) -> Vec<Finding> {
    text.lines()
        .enumerate()
        .filter(|(_, l)| !l.trim_start().starts_with('#'))
        .filter(|(_, l)| {
            [
                "disallowed_methods",
                "disallowed-methods",
                "disallowed_types",
                "disallowed-types",
            ]
            .iter()
            .any(|lint| l.contains(lint))
        })
        .map(|(i, _)| {
            finding(
                "SEC-011",
                format!("{file}:{}", i + 1),
                "sets the level of an effect lint: leave `disallowed_methods` and \
                 `disallowed_types` at their default, so CI's `-D warnings` fails on them",
            )
        })
        .collect()
}

/// The findings as audit lines.
pub fn render(findings: &[Finding], projects: &Projects) -> String {
    let mut out = String::new();
    for f in findings {
        let _ = writeln!(
            out,
            "error[{}]: {}: {} (standards/docs/security.md#checks)",
            f.code, f.place, f.message
        );
    }
    if findings.is_empty() {
        let _ = writeln!(
            out,
            "effects: {} Rust projects declare their side effects ({} left in {BASELINE})",
            projects.checked().count(),
            projects.baseline.len()
        );
    }
    out
}
