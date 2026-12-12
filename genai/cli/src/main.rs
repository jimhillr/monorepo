//! The `genai` admin CLI: validate agent profiles, compute six-day credit
//! pacing, and bootstrap multi-vendor orchestration sessions.

mod agents_cmd;
mod bootstrap_cmd;
mod bootstrap_inventory;
mod pace_cmd;
mod repo;
#[cfg(test)]
mod test_git;

use std::path::PathBuf;
use std::process::ExitCode;

use anyhow::Result;
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(
    name = "genai",
    about = "Multi-vendor agent orchestration profile, pacing, and bootstrap CLI"
)]
struct Cli {
    /// Repo root. Defaults to the nearest parent directory holding AGENTS.md and issues/README.md.
    #[arg(long, global = true)]
    root: Option<PathBuf>,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// List and validate per-agent capability and model profiles (`genai/agents/*.toml`).
    Agents(agents_cmd::Args),
    /// Compute six-day credit pacing (`genai decision 0001`) and PR/actor worker counts.
    Pace {
        #[command(flatten)]
        args: pace_cmd::Args,
        /// Print JSON instead of text.
        #[arg(long)]
        json: bool,
    },
    /// Bootstrap an orchestrator session (detect vendor, verify git/auth, inspect PRs, pick tasks).
    Bootstrap {
        #[command(flatten)]
        args: bootstrap_cmd::Args,
        /// Print JSON instead of text.
        #[arg(long)]
        json: bool,
    },
}

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(code) => code,
        Err(e) => {
            eprintln!("genai: {e:#}");
            ExitCode::from(2)
        }
    }
}

fn run(cli: Cli) -> Result<ExitCode> {
    match cli.command {
        Command::Agents(args) => {
            let root = repo::find_root(cli.root)?;
            agents_cmd::run(&root, &args)
        }
        Command::Pace { args, json } => pace_cmd::run(&args, json),
        Command::Bootstrap { args, json } => {
            let root = repo::find_root(cli.root)?;
            bootstrap_cmd::run(&root, &args, json)
        }
    }
}
