//! The JSON the Tracings page and the Worker exchange on [`PATH`]. The app
//! keeps its own copy of these types
//! (`../blue_eel/src/experts/tracings/scorecard/wire.rs`), so neither crate
//! builds the other; both crates' tests read `tests/scorecard-wire.json`,
//! so the copies can't drift apart.

use serde::{Deserialize, Serialize};

/// The route: `GET` how each tracing check agrees with the experts' labels.
pub const PATH: &str = "/api/tracings/scorecard";

/// How each check agrees with the uploaded tracings, counted. Never a
/// recording, a file, a tracing's ID or who sent one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Scorecard {
    /// One for each letter or word at each lettering version, in that order.
    pub rows: Vec<Row>,
    /// How many tracings the checks haven't scored yet. Each read scores
    /// some of them, so the page asks again until there are none.
    pub waiting: u32,
}

/// The tracings of one letter or word at one lettering version.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Row {
    /// The lettering version's key, `v2`: the letters traced over, which
    /// the `curves` check judges by.
    pub version: String,
    pub aligned: bool,
    /// The letter or word traced.
    pub expression: String,
    /// How many the experts call right.
    pub right: u32,
    /// How many the experts call wrong.
    pub wrong: u32,
    /// The `points` check, as learners have it today.
    pub points: Agreement,
    /// The `curves` check.
    pub curves: Agreement,
}

/// How one check did on a row's tracings; the three add up to them all.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Agreement {
    pub agreed: u32,
    /// Passed a tracing the experts call wrong.
    pub wrong_passes: u32,
    /// Missed a tracing the experts call right.
    pub wrong_misses: u32,
}
