//! The JSON Blue Eel and the Worker exchange about grants (sparkhill
//! decision 0006 item 5, rights phase 3). Nothing here is reachable while
//! `GUARDIAN_SIGN_UP` is off, or while `LEARNER_SHARING` is off for
//! someone the admin hasn't turned the `learner_sharing` flag on for.

use serde::{Deserialize, Serialize};

use crate::guardians::wire::InvitationKind;

/// The route, with the adult's Auth0 token and a verified email: `GET`
/// their [`GrantsPage`], `POST` a [`GrantsAction`].
pub const GRANTS_PATH: &str = "/api/grants";

const DAY: u64 = 24 * 60 * 60;

/// How long a request or a link waits for an answer before it is dropped.
pub const REQUEST_SECONDS: u64 = 14 * DAY;

/// How long an expert's grant lasts. An educator's lasts until the next
/// 31 July (`super::check::term`).
pub const EXPERT_SECONDS: u64 = 90 * DAY;

/// No grant lasts longer than this from when it was approved or renewed.
pub const LONGEST_SECONDS: u64 = 365 * DAY;

/// The most live grants one learner has, as decision 0005 allowed experts.
pub const MAX_GRANTS: usize = 5;

/// The consent method a signed consent form meets, as `consent.toml`
/// names it for level 2 (Jim, 2026-12-21).
pub const SIGNED_FORM: &str = "signed-form";

/// The largest signed form kept: a scan or a phone photo at a modest
/// size. D1 keeps a row up to 2 MB, and the form travels as base64.
pub const MAX_FORM_BYTES: usize = 1_000_000;

/// Who receives a grant.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// A domain expert the admin appointed, past the expert agreement.
    Expert,
    /// An adult who confirmed they teach, with a verified email.
    Educator,
}

/// What a grant shares (decision 0006 item 5).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Scope {
    /// Which letters and words, tries, passes and when.
    Progress,
    /// The newest 3 drawings of each letter or word.
    Drawings,
    /// Educators only: setting which letters, words and modes.
    Programs,
    /// Educators only: starting the learner's timed practice on their own
    /// tablet (`crate::sessions::educator`), whose tries and passes this
    /// grant keeps.
    Sessions,
}

/// What a signed-in adult asks for. Unknown fields are refused.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "action", rename_all = "snake_case", deny_unknown_fields)]
pub enum GrantsAction {
    /// A guardian shares a learner with an expert by the expert's email,
    /// approving it as they do.
    Share {
        learner: String,
        email: String,
        /// What the guardian calls them; may be empty.
        #[serde(default, skip_serializing_if = "String::is_empty")]
        label: String,
        scopes: Vec<Scope>,
        notice: u32,
    },
    /// A guardian makes a share link for one learner, approved now, that
    /// an expert or educator accepts on `/join`.
    ShareLink {
        learner: String,
        kind: Kind,
        scopes: Vec<Scope>,
        notice: u32,
    },
    /// An expert or educator makes a follow link to hand to a family.
    FollowLink {
        kind: Kind,
        scopes: Vec<Scope>,
        /// "What should they call you?"; may be empty.
        #[serde(default, skip_serializing_if = "String::is_empty")]
        name: String,
    },
    /// The expert or educator accepts a guardian's share link.
    AcceptShare {
        code: String,
        /// "What should they call you?"; may be empty.
        #[serde(default, skip_serializing_if = "String::is_empty")]
        name: String,
    },
    /// A guardian approves a follow link for one of their learners.
    AcceptFollow {
        code: String,
        learner: String,
        /// What the guardian calls them; empty for the name they gave.
        #[serde(default, skip_serializing_if = "String::is_empty")]
        label: String,
        notice: u32,
    },
    /// Blue Eel's Share panel, during the guardian's learner session:
    /// a request the guardian approves later in guardian mode.
    Ask {
        learner: String,
        email: String,
        scopes: Vec<Scope>,
    },
    /// A guardian approves a waiting request.
    Approve {
        request: String,
        /// What the guardian calls them; may be empty.
        #[serde(default, skip_serializing_if = "String::is_empty")]
        label: String,
        notice: u32,
    },
    /// A guardian calls whoever holds a live grant `label` from now on;
    /// empty for nothing.
    SetLabel { grant: String, label: String },
    /// A guardian asks which email whoever holds a live grant signs in
    /// with now ([`GrantsPage::signs_in_with`]).
    ShowEmail { grant: String },
    /// A guardian declines a waiting request.
    Decline { request: String },
    /// A guardian renews a grant for another term from now.
    Renew { grant: String, notice: u32 },
    /// A guardian or the grantee ends a grant at once.
    Revoke { grant: String },
    /// The grantee opens a learner shared with them: in the history.
    Open { grant: String },
    /// The expert or educator confirms the guardian signed the consent
    /// form, uploading it: the grant waiting for it goes live.
    ConfirmConsent {
        grant: String,
        /// The signed form (a PDF, JPEG or PNG) in base64, at most
        /// [`MAX_FORM_BYTES`] once decoded.
        form: String,
    },
}

/// What the grants part of guardian mode, and an expert's or educator's
/// learners, show.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GrantsPage {
    /// The learner notice version an approval must name.
    pub notice: u32,
    /// Requests waiting for this guardian, oldest first.
    pub waiting: Vec<Waiting>,
    /// Live grants on this guardian's learners.
    pub given: Vec<Given>,
    /// Live grants this adult holds as an expert or educator.
    pub held: Vec<Held>,
    /// A link's code just made, shown once.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code: Option<GrantCode>,
    /// The learner just opened.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub opened: Option<Held>,
    /// What the grant just opened keeps: its counts with `progress`, its
    /// drawings with `drawings`, from when it went live.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub practice: Option<crate::progress::Practice>,
    /// The email [`GrantsAction::ShowEmail`] looked up, shown once.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub signs_in_with: Option<SignsInWith>,
}

/// The email somebody signs in with now, looked up for one answer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SignsInWith {
    /// The grant they hold.
    pub grant: String,
    /// `None` when they have no confirmed email.
    pub email: Option<String>,
}

/// A request a guardian answers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Waiting {
    pub id: String,
    pub learner: String,
    pub nickname: String,
    pub email: String,
    pub kind: Kind,
    pub scopes: Vec<Scope>,
    /// Seconds since the Unix epoch.
    pub expires_at: u64,
}

/// A grant on one of the guardian's learners.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Given {
    pub id: String,
    pub learner: String,
    pub nickname: String,
    /// What a guardian calls them, or the name they gave.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// Shown only without a label. Still sent with one, for a Blue Eel from
    /// before labels (`sparkhill/issues/blue-eel-emails-2-stop.md`).
    pub email: String,
    pub kind: Kind,
    pub scopes: Vec<Scope>,
    pub approved_at: u64,
    pub expires_at: u64,
    /// The guardian approved it, and it waits for the expert or educator
    /// to confirm the signed consent form; `expires_at` is when the wait
    /// ends by itself.
    #[serde(default)]
    pub waiting_for_form: bool,
}

/// A learner shared with this adult. Opening it shows the practice the
/// grant kept ([`GrantsPage::practice`]).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Held {
    pub id: String,
    pub learner: String,
    pub nickname: String,
    pub avatar: String,
    pub kind: Kind,
    pub scopes: Vec<Scope>,
    pub expires_at: u64,
    /// Whether a guardian paused the learner, so they can't practice.
    #[serde(default)]
    pub paused: bool,
    /// A guardian wants to share, and nothing is shared until this adult
    /// gets their signed consent form and uploads it
    /// ([`GrantsAction::ConfirmConsent`]); `expires_at` is when the wait
    /// ends by itself.
    #[serde(default)]
    pub waiting_for_form: bool,
}

/// A link's code, shown once: `/join#code=...`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GrantCode {
    pub kind: InvitationKind,
    pub code: String,
    pub expires_at: u64,
}
