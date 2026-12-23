//! The JSON the experts' pages and the Worker exchange on [`PATH`]. The
//! app keeps its own copy of these types
//! (`../blue_eel/src/experts/whats_new/wire.rs`), so neither crate builds
//! the other; both crates' tests read `tests/whats-new-wire.json`, so the
//! copies can't drift apart.

use serde::{Deserialize, Serialize};

/// The route: `GET` the caller's own [`News`], `POST` that they
/// [`Opened`] a view and get the news after it.
pub const PATH: &str = "/api/whats-new";

/// A view that counts what is new in it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum View {
    Questions,
    Feedback,
}

/// The caller opened `opened`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Opened {
    pub opened: View,
}

/// What came in since the caller last opened each view. Counts only; one
/// that is missing reads as none.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct News {
    /// Questions with something new: the question, an answer, a reply or
    /// the outcome.
    pub questions: u32,
    /// Notes with something new: the note, a reply, or where the caller's
    /// own note stands.
    pub feedback: u32,
    /// New answers alone, for the admin's line.
    pub answers: u32,
    /// New notes alone, for the admin's line.
    pub notes: u32,
}
