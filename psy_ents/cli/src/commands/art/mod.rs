//! `psy-ents art ...`: one module per pipeline step. Today only the fake
//! seat's dry run; scaffold, batch, ingest, stitch, check and book follow
//! as the `v4-art-*` to-dos land.

mod fake;

use anyhow::Result;
use clap::Subcommand;

#[derive(Debug, Subcommand)]
pub enum Art {
    /// Paint pictures with the fake seat (a tint) and record the run, to try
    /// the plumbing without a person or a model.
    Fake(fake::Fake),
}

impl Art {
    /// Run the chosen step.
    ///
    /// # Errors
    ///
    /// Whatever the step reports.
    pub fn run(self) -> Result<()> {
        match self {
            Self::Fake(fake) => fake.run(),
        }
    }
}
