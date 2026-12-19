//! The JSON the Learners page and the Worker exchange on [`LEARNERS_PATH`]
//! (sparkhill decision 0005): this app's own copy of the expert's half of
//! `../blue_eel_manage_worker/src/learners/wire.rs`, so neither crate
//! builds the other. Both crates' tests read the Worker's
//! `tests/learners-wire.json`, so the copies can't drift apart.

use serde::{Deserialize, Serialize};

/// `GET` the learners who share with the signed-in expert, `POST` a
/// [`LearnersAction`] for one learner's drawings.
pub const LEARNERS_PATH: &str = "/api/learners";

/// The canvas's guide lines and the learner's points, and nothing else:
/// any other field is dropped when it is read.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Recording {
    pub boundary: Boundary,
    pub path: Vec<Point>,
}

/// The guide lines, in the canvas's CSS pixels.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Boundary {
    pub cap_line: f64,
    pub mean_line: f64,
    pub base_line: f64,
    pub beard_line: f64,
    pub bottom: f64,
}

/// One point of the learner's drawing.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Point {
    pub x: f64,
    pub y: f64,
    /// `start` or `end` of a stroke; none in between.
    #[serde(default, rename = "type", skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// Milliseconds since the learner started.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub t: Option<u64>,
}

/// The learners who share with the signed-in expert.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LearnersPage {
    pub learners: Vec<Learner>,
}

/// One learner, by code: no name ever reaches the Worker.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Learner {
    /// What [`LearnersAction::Tracings`] names the learner by.
    pub id: String,
    pub code: String,
    /// When they shared with this expert.
    pub granted_at: u64,
    /// Since they first shared with anyone, letters and words in the order
    /// last practiced, newest first.
    pub letters: Vec<LetterProgress>,
}

/// How a learner did on one letter or word.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LetterProgress {
    pub expression: String,
    pub level: String,
    pub tries: u64,
    /// Tries Blue Eel's check passed.
    pub passes: u64,
    pub last_at: u64,
}

/// What the expert asks about one learner.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "action", rename_all = "snake_case")]
pub enum LearnersAction {
    /// The learner's kept drawings.
    Tracings { learner: String },
    /// Drop the learner from this expert's list: ends this expert's grant,
    /// and deletes what the learner shared when it was their last.
    Hide { learner: String },
}

/// One learner's kept drawings, newest first.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TracingsPage {
    pub learner: String,
    pub tracings: Vec<SharedTracing>,
}

/// One kept drawing.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SharedTracing {
    pub expression: String,
    pub at: u64,
    pub passed: bool,
    pub technique: String,
    pub lettering: String,
    pub recording: Recording,
}
