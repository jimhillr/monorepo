//! `psy-ents art ...`: one module per pipeline step. Scaffold, batch,
//! together, ingest, stitch, check, book and the fake seat's dry run.

mod batch;
mod book;
#[cfg(test)]
mod book_tests;
mod check;
#[cfg(test)]
mod check_tests;
mod fake;
mod files;
mod ingest;
mod rounds;
mod scaffold;
mod stitch;
#[cfg(test)]
mod tests;
mod together;

use anyhow::Result;
use clap::Subcommand;

#[derive(Debug, Subcommand)]
pub enum Art {
    /// Turn a book's manuscript and the drawing kit's SVGs into one layered
    /// SVG per spread, with a mask per layer and the 16:9 picture the model
    /// is sent.
    Scaffold(scaffold::Scaffold),
    /// Make a batch for Jim to run in Flow: a numbered folder per item (the
    /// picture to upload, references, the prompt) and one page listing them.
    Batch(batch::Batch),
    /// Put several books' batches into one upload with one prompt.
    Together(together::Together),
    /// Take a batch's downloaded pictures back, any names and any order:
    /// match each to its item, keep tries side by side, record them.
    Ingest(ingest::Ingest),
    /// Put a Pieces spread back together: plate, figures and diagram
    /// insets through their masks into one paint layer, eggs on top, and
    /// the seams the clean pass may smooth.
    Stitch(stitch::Stitch),
    /// Check a batch's pictures, take the review's verdicts, and make the
    /// next batch of only what failed or still needs a clean pass.
    Check(check::Check),
    /// Set a book: the powers, eggs and words as vector over the pictures
    /// that passed, the covers and back pages, and the three PDFs (pages,
    /// spreads, fold-and-staple booklet).
    Book(book::Book),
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
            Self::Together(together) => together.run(),
            Self::Ingest(ingest) => ingest.run(),
            Self::Stitch(stitch) => stitch.run(),
            Self::Check(check) => check.run(),
            Self::Book(book) => book.run(),
            Self::Fake(fake) => fake.run(),
        }
    }
}
