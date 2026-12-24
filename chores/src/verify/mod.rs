//! `chores verify`: the Kani proofs over risk-critical code
//! (FV rules, `standards/docs/formal-verification.md`, decision 0049).
//!
//! `setup` installs the pinned Kani; `run` proves every harness in every
//! crate a project's `docs/verification.toml` lists, one at a time, each
//! inside the FV-005 time box. The run fails when a proof fails, runs out
//! of time or doesn't run at all, when a harness sits in a crate no project
//! lists (FV-001), and when it finds no harness anywhere: a run that proved
//! nothing never reads as a pass. A listed crate with no harness yet is
//! named in the summary and doesn't fail the run; holding each crate to its
//! `floor` (FV-002) is `verify --check`, still to come
//! (`standards/issues/formal-verification-1-measure-and-run.md`).

mod crates;
mod kani;
mod report;
#[cfg(test)]
mod tests;

use std::io::Write as _;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};

use crates::Listed;
use report::Outcome;

#[derive(Debug, clap::Subcommand)]
pub enum Command {
    /// Install the pinned Kani, unless it is already the one installed.
    Setup,
    /// Prove every harness (FV-006). Exits 1 when any isn't proven.
    Run {
        /// Append the Markdown summary to this file (`$GITHUB_STEP_SUMMARY`).
        #[arg(long)]
        summary: Option<PathBuf>,
    },
}

pub fn run(root: &Path, command: &Command) -> Result<bool> {
    match command {
        Command::Setup => kani::setup().map(|()| true),
        Command::Run { summary } => {
            kani::check_version()?;
            let found = crates::find(root)?;
            let outcomes = prove(&found.listed, |c| {
                println!("Proving {} ({} harnesses)", c.path, c.harnesses);
                kani::prove(root, &c.path)
            });
            let text = report::summary(&outcomes, &found.unlisted);
            println!("\n{text}");
            if let Some(path) = summary {
                append(path, &text)?;
            }
            Ok(report::passed(&outcomes, &found.unlisted))
        }
    }
}

/// Runs `prover` on each crate that has harnesses. One crate's failure
/// never stops the others.
fn prove(
    listed: &[Listed],
    mut prover: impl FnMut(&Listed) -> Result<Vec<kani::Proof>>,
) -> Vec<Outcome> {
    listed
        .iter()
        .map(|c| Outcome {
            path: c.path.clone(),
            harnesses: c.harnesses,
            proofs: if c.harnesses == 0 {
                Ok(Vec::new())
            } else {
                prover(c).map_err(|e| format!("{e:#}"))
            },
        })
        .collect()
}

fn append(path: &Path, text: &str) -> Result<()> {
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .with_context(|| format!("opening {}", path.display()))?;
    writeln!(file, "{text}").with_context(|| format!("writing {}", path.display()))
}
