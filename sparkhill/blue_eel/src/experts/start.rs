//! Start here (expert feedback phase 3): the one page a new expert starts
//! on, with the three things Blue Eel needs from them, each with how far
//! they have got and a button that opens the view it is about. It stays
//! first in the expert's left bar until they hide it.
//!
//! The Worker counts what they already sent (`GET /api/start`), so a step
//! reads the same on every device. Whether the page is hidden is a word
//! kept on this device under [`HIDDEN_KEY`], with nothing about who hid
//! it; an expert who just accepted the agreement always starts here.

mod view;
pub mod wire;

pub use view::StartPage;
use wire::{EACH, Progress};

use crate::experts::feedback::version_label;

/// `localStorage` key for whether Start here is out of the left bar.
pub const HIDDEN_KEY: &str = "blueeel.start-here";

/// What [`HIDDEN_KEY`] holds while the page is hidden.
const HIDDEN: &str = "hidden";

/// The call that returns what this device keeps about the page, or "".
#[must_use]
pub fn load_js() -> String {
    crate::device::local_get(HIDDEN_KEY)
}

/// Whether what [`load_js`] returned leaves the page in the left bar.
#[must_use]
pub fn shown(kept: &str) -> bool {
    kept != HIDDEN
}

/// The call that takes the page out of the left bar on this device, or
/// puts it back.
#[must_use]
pub fn show_js(show: bool) -> String {
    if show {
        crate::device::local_remove(HIDDEN_KEY)
    } else {
        crate::device::local_set(HIDDEN_KEY, HIDDEN)
    }
}

/// Where a step stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Standing {
    ToDo,
    Started,
    Done,
}

impl Standing {
    /// `Done` once `got` reaches `goal`, `Started` on the way there.
    fn of(got: u32, goal: u32) -> Standing {
        if got >= goal {
            Standing::Done
        } else if got > 0 {
            Standing::Started
        } else {
            Standing::ToDo
        }
    }

    /// The word beside the step.
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Standing::ToDo => "To do",
            Standing::Started => "Started",
            Standing::Done => "Done",
        }
    }
}

/// How far the expert has got with one step, in a word and a sentence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Got {
    pub standing: Standing,
    pub words: String,
}

/// The questions step: done once every open question has their answer.
#[must_use]
pub fn questions(progress: &Progress) -> Got {
    let q = &progress.questions;
    Got {
        standing: Standing::of(q.answered, q.open),
        words: match (q.answered, q.open) {
            (_, 0) => "No question is open right now.".to_owned(),
            (0, 1) => "1 question is open.".to_owned(),
            (0, open) => format!("{open} questions are open."),
            (answered, open) => format!("You've answered {answered} of {open} open questions."),
        },
    }
}

/// The letters step: done once they left a note on a letter at the newest
/// version.
#[must_use]
pub fn letters(progress: &Progress) -> Got {
    let version = version_label(&progress.letters.version);
    Got {
        standing: Standing::of(progress.letters.notes, 1),
        words: match progress.letters.notes {
            0 => format!("You haven't left a note on {version} yet."),
            1 => format!("You've left 1 note on {version}."),
            n => format!("You've left {n} notes on {version}."),
        },
    }
}

/// The tracings step: done once every letter has [`EACH`] of theirs.
#[must_use]
pub fn tracings(progress: &Progress) -> Got {
    let t = &progress.tracings;
    let done = t.letters_done >= t.letters;
    Got {
        standing: if t.uploaded == 0 {
            Standing::ToDo
        } else if done {
            Standing::Done
        } else {
            Standing::Started
        },
        words: match t.uploaded {
            0 => "You haven't uploaded a tracing yet.".to_owned(),
            n => format!(
                "You've uploaded {n} {}. {} of {} letters have {EACH} or more.",
                if n == 1 { "tracing" } else { "tracings" },
                t.letters_done,
                t.letters
            ),
        },
    }
}

#[cfg(test)]
mod tests;
