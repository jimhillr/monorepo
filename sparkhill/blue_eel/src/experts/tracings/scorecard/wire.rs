//! The JSON the scorecard and the Worker exchange on [`PATH`]: this app's
//! own copy of `../blue_eel_manage_worker/src/scorecard/wire.rs`, so
//! neither crate builds the other. Both crates' tests read the Worker's
//! `tests/scorecard-wire.json`, so the copies can't drift apart.

use serde::Deserialize;

/// The route: `GET` how each tracing check agrees with the experts' labels.
pub const PATH: &str = "/api/tracings/scorecard";

/// How each check agrees with the uploaded tracings, counted.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Scorecard {
    /// One for each letter or word at each lettering version, in that order.
    pub rows: Vec<Row>,
    /// How many tracings the checks haven't scored yet. Each read scores
    /// some of them, so the page asks again until there are none.
    pub waiting: u32,
}

/// The tracings of one letter or word at one lettering version.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Row {
    /// The lettering version's key, `v2`.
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
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
pub struct Agreement {
    pub agreed: u32,
    /// Passed a tracing the experts call wrong.
    pub wrong_passes: u32,
    /// Missed a tracing the experts call right.
    pub wrong_misses: u32,
}
