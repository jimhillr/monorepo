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
    Start { learner: String, minutes: u16 },
    /// Is this guardian's session with `learner` still running? Every
    /// later learner call asks the same question first.
    Check { learner: String },
    /// The guardian ended it early, or Blue Eel ended it on time.
    End { learner: String },
    /// The learner finished a tracing during the session: kept only for
    /// the live grants on them that carry `progress` or `drawings`
    /// (`crate::grants::practice`). Blue Eel sends it only while
    /// [`LiveSession::shares`] says one does. The answer is [`Kept`].
    Practice { learner: String, tracing: Tracing },
}

/// The answer to [`SessionAction::Practice`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Kept {
    /// How many grants kept it: 0 when none carries it any more, and Blue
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
    /// False while `LEARNER_SHARING` is off.
    #[serde(default)]
    pub shares: bool,
}
