//! The JSON the Questions page and the Worker exchange on [`PATH`]: this
//! app's own copy of `../blue_eel_manage_worker/src/questions/wire.rs`, so
//! neither crate builds the other. Both crates' tests read the Worker's
//! `tests/questions-wire.json`, so the copies can't drift apart.

// The Worker uses all of it; the app only some.
#![allow(dead_code)]

use crate::experts::feedback::wire::Practice;

use serde::{Deserialize, Serialize};

/// The route: `GET` the questions, `POST` an [`Action`] and get them
/// after it.
pub const PATH: &str = "/api/questions";

/// The longest answer, reply or outcome, in characters.
pub const MAX_TEXT: usize = 1000;

/// The most answers the page gets in all, newest first.
pub const MAX_ANSWERS: u32 = 2000;

/// Every question Blue Eel asks its experts, open ones first, with the
/// answers, and whether this person may close a question (the admin).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuestionsPage {
    pub questions: Vec<Question>,
    pub may_close: bool,
}

/// One question from `sparkhill/docs/expert-questions.toml`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Question {
    pub id: String,
    /// The day it was asked, `2026-12-22`.
    pub asked: String,
    pub about: About,
    pub words: String,
    /// The answers to pick from; empty when the answer is only words.
    pub choices: Vec<String>,
    /// The Practice lab choices to try it with.
    pub lab: Vec<LabChoice>,
    /// The lettering version to open, for a question about the letters.
    pub version: Option<String>,
    /// Asked since the caller last looked, and still open.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub new: bool,
    /// `None` while the question is open.
    pub outcome: Option<Outcome>,
    /// Oldest first.
    pub answers: Vec<Answer>,
}

impl Question {
    /// Whether anything in it is new to the caller.
    #[must_use]
    pub fn has_news(&self) -> bool {
        self.new
            || self.outcome.as_ref().is_some_and(|o| o.new)
            || self
                .answers
                .iter()
                .any(|a| a.new || a.replies.iter().any(|r| r.new))
    }
}

/// What a question is about, and so what its Open button opens.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum About {
    /// How practice feels: the Practice lab, set up with the question's
    /// choices.
    Practice,
    /// The letters: Letters at the question's version.
    Letters,
    /// The look: the Practice lab, set up with the question's choices.
    Look,
}

/// One Practice lab mode and the choice to try.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LabChoice {
    pub mode: String,
    pub choice: String,
}

/// How the admin closed a question, in their own words.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Outcome {
    pub text: String,
    /// The admin's display name.
    pub by: String,
    /// Seconds since the Unix epoch.
    pub at: u64,
    /// Closed since the caller last looked.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub new: bool,
}

/// One expert's answer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Answer {
    pub id: String,
    /// One of the question's choices, if they picked one.
    pub choice: Option<String>,
    /// Their words; empty when they only picked a choice.
    pub text: String,
    /// The setup it was sent from, when it came from a practice page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub practice: Option<Practice>,
    /// The author's display name.
    pub author: String,
    /// Seconds since the Unix epoch.
    pub at: u64,
    /// Someone else sent it since the caller last looked.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub new: bool,
    /// Oldest first.
    pub replies: Vec<Reply>,
}

/// A reply to an answer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Reply {
    pub text: String,
    pub author: String,
    pub at: u64,
    /// Someone else sent it since the caller last looked.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub new: bool,
}

/// What the page asks the Worker to do.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "action", rename_all = "snake_case")]
pub enum Action {
    /// An answer to open question `question`: a choice, words, or both.
    Answer {
        question: String,
        #[serde(default)]
        choice: Option<String>,
        #[serde(default)]
        text: String,
        name: String,
        /// The setup, when it is sent from a practice page.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        practice: Option<Practice>,
    },
    /// A reply to answer `answer`.
    Reply {
        answer: String,
        text: String,
        name: String,
    },
    /// The admin closes `question` with an outcome in their own words.
    Close {
        question: String,
        outcome: String,
        name: String,
    },
    /// The admin opens a closed `question` again.
    Reopen { question: String },
}
