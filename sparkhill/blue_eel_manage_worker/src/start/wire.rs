//! The JSON the Start here page and the Worker exchange on [`PATH`]. The
//! app keeps its own copy of these types
//! (`../blue_eel/src/experts/start/wire.rs`), so neither crate builds the
//! other; both crates' tests read `tests/start-wire.json`, so the copies
//! can't drift apart.

use serde::{Deserialize, Serialize};

/// The route: `GET` how far the signed-in expert has got.
pub const PATH: &str = "/api/start";

/// The labeled tracings each letter needs from an expert, as the runbook
/// `label-blue-eel-tracings` asks.
pub const EACH: u32 = 10;

/// What the signed-in expert has sent, counted. Only their own, and never
/// their words.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Progress {
    pub questions: Questions,
    pub letters: Letters,
    pub tracings: Tracings,
}

/// The questions Blue Eel asks its experts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Questions {
    pub open: u32,
    /// How many of the open ones they have answered.
    pub answered: u32,
}

/// Their notes on the letters at the newest lettering version.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Letters {
    /// The newest version's key, `v2`.
    pub version: String,
    pub notes: u32,
}

/// Their uploaded tracings, at any lettering version.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tracings {
    pub uploaded: u32,
    /// How many letters have [`EACH`] of them.
    pub letters_done: u32,
    /// How many letters there are, small and capital.
    pub letters: u32,
}
