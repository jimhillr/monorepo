//! The JSON the Tracings page and the Worker exchange on [`PATH`]: this
//! app's own copy of `../blue_eel_manage_worker/src/tracings/wire.rs`, so
//! neither crate builds the other. Both crates' tests read the Worker's
//! `tests/tracings-wire.json`, so the copies can't drift apart.

// The Worker uses all of it; the app only some.
#![allow(dead_code)]

use serde::{Deserialize, Serialize};

/// The route: `GET` the uploaded tracings, `POST` an [`Upload`] and get
/// what became of each file with the list after it.
pub const PATH: &str = "/api/tracings";

/// The largest tracing file, in bytes. A tracing is about 2 KB; a long
/// word traced slowly stays well under this.
pub const MAX_FILE_BYTES: usize = 64 * 1024;

/// The most files one upload takes.
pub const MAX_FILES: usize = 20;

/// The most tracings the page lists, newest first.
pub const MAX_LISTED: u32 = 1000;

/// What the page sends: the files the expert picked, each as its name and
/// its text.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Upload {
    pub files: Vec<File>,
}

/// One picked file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct File {
    /// The file's name on the expert's device, only to say which one a
    /// refusal is about. It is never kept.
    pub name: String,
    pub text: String,
}

/// The uploaded tracings, newest first.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TracingsPage {
    pub tracings: Vec<Tracing>,
    /// What became of each file of the upload just sent, in its order;
    /// empty for a `GET`.
    #[serde(default)]
    pub results: Vec<FileResult>,
}

/// One uploaded tracing, without its recording.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tracing {
    pub id: String,
    /// The lettering version's key, `v2`.
    pub version: String,
    pub aligned: bool,
    /// The letter or word traced.
    pub expression: String,
    /// `Tracing`, `Pattern` or `Freeform`.
    pub technique: String,
    /// `right` or `wrong`.
    pub label: String,
    /// Why it is wrong; only on a wrong one.
    pub reason: Option<String>,
    /// Seconds since the Unix epoch.
    pub at: u64,
    pub state: State,
    /// Whether the person asking uploaded it.
    pub yours: bool,
}

/// Where an uploaded tracing stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum State {
    /// Uploaded, waiting for the daily sync.
    New,
    /// Copied to the repo's `tracing/tracings/` for the scorecard.
    TakenUp,
}

impl State {
    /// How it is stored.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            State::New => "new",
            State::TakenUp => "taken_up",
        }
    }

    /// The state stored as `text`; anything unknown reads as new.
    #[must_use]
    pub fn parse(text: &str) -> State {
        match text {
            "taken_up" => State::TakenUp,
            _ => State::New,
        }
    }
}

/// What became of one file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileResult {
    pub name: String,
    pub outcome: Outcome,
    /// Why it was refused, as a sentence for the expert.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub why: Option<String>,
}

/// Whether a file was kept.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    Saved,
    /// The same tracing was uploaded before; nothing new was kept.
    AlreadyThere,
    Refused,
}
