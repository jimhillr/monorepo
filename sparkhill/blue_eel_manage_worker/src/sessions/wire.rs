//! The JSON Blue Eel and the Worker exchange about a timed learner
//! session (sparkhill decision 0006 item 4). Nothing here is reachable
//! while `GUARDIAN_SIGN_UP` is off.

use serde::{Deserialize, Serialize};

use crate::progress::Tracing;

/// Blue Eel's route, from its own origin, with a guardian's Auth0 token
/// and a verified email: `GET` a [`SessionPage`], `POST` a
/// [`SessionAction`].
pub const SESSION_PATH: &str = "/api/learner/session";

/// The lengths a guardian picks from, in minutes. The longest is the
/// management API's token lifetime (an hour, `infra`'s
/// `MANAGEMENT_TOKEN_LIFETIME_SECS`), so a session never outlives the
/// guardian's token.
pub const LENGTHS: [u16; 4] = [15, 30, 45, 60];

/// What Blue Eel asks for. Unknown fields are refused.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "action", rename_all = "snake_case", deny_unknown_fields)]
pub enum SessionAction {
    /// The learner tapped their picture: start a session of `minutes`,
    /// one of [`LENGTHS`].
    Start {
        learner: String,
        minutes: u16,
        /// A teacher starts it, for a learner in one of their classes
        /// (`crate::schools::practice`), instead of a guardian.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        school: bool,
        /// The pictures the learner tapped, in order, when their teacher
        /// turned picture codes on for the class.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        pictures: Vec<String>,
    },
    /// Is this adult's session with `learner` still running? Every
    /// later learner call asks the same question first.
    Check {
        learner: String,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        school: bool,
    },
    /// The adult ended it early, or Blue Eel ended it on time.
    End {
        learner: String,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        school: bool,
    },
    /// The learner finished a tracing during the session: kept only for
    /// the live grants on them that carry `progress` or `drawings`
    /// (`crate::grants::practice`). Blue Eel sends it only while
    /// [`LiveSession::shares`] says one does, and with the drawing only
    /// while [`LiveSession::drawings`] does. The answer is [`Kept`].
    Practice { learner: String, tracing: Tracing },
    /// The learner finished a tracing during a teacher's session: one
    /// more try on that letter or word for the class's progress. It has
    /// no place for a drawing, and one sent anyway is refused, because a
    /// school learner's drawings stay on the tablet (decision 0006 item
    /// 10). The answer is [`Kept`].
    Tried {
        learner: String,
        level: String,
        expression: String,
        passed: bool,
    },
}

impl SessionAction {
    /// Whether it is about a teacher's session, not a guardian's.
    #[must_use]
    pub fn for_school(&self) -> bool {
        match self {
            Self::Start { school, .. } | Self::Check { school, .. } | Self::End { school, .. } => {
                *school
            }
            Self::Practice { .. } => false,
            Self::Tried { .. } => true,
        }
    }

    /// Whether `body` is an action about a teacher's session.
    #[must_use]
    pub fn body_for_school(body: &str) -> bool {
        serde_json::from_str::<Self>(body).is_ok_and(|a| a.for_school())
    }
}

/// The answer to [`SessionAction::Practice`] and [`SessionAction::Tried`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Kept {
    /// How many grants kept it (1 for a class's progress): 0 when none carries it any more, and Blue
    /// Eel stops sending for the rest of the session.
    pub kept: usize,
}

/// The learners a guardian can start a session for, and the one running.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionPage {
    pub learners: Vec<SessionLearner>,
    pub lengths: Vec<u16>,
    /// This guardian's running sessions, newest first.
    pub running: Vec<LiveSession>,
}

/// One learner's picture to tap.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionLearner {
    pub id: String,
    pub nickname: String,
    /// One of Blue Eel's avatar names.
    pub avatar: String,
}

/// A session that hasn't ended.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LiveSession {
    pub learner: String,
    /// Seconds since the Unix epoch.
    pub ends_at: u64,
    /// Whether a live grant on the learner keeps their practice, so Blue
    /// Eel sends each finished tracing ([`SessionAction::Practice`]).
    /// False while `LEARNER_SHARING` is off. True for a teacher's session:
    /// Blue Eel sends [`SessionAction::Tried`] for the class's progress.
    #[serde(default)]
    pub shares: bool,
    /// Whether one of those grants carries `drawings`: only then does Blue
    /// Eel send the drawing with a tracing. Always false for a teacher's
    /// session, whose drawings stay on the tablet.
    #[serde(default)]
    pub drawings: bool,
}
