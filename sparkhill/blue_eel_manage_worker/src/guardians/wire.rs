//! The JSON the management app and the Worker exchange about guardians
//! and their learners (sparkhill decision 0006,
//! phase 1). Nothing here is reachable while `GUARDIAN_SIGN_UP` is off.

use serde::{Deserialize, Serialize};

/// The management app's route, with the adult's Auth0 token and a
/// verified email: `GET` their [`GuardianPage`], `POST` a
/// [`GuardianAction`].
pub const GUARDIAN_PATH: &str = "/api/guardian";

/// The most learners one guardian adds.
pub const MAX_LEARNERS: usize = 10;

/// The most guardians one learner has: the one who added them and one
/// they invite.
pub const MAX_GUARDIANS: usize = 2;

/// How long an invite to a second guardian works.
pub const INVITE_SECONDS: u64 = 14 * 24 * 60 * 60;

/// An adult role someone confirms on first use (decision 0006 item 2).
/// Experts confirm through the expert agreement instead.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    /// A learner's parent or legal guardian.
    Guardian,
    /// Someone who teaches.
    Educator,
}

/// What a signed-in adult asks for. Unknown fields are refused, so a
/// birthday or a full name sent by mistake is never kept.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "action", rename_all = "snake_case", deny_unknown_fields)]
pub enum GuardianAction {
    /// The neutral adult question: their year of birth (never kept), the
    /// role they confirm, and the notice version they were shown. The year
    /// is asked once: an adult who confirmed one role adds the other
    /// without it.
    ConfirmAdult {
        role: Role,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        birth_year: Option<u16>,
        notice: u32,
    },
    /// Agree to the learner notice as it is now, after it changed
    /// ([`GuardianPage::agree_again`]): the version shown.
    AgreeNotice { notice: u32 },
    /// Add a learner the guardian looks after.
    AddLearner { nickname: String, avatar: String },
    /// An invite code for a second guardian.
    InviteGuardian { learner: String },
    /// Become a learner's second guardian with an invite code.
    AcceptInvite { code: String },
    /// Everything kept about one learner, for their Data page (decision
    /// 0006 item 7): answers a [`DataPage`].
    Data { learner: String },
    /// A zip of one learner's data, or of the whole account when
    /// `learner` is `None`: answers an [`ExportFile`].
    Export {
        #[serde(default)]
        learner: Option<String>,
    },
    /// Correct a learner's nickname and picture.
    Correct {
        learner: String,
        nickname: String,
        avatar: String,
    },
    /// Stop a learner's sessions until resumed; kept data stays.
    Pause { learner: String },
    /// Let a paused learner's sessions start again.
    Resume { learner: String },
    /// Delete a learner and everything kept about them, in one batch.
    DeleteLearner { learner: String },
    /// Delete this adult's account: every learner only they look after
    /// goes as [`GuardianAction::DeleteLearner`] does; a learner with a
    /// second guardian stays with them.
    DeleteAccount,
}

impl GuardianAction {
    /// Whether it keeps or shares something new, which waits until the
    /// adult agreed to the learner notice as it is now (standards decision
    /// 0057). Their data rights never wait.
    #[must_use]
    pub fn needs_newest_notice(&self) -> bool {
        match self {
            Self::AddLearner { .. }
            | Self::InviteGuardian { .. }
            | Self::AcceptInvite { .. }
            | Self::Resume { .. } => true,
            Self::ConfirmAdult { .. }
            | Self::AgreeNotice { .. }
            | Self::Data { .. }
            | Self::Export { .. }
            | Self::Correct { .. }
            | Self::Pause { .. }
            | Self::DeleteLearner { .. }
            | Self::DeleteAccount => false,
        }
    }
}

/// Anyone's route, signed in or not (sparkhill decision 0008 item 8):
/// `POST` a [`JoinAsk`] and get the [`Invitation`] its code opens. It
/// never says who made the code or for which learner.
pub const JOIN_PATH: &str = "/api/join";

/// What Blue Eel's `/join` page asks about: a code as typed or as a link
/// carried it. Unknown fields are refused.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct JoinAsk {
    pub code: String,
}

/// The kinds of invitation (decision 0008 item 8).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InvitationKind {
    /// Join a learner as their second guardian.
    SecondGuardian,
    /// An expert or educator asks to follow one of the family's learners
    /// (rights phase 3): a guardian approves it for one learner.
    FollowLearner,
    /// A guardian shares one learner with an expert or educator (rights
    /// phase 3), approved as they made it.
    ShareLearner,
    /// A school learner's claim code from their educator (rights phase
    /// 6): a guardian becomes the learner's guardian.
    SchoolLearner,
}

/// What `/join` may show before sign-in: the kind of invitation and when
/// it ends, never a name, a learner or an email.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Invitation {
    pub kind: InvitationKind,
    /// Seconds since the Unix epoch.
    pub expires_at: u64,
}

/// What the Guardian page shows.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GuardianPage {
    /// Whether sign-up is open where the adult is (`consent.toml`).
    pub open: bool,
    /// The learner notice version the app must show before the adult
    /// question.
    pub notice: u32,
    /// That notice's items, from `docs/privacy/learner-notice.toml`, so
    /// the app shows the very words the Worker holds the adult to.
    #[serde(default)]
    pub notice_items: Vec<NoticeItem>,
    /// What changed, when they agreed to an older notice: the app shows it
    /// with the notice and asks them to agree before anything new.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agree_again: Option<String>,
    /// `None` until they answer the adult question.
    pub adult: Option<Adult>,
    pub learners: Vec<LearnerProfile>,
    /// An invite code just made by [`GuardianAction::InviteGuardian`],
    /// shown once.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code: Option<Code>,
}

/// What the adult confirmed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Adult {
    pub guardian: bool,
    pub educator: bool,
    /// Seconds since the Unix epoch.
    pub confirmed_at: u64,
}

/// One learner the guardian looks after.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LearnerProfile {
    pub id: String,
    pub nickname: String,
    pub avatar: String,
    pub consent_level: u8,
    /// How many guardians they have, this one included.
    pub guardians: u8,
    /// Whether a guardian paused them: no session starts until resumed.
    #[serde(default)]
    pub paused: bool,
}

/// A one-time code.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Code {
    /// `invite`.
    pub kind: String,
    /// Ten letters and digits, without look-alikes.
    pub code: String,
    pub expires_at: u64,
}

/// One item of the learner notice, as the app shows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NoticeItem {
    /// The consent level it is kept at: 0 for guardians' own records, 2
    /// only while a learner shares.
    pub level: u8,
    pub says: String,
}

/// Everything Blue Eel keeps about one learner (decision 0006 item 7),
/// for the guardian's Data page and inside an export. Other adults are
/// named by their part (`you`, `another guardian`), never by their
/// account ID or email.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DataPage {
    pub learner: LearnerProfile,
    /// Seconds since the Unix epoch.
    pub created_at: u64,
    /// Who added them: `you`, `another guardian` or `their teacher`.
    pub created_by: String,
    pub guardians: Vec<DataGuardian>,
    /// Invite codes still waiting to be used. Only their end is kept to
    /// show; the code itself is never kept.
    pub invites: Vec<DataInvite>,
    /// Experts and educators the learner is shared with (rights phase 3),
    /// expired ones too until the daily sweep (`crate::retention`) deletes them.
    #[serde(default)]
    pub grants: Vec<DataGrant>,
    /// The signed consent forms kept behind the learner's grants (consent
    /// level 2, Jim 2026-12-21): what each is, never the form.
    #[serde(default)]
    pub consent_forms: Vec<DataForm>,
    /// The program they practice, if a guardian or an educator set one
    /// (sparkhill decision 0002 item 7).
    #[serde(default)]
    pub program: Option<DataProgram>,
    /// The practice each grant kept (its counts and drawings), ended
    /// grants' too until they are deleted.
    #[serde(default)]
    pub practice: Vec<crate::progress::DataPractice>,
    /// The class they are in at school and how they did in it, while the
    /// school's link lasts (sparkhill decision 0006 item 10).
    #[serde(default)]
    pub school: Option<DataSchool>,
    /// The learner's history, oldest first.
    pub history: Vec<DataEvent>,
}

/// A learner's program on their Data page.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DataProgram {
    pub name: String,
    /// The letters and words, in order.
    pub practice: Vec<String>,
    /// `Tracing`, `Pattern`, `Freeform`, or empty for the learner's own.
    pub technique: String,
    /// `you`, `another guardian` or `an educator`.
    pub set_by: String,
    /// Seconds since the Unix epoch.
    pub set_at: u64,
}

/// What a learner's school keeps, on their Data page.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DataSchool {
    /// When their teacher added them, in seconds since the Unix epoch.
    pub since: u64,
    /// When the school's link and all of this end by themselves.
    pub ends_at: u64,
    /// Tries and passes in their teacher's sessions, newest first; never
    /// a drawing.
    pub letters: Vec<crate::progress::LetterProgress>,
}

/// One of a learner's guardians.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DataGuardian {
    /// `you` or `another guardian`.
    pub who: String,
    /// Seconds since the Unix epoch.
    pub since: u64,
}

/// An invite code waiting to be used.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DataInvite {
    /// `you`, `another guardian` or `their teacher`.
    pub made_by: String,
    /// Seconds since the Unix epoch.
    pub expires_at: u64,
}

/// A grant to an expert or educator (rights phase 3).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DataGrant {
    /// `expert` or `educator`.
    pub kind: String,
    /// `progress`, `drawings` or `programs`.
    pub scopes: Vec<String>,
    /// Seconds since the Unix epoch.
    pub expires_at: u64,
    /// The grant's ID, for renewing or revoking it.
    #[serde(default)]
    pub id: String,
    /// The expert's or educator's email, as the guardian knows them.
    #[serde(default)]
    pub email: String,
    /// Seconds since the Unix epoch.
    #[serde(default)]
    pub approved_at: u64,
}

/// A signed consent form Blue Eel keeps for one grant.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DataForm {
    /// The grant it confirms, as [`DataGrant::id`].
    pub grant: String,
    /// `signed-form`.
    pub method: String,
    /// When the expert or educator uploaded it, in seconds since the Unix
    /// epoch.
    pub confirmed_at: u64,
    /// `application/pdf`, `image/jpeg` or `image/png`.
    pub content_type: String,
    pub bytes: u64,
    /// The SHA-256 of the form as uploaded, to check a copy against.
    pub sha256: String,
    /// The version of the consent form's wording.
    #[serde(default)]
    pub wording: u32,
}

/// One row of the learner's history.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DataEvent {
    /// Seconds since the Unix epoch.
    pub at: u64,
    /// `you`, `another guardian`, `an expert or educator`, `their teacher`
    /// or `Blue Eel`.
    pub who: String,
    /// The event's name, such as `learner_created`.
    pub event: String,
    /// The event's detail, with any account ID named by its part.
    pub detail: String,
}

/// An export (decision 0006 item 7): a zip the Worker built, base64 in
/// JSON so the app saves it as a file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExportFile {
    /// Such as `blue-eel-robin-2026-12-21.zip`.
    pub file_name: String,
    pub zip_base64: String,
}
