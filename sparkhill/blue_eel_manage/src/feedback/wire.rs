//! The JSON the Letters page and the Worker exchange on [`PATH`]: this
//! app's own copy of `../blue_eel_manage_worker/src/feedback/wire.rs`, so
//! neither crate builds the other. Both crates' tests read the Worker's
//! `tests/feedback-wire.json`, so the copies can't drift apart.

// The Worker uses all of it; the app only some.
#![allow(dead_code)]

use serde::{Deserialize, Serialize};

/// The route: `GET` the notes, `POST` an [`Action`] and get them after it.
pub const PATH: &str = "/api/feedback";

/// The tags an expert can put on a note (plan section 4, item 2).
pub const TAGS: [&str; 5] = ["shape", "order", "direction", "start point", "size"];

/// The longest note or reply, in characters.
pub const MAX_TEXT: usize = 2000;

/// The longest display name, in characters.
pub const MAX_NAME: usize = 60;

/// The most notes the page gets, newest first.
pub const MAX_NOTES: u32 = 500;

/// Every note, with its replies, and whether this person may change a
/// note's state (the admin).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FeedbackPage {
    pub notes: Vec<Note>,
    pub may_set_state: bool,
}

/// One note on one letter at one lettering version.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Note {
    pub id: String,
    /// The version's key, `v2`.
    pub version: String,
    pub aligned: bool,
    pub letter: String,
    pub tags: Vec<String>,
    pub text: String,
    /// The author's display name.
    pub author: String,
    /// Seconds since the Unix epoch.
    pub at: u64,
    pub state: State,
    /// The version a `done` note was answered in.
    pub done_in: Option<String>,
    pub keep_out_of_repo: bool,
    /// Oldest first.
    pub replies: Vec<Reply>,
}

/// A reply to a note.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Reply {
    pub text: String,
    pub author: String,
    pub at: u64,
}

/// Where a note stands (plan section 4, item 2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum State {
    Open,
    /// Being worked on: the admin marked it for a letter change.
    TakenUp,
    /// Answered in a new version, `done_in`.
    Done,
}

impl State {
    /// How it is stored.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            State::Open => "open",
            State::TakenUp => "taken_up",
            State::Done => "done",
        }
    }

    /// The state stored as `text`; anything unknown reads as open.
    #[must_use]
    pub fn parse(text: &str) -> State {
        match text {
            "taken_up" => State::TakenUp,
            "done" => State::Done,
            _ => State::Open,
        }
    }
}

/// What the page asks the Worker to do.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "action", rename_all = "snake_case")]
pub enum Action {
    /// A new note.
    Add {
        version: String,
        #[serde(default)]
        aligned: bool,
        letter: String,
        #[serde(default)]
        tags: Vec<String>,
        text: String,
        name: String,
        #[serde(default)]
        keep_out_of_repo: bool,
    },
    /// A reply to note `id`.
    Reply {
        id: String,
        text: String,
        name: String,
    },
    /// The admin moves note `id` to `state`; `done` names the version.
    SetState {
        id: String,
        state: State,
        #[serde(default)]
        done_in: Option<String>,
    },
}
