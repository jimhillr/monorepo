//! The command line. Each subcommand group has its own module so parallel
//! changes don't collide on one big `match` (AGENTS.md, "Small files").

pub mod art;

use anyhow::Result;
use clap::{Parser, Subcommand};

/// The Psy-Ents admin CLI.
#[derive(Debug, Parser)]
#[command(name = "psy-ents", version, about)]
pub struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// The version 4 art pipeline (`psy_ents` decision 0002).
    #[command(subcommand)]
    Art(art::Art),
}

impl Cli {
    /// Run the chosen subcommand.
    ///
    /// # Errors
    ///
    /// Whatever the subcommand reports.
    pub fn run(self) -> Result<()> {
        match self.command {
            Command::Art(art) => art.run(),
        }
    }
}
