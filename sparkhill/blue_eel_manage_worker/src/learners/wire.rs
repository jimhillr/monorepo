//! The JSON Blue Eel (the learners' app), the management app and the
//! Worker exchange about a learner who shares with an expert (sparkhill
//! decision 0005). The management app keeps its own copy of the expert's
//! half (`../blue_eel_manage/src/learners/wire.rs`), and both crates' tests
//! read `tests/learners-wire.json`, so the copies can't drift apart. Blue
//! Eel builds its requests in JavaScript (`../blue_eel/src/share.rs`); the
//! same file holds an example of each.

use serde::{Deserialize, Serialize};

/// Blue Eel's routes, called with the learner's key (`Authorization:
/// Learner <key>`), never an Auth0 token: learners have no account.
/// `GET` who this learner shares with, `POST` a [`GrantAction`].
pub const GRANTS_PATH: &str = "/api/learner/grants";

/// `POST` one [`Tracing`], after the learner finishes it, while they share
/// with at least one expert.
pub const TRACINGS_PATH: &str = "/api/learner/tracings";

/// The management app's route, with the expert's Auth0 token: `GET` the
/// learners who share with them ([`LearnersPage`]), `POST` a
/// [`LearnersAction`] for one learner's drawings ([`TracingsPage`]).
pub const LEARNERS_PATH: &str = "/api/learners";

/// The most experts one learner can share with at once.
pub const MAX_EXPERTS: usize = 5;

/// The most learners one expert sees.
pub const MAX_LEARNERS: u32 = 200;

/// How many drawings of each letter or word are kept: the newest.
pub const KEEP_PER_EXPRESSION: usize = 3;

/// The most points one drawing may have.
pub const MAX_POINTS: usize = 4000;

/// What the adult on the learner's device asks for.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "action", rename_all = "snake_case")]
pub enum GrantAction {
    /// Share with the expert who signs in with `email`. `agreed` is the
    /// adult ticking that they are the learner's parent, guardian or
    /// teacher and agree to the list of what is shared.
    Grant { email: String, agreed: bool },
    /// Stop sharing with one expert.
    Revoke { email: String },
    /// Stop sharing with everyone, and delete what was shared.
    Stop,
}

/// Who this learner shares with.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Shared {
    /// The short code the expert sees for this learner, so the adult can
    /// tell the expert which one is theirs. It is not a name.
    pub code: String,
    pub experts: Vec<SharedWith>,
}

/// One expert this learner shares with.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SharedWith {
    /// As the adult typed it, lower case.
    pub email: String,
    /// Seconds since the Unix epoch.
    pub granted_at: u64,
}

/// One finished tracing, as Blue Eel sends it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Tracing {
    /// `letter`, `word` or `capital`.
    pub level: String,
    /// The letter or word traced.
    pub expression: String,
    /// Whether Blue Eel's check passed it.
    pub passed: bool,
    pub technique: String,
    /// The lettering version the letters were shown at, `v2`.
    pub lettering: String,
    pub recording: Recording,
}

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
