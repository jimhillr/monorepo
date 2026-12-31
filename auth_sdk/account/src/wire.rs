//! What goes over the wire. Times are unix milliseconds.

use serde::{Deserialize, Serialize};

/// Where a product's Worker answers the browser: `GET` reads the
/// account's state and `POST` takes an [`Ask`].
pub const PATH: &str = "/api/account/deletion";

/// Where a product's Worker hears from the account service that somebody's
/// [`Standing`] changed.
pub const CHANGED_PATH: &str = "/api/account/deletion/changed";

/// The host both Workers use over the service binding. Cloudflare routes
/// no public traffic to it, so a request from the internet never has it.
pub const INTERNAL_HOST: &str = "account.internal";

/// Days a person has to change their mind (PRIV-302).
pub const UNDO_DAYS: u64 = 90;

/// What the person sees of their account.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum AccountState {
    /// Nothing is being deleted.
    Open,
    /// Deleted, and erased at `erase_at` unless they keep it. Sign-in shows
    /// only **Keep my account**.
    Deleted { erase_at: u64 },
    /// Being erased for good. It can't be undone.
    Erasing,
}

/// What the person asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Action {
    /// Delete, with [`UNDO_DAYS`] to undo.
    Delete,
    /// Delete with no undo.
    EraseNow,
    /// **Keep my account**.
    Keep,
}

impl Action {
    /// Whether it needs a sign-in from the last hour (PRIV-201). Keeping
    /// an account takes nothing away, so any sign-in will do.
    #[must_use]
    pub fn needs_recent_sign_in(self) -> bool {
        self != Self::Keep
    }
}

/// The body of a `POST` to [`PATH`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ask {
    pub action: Action,
    /// The ID token of a sign-in made with `max_age`, which says when they
    /// signed in. Needed when [`Action::needs_recent_sign_in`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id_token: Option<String>,
}

/// The body of any answer but a 200.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Refused {
    /// Why, in words for the person.
    pub error: String,
    /// They only need to sign in again and ask once more.
    #[serde(default)]
    pub sign_in_again: bool,
}

/// How a product must treat an account.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "standing", rename_all = "snake_case")]
pub enum Standing {
    /// As usual.
    Open,
    /// Hide everything they have and refuse everything but
    /// **Keep my account**.
    Closed { erase_at: u64 },
    /// Delete everything they have, for good.
    Erase,
}

/// A [`Standing`] and its revision, which grows with every change.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Current {
    pub rev: u64,
    #[serde(flatten)]
    pub standing: Standing,
}

/// Whose standing: the body of a call to [`CHANGED_PATH`], and of a
/// product's question to the account service.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Who {
    pub sub: String,
}

/// A product's answer once it has applied a [`Current`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Applied {
    pub rev: u64,
}

/// Where the account service says which deletions are stuck. Only counts
/// and names of what they wait on, so pane may ask it.
pub const STUCK_PATH: &str = "/v1/stuck";

/// Accounts that have waited more than a day for something that takes
/// minutes or hours. Never whose they are.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stuck {
    pub accounts: usize,
    /// There may be more: the service looks at a limited number at once.
    #[serde(default)]
    pub or_more: bool,
    /// What they wait on. One account can wait on several.
    pub waiting_on: Vec<WaitingOn>,
}

/// One thing that holds accounts up.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WaitingOn {
    /// A product's name, `auth0`, or `the hourly run`.
    pub name: String,
    pub accounts: usize,
}

/// Looks up an account's email: a product's Worker `POST`s an [`EmailOf`]
/// to `/v1/<product>/email` on the account service.
pub const EMAIL_LOOKUP: &str = "email";

/// Looks up the account behind an email: an [`AccountWith`] to
/// `/v1/<product>/account`.
pub const ACCOUNT_LOOKUP: &str = "account";

/// Why a product needs somebody's email.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Why {
    /// To send them a notice now.
    Notice,
    /// Somebody who gave them access pressed **Show current email**.
    Check,
}

impl Why {
    /// As it is sent and counted.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Notice => "notice",
            Self::Check => "check",
        }
    }
}

/// Whose email, and why.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EmailOf {
    pub sub: String,
    pub why: Why,
}

/// The confirmed email, or nothing. What holds an address has no `Debug`,
/// so it can't be logged by mistake.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EmailFound {
    pub email: Option<String>,
}

/// An email as somebody typed it.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccountWith {
    pub email: String,
}

/// The account with that confirmed email, or nothing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccountFound {
    pub sub: Option<String>,
}
