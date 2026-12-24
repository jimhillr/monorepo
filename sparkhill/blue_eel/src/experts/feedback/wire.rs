//! The JSON the Letters page and the Worker exchange on [`PATH`]: this
//! app's own copy of `../blue_eel_manage_worker/src/feedback/wire.rs`, so
//! neither crate builds the other. Both crates' tests read the Worker's
//! `tests/feedback-wire.json`, so the copies can't drift apart.

// The Worker uses all of it; the app only some.
#![allow(dead_code)]

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// The route: `GET` the notes, `POST` an [`Action`] and get them after it.
/// It was `/api/feedback` until user feedback phase 6 gave that path to
/// the feedback form everyone sees (`feedback_worker`).
pub const PATH: &str = "/api/notes";

/// The tags an expert can put on a note (plan section 4, item 2).
pub const TAGS: [&str; 5] = ["shape", "order", "direction", "start point", "size"];

/// What a note on the practice can be about (expert feedback phase 2).
pub const PRACTICE_TAGS: [&str; 6] = [
    "check",
    "feedback while drawing",
    "hints",
    "shapes",
    "look",
    "something else",
];

/// The course's own words. A practice note names what was on screen only
/// when it is one letter or one of these: anything else was typed, and
/// could be a learner's name.
pub const COURSE_WORDS: [&str; 3] = ["hi", "have", "fun"];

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

/// One note: on one letter at one lettering version, or, with
/// [`Note::practice`], on how practice felt.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[allow(clippy::struct_excessive_bools)] // The JSON's own yes-or-no fields.
pub struct Note {
    pub id: String,
    /// The version's key, `v2`.
    pub version: String,
    pub aligned: bool,
    /// For a note on the practice, what was on screen, or empty.
    pub letter: String,
    pub tags: Vec<String>,
    pub text: String,
    /// The author's display name.
    pub author: String,
    /// Seconds since the Unix epoch.
    pub at: u64,
    /// Someone else sent it since the caller last opened Feedback.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub new: bool,
    pub state: State,
    /// The caller's own note, moved since they last opened Feedback.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub moved: bool,
    /// The version a `done` note on a letter was answered in.
    pub done_in: Option<String>,
    pub keep_out_of_repo: bool,
    /// The setup a note on the practice is about; `None` for a letter's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub practice: Option<Practice>,
    /// Oldest first.
    pub replies: Vec<Reply>,
}

impl Note {
    /// Whether anything in it is new to the caller.
    #[must_use]
    pub fn has_news(&self) -> bool {
        self.new || self.moved || self.replies.iter().any(|r| r.new)
    }
}

/// What an expert was practicing with when they wrote a note: the whole of
/// what is sent beside their words. Never the tracing, and nothing about a
/// learner.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Practice {
    /// The Practice lab's choices, mode key to choice. The lettering
    /// version is among them.
    pub modes: BTreeMap<String, String>,
    /// The letter, or the word in [`COURSE_WORDS`], on screen.
    #[serde(default)]
    pub on_screen: Option<String>,
    pub width: Width,
    pub input: Input,
}

/// How wide the screen was, as a band, never the size itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Width {
    /// Under 600 px, such as a phone held upright.
    Narrow,
    /// 600 to 1023 px, such as a tablet.
    Medium,
    /// 1024 px and up, such as a laptop.
    Wide,
}

/// What the expert drew with.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Input {
    Touch,
    Pen,
    Mouse,
}

/// A reply to a note.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Reply {
    pub text: String,
    pub author: String,
    pub at: u64,
    /// Someone else sent it since the caller last opened Feedback.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub new: bool,
}

/// Where a note stands (plan section 4, item 2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum State {
    Open,
    /// Being worked on: the admin marked it for a letter change.
    TakenUp,
    /// Answered: for a letter's note, in a new version, `done_in`.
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
    /// A new note on a letter.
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
    /// A new note on the practice.
    AddPractice {
        #[serde(default)]
        tags: Vec<String>,
        text: String,
        name: String,
        practice: Practice,
    },
    /// A reply to note `id`.
    Reply {
        id: String,
        text: String,
        name: String,
    },
    /// The admin moves note `id` to `state`; `done` names the version
    /// for a note on a letter.
    SetState {
        id: String,
        state: State,
        #[serde(default)]
        done_in: Option<String>,
    },
}
