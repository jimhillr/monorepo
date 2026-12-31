//! What the Worker's ask-to-join routes send and take, as its
//! `src/asks/wire.rs` defines them (sparkhill decision 0008 item 7).

use serde::{Deserialize, Serialize};

/// The adult's own request.
pub const PATH: &str = auth_sdk_access_ui::wire::REQUEST_PATH;

/// The longest note, in characters.
pub const MAX_NOTE: usize = 500;

/// Where an adult's request to be an expert stands.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum MyRequest {
    None,
    Waiting { asked_at: u64, note: String },
    Approved { agreed: bool },
    Declined { declined_at: u64 },
}

/// What the adult did.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "action", rename_all = "snake_case")]
pub enum Action {
    Ask {
        note: String,
        /// "What should they call you?"; may be empty.
        #[serde(skip_serializing_if = "String::is_empty")]
        name: String,
    },
    /// The version of the expert agreement on the page.
    Agree { version: u32 },
}
