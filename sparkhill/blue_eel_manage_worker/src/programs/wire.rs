//! The JSON Blue Eel and the Worker exchange about programs (sparkhill
//! decision 0002 items 6 and 7, decision 0006 items 5 and 10). Blue Eel
//! keeps its own copy (`../../blue_eel/src/programs/wire.rs`); both read
//! `tests/programs-wire.json`, so the copies can't drift apart.

use serde::{Deserialize, Serialize};

/// The route, with the adult's Auth0 token: `GET` their [`ProgramsPage`],
/// `POST` a [`ProgramsAction`], answered with the page as it is after.
pub const PROGRAMS_PATH: &str = "/api/programs";

/// The most programs one adult keeps.
pub const MAX_PROGRAMS: usize = 20;

/// The most letters and words one program holds.
pub const MAX_PRACTICE: usize = 30;

/// One program: which letters and words, and which technique.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Program {
    pub id: String,
    pub name: String,
    /// The letters and words, in order, each one Blue Eel has a pattern
    /// for.
    pub practice: Vec<String>,
    /// `Tracing`, `Pattern` or `Freeform`, or empty to leave it to the
    /// learner's own.
    pub technique: String,
    /// Whether the signed-in adult made it, so may change or remove it.
    #[serde(default)]
    pub mine: bool,
}

/// How the signed-in adult may set a learner's program.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Via {
    /// They are the learner's guardian.
    Guardian,
    /// A guardian approved an educator grant with the `programs` scope.
    Grant,
}

/// A learner whose program the signed-in adult may set.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProgramLearner {
    pub id: String,
    pub nickname: String,
    pub avatar: String,
    pub via: Via,
    /// The program the signed-in adult set for them: a guardian's is every
    /// guardian's of theirs, an educator's is their own alone.
    #[serde(default)]
    pub program: Option<Program>,
    /// The programs their educators set, for a guardian to see and pick
    /// from. Always empty for an educator, who sees only their own.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub from_educators: Vec<EducatorProgram>,
}

/// A program an educator set for a learner shared with them, as the
/// learner's guardian sees it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EducatorProgram {
    /// What a guardian calls the educator the share is with.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// Their email, shown only without a label. Still sent with one, for a
    /// Blue Eel from before labels.
    pub email: String,
    pub program: Program,
}

/// What `GET` answers.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProgramsPage {
    /// The programs the adult made, oldest first.
    pub programs: Vec<Program>,
    /// Their own learners first, then those shared with them for programs.
    pub learners: Vec<ProgramLearner>,
}

/// What a signed-in adult asks for. Unknown fields are refused.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "action", rename_all = "snake_case", deny_unknown_fields)]
pub enum ProgramsAction {
    /// Make a program, and set it for `learner` if there is one.
    Make {
        name: String,
        practice: Vec<String>,
        technique: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        learner: Option<String>,
    },
    /// Change a program they made. Every learner practicing it gets the
    /// change.
    Change {
        program: String,
        name: String,
        practice: Vec<String>,
        technique: String,
    },
    /// Remove a program they made, and take it off every learner.
    Remove { program: String },
    /// Set the adult's program for `learner`, or `None` for Blue Eel's
    /// usual course. Another adult's program for them stays as it is.
    Assign {
        learner: String,
        program: Option<String>,
    },
}

impl ProgramsAction {
    /// Whether it keeps something new, which waits until the adult agreed
    /// to the learner notice as it is now (standards decision 0057).
    #[must_use]
    pub fn needs_newest_notice(&self) -> bool {
        match self {
            Self::Make { .. } | Self::Change { .. } => true,
            Self::Assign { program, .. } => program.is_some(),
            Self::Remove { .. } => false,
        }
    }
}
