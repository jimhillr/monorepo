//! The JSON the management app, Blue Eel and the Worker exchange about
//! guardians, their learners and paired devices (sparkhill decision 0006,
//! phase 1). Nothing here is reachable while `GUARDIAN_SIGN_UP` is off.

use serde::{Deserialize, Serialize};

/// The management app's route, with the adult's Auth0 token and a
/// verified email: `GET` their [`GuardianPage`], `POST` a
/// [`GuardianAction`].
pub const GUARDIAN_PATH: &str = "/api/guardian";

/// Blue Eel's route, with the device's learner key: `POST` a
/// [`PairRequest`] to pair, `GET` the learner the device is paired to
/// ([`Paired`]).
pub const PAIR_PATH: &str = "/api/learner/pair";

/// The most learners one guardian adds.
pub const MAX_LEARNERS: usize = 10;

/// The most guardians one learner has: the one who added them and one
/// they invite.
pub const MAX_GUARDIANS: usize = 2;

/// The most devices paired to one learner.
pub const MAX_DEVICES: usize = 5;

/// How long a pairing code works.
pub const PAIR_SECONDS: u64 = 10 * 60;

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
    /// role they confirm, and the notice version they were shown.
    ConfirmAdult {
        role: Role,
        birth_year: u16,
        notice: u32,
    },
    /// Add a learner the guardian looks after.
    AddLearner { nickname: String, avatar: String },
    /// A pairing code for one of their learners, to show as a QR code.
    PairDevice { learner: String, device: String },
    /// Unpair a device: its key is refused at once.
    Unpair { learner: String, device: String },
    /// An invite code for a second guardian.
    InviteGuardian { learner: String },
    /// Become a learner's second guardian with an invite code.
    AcceptInvite { code: String },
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
    /// `None` until they answer the adult question.
    pub adult: Option<Adult>,
    pub learners: Vec<LearnerProfile>,
    /// A code just made by [`GuardianAction::PairDevice`] or
    /// [`GuardianAction::InviteGuardian`], shown once.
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
    pub devices: Vec<Device>,
}

/// One paired device.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Device {
    /// The first 8 hex digits of its key's hash: enough to unpair it.
    pub id: String,
    pub name: String,
    pub paired_at: u64,
    /// Days since the Unix epoch.
    pub last_seen_day: u64,
}

/// A one-time code.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Code {
    /// `pair` or `invite`.
    pub kind: String,
    /// Ten letters and digits, without look-alikes.
    pub code: String,
    pub expires_at: u64,
}

/// What Blue Eel sends to pair, with the device's learner key.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PairRequest {
    pub code: String,
}

/// The learner a device is paired to, for the avatar to tap.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Paired {
    pub nickname: String,
    pub avatar: String,
}

/// One item of the learner notice, as the app shows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NoticeItem {
    /// The consent level it is kept at: 0 for guardians' own records, 2
    /// only while a learner shares.
    pub level: u8,
    pub says: String,
}
