//! `psy-ents art ...`: one module per pipeline step. Scaffold and the fake
//! seat's dry run today; batch, ingest, stitch, check and book follow as the
//! `v4-art-*` to-dos land.

mod fake;
mod scaffold;

use anyhow::Result;
use clap::Subcommand;

#[derive(Debug, Subcommand)]
pub enum Art {
    /// Turn a book's manuscript and the drawing kit's SVGs into one layered
    /// SVG per spread, with a mask per layer and the 21:9 picture the model
    /// is sent.
    Scaffold(scaffold::Scaffold),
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
            Self::Scaffold(scaffold) => scaffold.run(),
            Self::Fake(fake) => fake.run(),
        }
    }
}
