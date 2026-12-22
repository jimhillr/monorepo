//! `psy-ents`: the Psy-Ents admin CLI. One subcommand per routine job; see
//! the README.

use anyhow::Result;
use clap::Parser;

fn main() -> Result<()> {
    psy_ents_cli::commands::Cli::parse().run()
}
