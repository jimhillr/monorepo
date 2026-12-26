//! The hands and eyes of a run: whatever presses, types and reads on
//! one program.
//!
//! The runner knows nothing about Windows. It hands each step of the
//! plan to a [`Driver`] and writes down what the driver saw. There is a
//! driver for each way of reaching a program; [`crate::rehearsal`] is
//! the one with no program at all.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::plan::Step;

/// One open window and the words on it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Window {
    /// The title bar.
    pub title: String,
    /// The text of each thing on the window that has any, in the order
    /// the window lists them.
    pub texts: Vec<String>,
}

/// A message box that came up during a step.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MessageBox {
    /// Its title bar.
    pub title: String,
    /// What it said.
    pub text: String,
    /// The button that was pressed to answer it.
    pub pressed: String,
}

/// What a driver saw while it did one step.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Seen {
    /// The program's open windows after the step, front first.
    pub windows: Vec<Window>,
    /// Message boxes that came up, in order, each already answered.
    pub boxes: Vec<MessageBox>,
    /// A picture of the screen, as a PNG file's bytes, for a `Look`.
    pub picture: Option<Vec<u8>>,
    /// For an `Export`: the database file, closed and ready to copy.
    pub database: Option<PathBuf>,
    /// Set when the step could not be done but something was still
    /// seen: a message box that came up in place of a window, say. The
    /// run writes the step down as "could not" and keeps what was seen.
    pub could_not: Option<String>,
}

/// Why a driver did not do a step.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum Trouble {
    /// This step could not be done (the caption was not found, say).
    /// The run writes that down and carries on: the other program may
    /// fail the same step the same way, and that is a match.
    #[error("could not: {0}")]
    CouldNot(String),
    /// The program is gone or stuck. The run stops here.
    #[error("stopped: {0}")]
    Stopped(String),
}

/// Something that can play a plan's steps on a program.
pub trait Driver {
    /// The program's name and version as it gives them, for the run's
    /// own record.
    fn program(&self) -> String;

    /// Does one step and says what was seen.
    ///
    /// # Errors
    ///
    /// [`Trouble::CouldNot`] when this step could not be done, and
    /// [`Trouble::Stopped`] when the run cannot go on.
    fn perform(&mut self, step: &Step) -> Result<Seen, Trouble>;
}
