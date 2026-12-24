//! `chores system-map check`: each project's `docs/system.toml` agrees
//! with the repo (pane decision 0005, `standards/docs/system-diagrams.md`).
//!
//!   SYS-001  Every file reads, and names only parts a deploy file declares
//!            or its own `[[outside]]` entries. A `new` part may have a name
//!            nothing declares yet, for calls that are `new` too.
//!   SYS-002  A project with a file gives the `why` of every part it deploys.
//!   SYS-003  No call made today, written or a service binding, goes from
//!            the shared or product plane into the dev plane.
//!   SYS-004  A part or call with a `target` links a to-do that is there.
//!   SYS-005  Every linked decision and `surface` exists.
//!
//! A project with no file passes. The parts come from the reader pane's
//! Resources page uses, so the check and the map see the same boxes.

mod rules;
#[cfg(test)]
mod tests;

use std::path::Path;

use anyhow::{Result, anyhow};

#[derive(Debug, clap::Args)]
pub struct Args {
    #[command(subcommand)]
    pub action: Action,
}

#[derive(Debug, clap::Subcommand)]
pub enum Action {
    /// Print what is wrong (SYS-001 to SYS-005); exits 1 on any finding.
    Check,
}

/// One problem.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub rule: &'static str,
    /// The file to fix, from the repo root.
    pub file: String,
    pub message: String,
}

/// Every problem in the checkout at `root`, and a line on what was read.
fn check(root: &Path) -> Result<(Vec<Finding>, String)> {
    let read = pane_snapshot::system_map::read(root).map_err(|e| anyhow!(e))?;
    let mut findings: Vec<Finding> = read
        .bad_files
        .into_iter()
        .map(|b| Finding {
            rule: "SYS-001",
            file: b.path,
            message: b.why,
        })
        .collect();
    findings.extend(rules::check(root, &read.map)?);
    let summary = format!(
        "{} parts, {} system files",
        read.map.parts.iter().count(),
        read.map.files.len()
    );
    Ok((findings, summary))
}

/// Print the findings. Returns whether there were none.
pub fn run(root: &Path, args: &Args) -> Result<bool> {
    let Action::Check = args.action;
    let (findings, summary) = check(root)?;
    for f in &findings {
        println!("error[{}] {}: {}", f.rule, f.file, f.message);
    }
    if findings.is_empty() {
        println!("system-map: ok ({summary})");
    }
    Ok(findings.is_empty())
}
