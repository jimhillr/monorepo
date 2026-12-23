//! `psy-ents art ...`: one module per pipeline step. Scaffold, batch,
//! ingest, stitch and the fake seat's dry run today; check and book follow
//! as the `v4-art-*` to-dos land.

mod batch;
mod fake;
mod ingest;
mod scaffold;
mod stitch;
#[cfg(test)]
mod tests;

use anyhow::Result;
use clap::Subcommand;

#[derive(Debug, Subcommand)]
pub enum Art {
    /// Turn a book's manuscript and the drawing kit's SVGs into one layered
    /// SVG per spread, with a mask per layer and the 21:9 picture the model
    /// is sent.
    Scaffold(scaffold::Scaffold),
    /// Make a batch for Jim to run in Flow: a numbered folder per item (the
    /// picture to upload, references, the prompt) and one page listing them.
    Batch(batch::Batch),
    /// Take a batch's downloaded pictures back, any names and any order:
    /// match each to its item, keep tries side by side, record them.
    Ingest(ingest::Ingest),
    /// Put a Pieces spread back together: plate, figures and diagram
    /// insets through their masks into one paint layer, eggs on top, and
    /// the seams the clean pass may smooth.
    Stitch(stitch::Stitch),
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
            Self::Batch(batch) => batch.run(),
            Self::Ingest(ingest) => ingest.run(),
            Self::Stitch(stitch) => stitch.run(),
            Self::Fake(fake) => fake.run(),
        }
    }
}
