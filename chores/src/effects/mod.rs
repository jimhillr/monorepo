//! `chores effects`: every side effect in our Rust code is declared and
//! seen in review (SEC-010 and SEC-011; layer 1 of
//! risk/docs/plans/2026-12-side-effect-guards.md).
//!
//! standards/effects/clippy.toml lists the APIs through which code acts on
//! the world (files, environment, processes, network, the JavaScript
//! escape hatches of wasm). Clippy's `disallowed_methods` and
//! `disallowed_types` then fail CI on any call to one, unless the function
//! that makes it says why with
//! `#[expect(clippy::disallowed_methods, reason = "...")]`.
//!
//!   `chores effects`         SEC-010 and SEC-011 over the repo (the audit).
//!   `chores effects --sync`  copy the list into each project's clippy.toml.
//!   `chores effects --base origin/main [--labels FILE]`  the effect sites a
//!            branch adds or removes, as Markdown for the PR's Security
//!            summary; writes `needs-human` to FILE when it adds one or
//!            weakens the check.
//!
//! Projects not checked yet are in standards/effects/baseline.toml, which
//! only shrinks.

mod block;
mod check;
mod diff;
mod projects;
#[cfg(test)]
mod tests;

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};

pub use block::{merge, render_block};
pub use check::{check, render};
pub use diff::parse_diff;
pub use projects::Projects;

/// The shared effect list.
pub const LIST: &str = "standards/effects/clippy.toml";
/// Projects whose clippy.toml doesn't carry the list yet.
pub const BASELINE: &str = "standards/effects/baseline.toml";

#[derive(Debug, clap::Args)]
pub struct Args {
    /// Write the effect list into the clippy.toml of every checked
    /// project (and every clippy.toml below one) instead of checking.
    #[arg(long, conflicts_with = "base")]
    pub sync: bool,
    /// List the effect sites added or removed since this ref (its merge
    /// base with HEAD, against the working tree) instead of checking.
    #[arg(long)]
    pub base: Option<String>,
    /// With `--base`: append `needs-human` to this file when the branch
    /// adds an effect site or weakens the check.
    #[arg(long, requires = "base")]
    pub labels: Option<PathBuf>,
}

/// Run the command. Returns whether it passed.
pub fn run(root: &Path, args: &Args) -> Result<bool> {
    let projects = Projects::load(root)?;
    if let Some(base) = &args.base {
        let text = diff::git_diff(root, base)?;
        let report = parse_diff(&text, &projects);
        print!("{}", report.render());
        if let Some(path) = &args.labels
            && report.needs_human()
        {
            let mut labels = fs::read_to_string(path).unwrap_or_default();
            if !labels.is_empty() && !labels.ends_with('\n') {
                labels.push('\n');
            }
            labels.push_str("needs-human\n");
            fs::write(path, labels).with_context(|| format!("writing {}", path.display()))?;
        }
        return Ok(true);
    }
    if args.sync {
        let written = sync(root, &projects)?;
        println!("effects: wrote the effect list into {written} clippy.toml files");
        return Ok(true);
    }
    let findings = check(root, &projects)?;
    print!("{}", render(&findings, &projects));
    Ok(findings.is_empty())
}

/// Write the block into every clippy.toml a checked project needs.
/// Returns how many files changed.
fn sync(root: &Path, projects: &Projects) -> Result<usize> {
    let list = fs::read_to_string(root.join(LIST)).with_context(|| format!("reading {LIST}"))?;
    let block = render_block(&list);
    let mut written = 0;
    for file in projects.config_files() {
        let path = root.join(&file);
        let old = fs::read_to_string(&path).unwrap_or_default();
        let new = merge(&old, &block).with_context(|| format!("updating {file}"))?;
        if new != old {
            fs::write(&path, new).with_context(|| format!("writing {file}"))?;
            written += 1;
        }
    }
    Ok(written)
}

/// Whether `file` has the extension `ext` (without the dot).
fn has_ext(file: &str, ext: &str) -> bool {
    Path::new(file).extension().is_some_and(|e| e == ext)
}
