//! What the service keeps about an account that is being deleted.

use auth_sdk_account::wire::{AccountState, Standing};
use product_db::{Column, Index, Kind, Table};
use serde::{Deserialize, Serialize};

/// One row per account being deleted, kept or lately erased.
pub static ACCOUNTS: Table = Table {
    name: "accounts",
    columns: &[
        // SHA-256 of the account ID.
        Column::new("sub_hash", Kind::Text),
        // The account ID; NULL once erased.
        Column::optional("sub", Kind::Text),
        Column::new("phase", Kind::Text),
        Column::new("rev", Kind::Integer),
        Column::new("requested_at", Kind::Integer),
        Column::new("erase_at", Kind::Integer),
        Column::optional("blocked_at", Kind::Integer),
        Column::optional("erased_at", Kind::Integer),
        // When the cron looks at it again.
        Column::new("next_at", Kind::Integer),
    ],
    key: &["sub_hash"],
    indexes: &[Index {
        name: "accounts_by_next_at",
        columns: &["next_at"],
    }],
};

/// The last revision each product applied.
pub static ANSWERS: Table = Table {
    name: "answers",
    columns: &[
        Column::new("sub_hash", Kind::Text),
        Column::new("product", Kind::Text),
        Column::new("rev", Kind::Integer),
    ],
    key: &["sub_hash", "product"],
    indexes: &[],
};

/// Where an account is on its way out (or back).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Phase {
    /// Closed everywhere; it can still be kept.
    Deleted,
    /// Kept: being opened everywhere again.
    Kept,
    /// Past undoing: they can't sign in, and their last token runs out.
    Blocked,
    /// Every product is erasing its rows.
    Erasing,
    /// Gone.
    Erased,
}

impl Phase {
    /// As it is stored.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Deleted => "deleted",
            Self::Kept => "kept",
            Self::Blocked => "blocked",
            Self::Erasing => "erasing",
            Self::Erased => "erased",
        }
    }
}

/// A row of [`ACCOUNTS`].
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Row {
    pub sub_hash: String,
    pub sub: Option<String>,
    pub phase: Phase,
    pub rev: u64,
    pub requested_at: u64,
    pub erase_at: u64,
    pub blocked_at: Option<u64>,
    pub next_at: u64,
}

/// What the person sees. An erased account that signs in again (a Google
/// sign-in keeps its ID) is a new one.
pub(super) fn state(row: Option<&Row>) -> AccountState {
    match row.map(|r| (r.phase, r.erase_at)) {
        None | Some((Phase::Kept | Phase::Erased, _)) => AccountState::Open,
        Some((Phase::Deleted, erase_at)) => AccountState::Deleted { erase_at },
        Some((Phase::Blocked | Phase::Erasing, _)) => AccountState::Erasing,
    }
}

/// How products must treat it.
pub(super) fn standing(row: Option<&Row>) -> Standing {
    match row.map(|r| (r.phase, r.erase_at)) {
        None | Some((Phase::Kept | Phase::Erased, _)) => Standing::Open,
        Some((Phase::Deleted | Phase::Blocked, erase_at)) => Standing::Closed { erase_at },
        Some((Phase::Erasing, _)) => Standing::Erase,
    }
}
