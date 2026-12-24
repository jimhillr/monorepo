//! What an agent sees of each kind of the experts' feedback: the whole
//! allow-list. A new column in a table reaches no agent until it is named
//! here, and `feedback_model::agent_view` refuses a field whose name says
//! it holds a person and scrubs emails and phone numbers from every text.

use feedback_model::agent_view::{AgentView, Label};
use serde::Serialize;

use crate::feedback::wire::{Input, Practice, Width};

/// Who wrote something: `admin`, or a label such as `expert-1`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(untagged)]
pub enum By {
    Admin(&'static str),
    Expert(Label),
}

/// A reply to a note or an answer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ReplyView {
    pub by: By,
    /// UTC.
    pub at: String,
    pub text: String,
}

/// What an expert practiced with when they wrote.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Setup {
    /// The Practice lab's choices.
    pub lab: Vec<LabView>,
    /// The letter, or the course's own word, on screen.
    pub on_screen: Option<String>,
    /// The device's kind: how wide the screen was, as a band.
    pub width: Width,
    /// And what they drew with.
    pub input: Input,
}

/// One of the Practice lab's choices. A list, not a map: a mode's key is a
/// value here, never a field's name.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LabView {
    pub mode: String,
    pub choice: String,
}

impl From<Practice> for Setup {
    fn from(practice: Practice) -> Self {
        Self {
            lab: practice
                .modes
                .into_iter()
                .map(|(mode, choice)| LabView { mode, choice })
                .collect(),
            on_screen: practice.on_screen,
            width: practice.width,
            input: practice.input,
        }
    }
}

/// A note on a letter.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LetterView {
    pub letter: String,
    /// The lettering version, `v2`.
    pub version: String,
    /// Whether it is about the letter stretched onto the guide lines.
    pub aligned: bool,
    pub tags: Vec<String>,
    /// `open`, `taken_up` or `done`.
    pub state: &'static str,
    /// The lettering version that answered it.
    pub done_in: Option<String>,
    pub text: String,
    /// Oldest first.
    pub replies: Vec<ReplyView>,
}

impl AgentView for LetterView {
    const KIND: &'static str = "letter";
    const FIELDS: &'static [&'static str] = &[
        "letter", "version", "aligned", "tags", "state", "done_in", "text", "replies", "by", "at",
    ];
    const CODES: &'static [&'static str] = &["letter", "version", "state", "done_in", "by"];
}

/// A note on how practice felt.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PracticeView {
    /// The lettering version, `v2`.
    pub version: String,
    pub setup: Option<Setup>,
    pub tags: Vec<String>,
    /// `open`, `taken_up` or `done`.
    pub state: &'static str,
    pub text: String,
    /// Oldest first.
    pub replies: Vec<ReplyView>,
}

impl AgentView for PracticeView {
    const KIND: &'static str = "practice";
    const FIELDS: &'static [&'static str] = &[
        "version",
        "setup",
        "lab",
        "mode",
        "choice",
        "on_screen",
        "width",
        "input",
        "tags",
        "state",
        "text",
        "replies",
        "by",
        "at",
    ];
    const CODES: &'static [&'static str] = &[
        "version",
        "mode",
        "choice",
        "on_screen",
        "width",
        "input",
        "state",
        "by",
    ];
}

/// An answer to one of Blue Eel's questions.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AnswerView {
    /// The question's id in `../docs/expert-questions.toml`, which has its
    /// words and the to-do it unblocks.
    pub question: String,
    /// One of the question's choices, if they picked one.
    pub choice: Option<String>,
    pub text: String,
    /// When it was sent from a practice page.
    pub setup: Option<Setup>,
    /// Oldest first.
    pub replies: Vec<ReplyView>,
}

impl AgentView for AnswerView {
    const KIND: &'static str = "answer";
    const FIELDS: &'static [&'static str] = &[
        "question",
        "choice",
        "text",
        "setup",
        "lab",
        "mode",
        "on_screen",
        "width",
        "input",
        "replies",
        "by",
        "at",
    ];
    const CODES: &'static [&'static str] = &[
        "question",
        "choice",
        "mode",
        "on_screen",
        "width",
        "input",
        "by",
    ];
}

/// A closed question's outcome, in the admin's words.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct OutcomeView {
    /// As [`AnswerView::question`].
    pub question: String,
    pub text: String,
}

impl AgentView for OutcomeView {
    const KIND: &'static str = "outcome";
    const FIELDS: &'static [&'static str] = &["question", "text"];
    const CODES: &'static [&'static str] = &["question"];
}
