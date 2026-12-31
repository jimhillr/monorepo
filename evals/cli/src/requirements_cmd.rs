//! `evals requirements`: the commands that write requirement files.

use std::path::PathBuf;

use anyhow::Result;
use clap::Subcommand;
use evals_model::Priority;

use crate::requirements::{New, new};
use crate::split::split;

#[derive(Subcommand)]
pub enum RequirementsCommand {
    /// Write the file of a project's next requirement,
    /// <project>/docs/requirements/<ID>.md. Jim approves its PR.
    New {
        /// The top-level project directory, such as `cookbook`.
        project: String,
        /// One short sentence in the user's terms: what holds.
        #[arg(long)]
        title: String,
        /// `must`, `should` or `could`.
        #[arg(long, value_parser = priority)]
        priority: Priority,
        /// Who needs it and why. Left out, write it in the file.
        #[arg(long, default_value = "")]
        why: String,
        /// What "met" means. Left out, write it in the file.
        #[arg(long, default_value = "")]
        accept: String,
        /// Repo root. Defaults as for `check`.
        #[arg(long)]
        root: Option<PathBuf>,
    },
    /// Move a project from docs/requirements.md to one file per requirement
    /// (standards decision 0054). Writes nothing unless the files read back
    /// as the same requirements.
    Split {
        /// The top-level project directory, such as `cookbook`.
        project: String,
        /// Only compare the new files with the old one, for the PR
        /// description. Before the split it tries it without writing.
        #[arg(long)]
        check: bool,
        /// With --check on a project already split, the commit that still
        /// has the old file.
        #[arg(long, default_value = "origin/main")]
        from: String,
        /// Repo root. Defaults as for `check`.
        #[arg(long)]
        root: Option<PathBuf>,
    },
}

fn priority(word: &str) -> Result<Priority, String> {
    Priority::parse(word).ok_or_else(|| "expected must, should or could".to_string())
}

impl RequirementsCommand {
    /// Runs the command and returns what to print.
    pub fn run(self) -> Result<String> {
        match self {
            Self::New {
                project,
                title,
                priority,
                why,
                accept,
                root,
            } => {
                let root = crate::resolve_root(root)?;
                let asked = New {
                    title: &title,
                    priority,
                    why: &why,
                    accept: &accept,
                    added: chrono::Utc::now().date_naive(),
                };
                new(&root, &project, &asked).map(|path| format!("evals: wrote {path}\n"))
            }
            Self::Split {
                project,
                check,
                from,
                root,
            } => split(&crate::resolve_root(root)?, &project, check, &from),
        }
    }
}
