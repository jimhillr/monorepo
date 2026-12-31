//! What the ask-to-join routes send and take (sparkhill decision 0008
//! item 7). Blue Eel's `src/experts/ask/wire.rs` reads the same JSON.

use serde::{Deserialize, Serialize};

/// The adult's own request: `GET` answers it, `POST` an [`Action`]
/// changes it and answers it again. `auth_sdk_access_ui`'s request path,
/// answered by Blue Eel so it can keep a note and say "Not this time".
pub const PATH: &str = auth_sdk_access_ui::wire::REQUEST_PATH;

/// The longest note, in characters.
pub const MAX_NOTE: usize = 500;

/// How long "Not this time" shows after the admin declines: 30 days, as
/// long as a request waits.
pub const DECLINED_SECS: u64 = auth_sdk_authz::access::STALE_REQUEST_SECS;

/// Where an adult's request to be an expert stands.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum MyRequest {
    /// They haven't asked, or their request is more than 30 days old.
    None,
    /// Their request waits for the admin. `note` is what they wrote.
    Waiting { asked_at: u64, note: String },
    /// The admin appointed them; `agreed` once they accepted the expert
    /// agreement, which comes before any learner's practice.
    Approved { agreed: bool },
    /// The admin declined, within the last 30 days. They may ask again.
    Declined { declined_at: u64 },
}

/// What the adult did on their request page.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "action", rename_all = "snake_case", deny_unknown_fields)]
pub enum Action {
    /// Ask to join, or ask again, with a short note on who they are.
    Ask {
        note: String,
        /// "What should they call you?"; may be empty.
        #[serde(default, skip_serializing_if = "String::is_empty")]
        name: String,
    },
    /// Accept the expert agreement, once appointed: the version shown. An
    /// app from before versions sends none, which is never the newest.
    Agree {
        #[serde(default)]
        version: u32,
    },
}
