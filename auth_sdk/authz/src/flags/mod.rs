//! Per-user flags and personas ([decision 0007](../../docs/decisions/0007-per-user-flags-and-personas.md)),
//! behind the `flags` feature: one pattern for every app, set in its
//! management app.
//!
//! - **Declared in code** ([`decl`]): an app's `authz/flags.toml` and
//!   `authz/personas.toml`, checked against its `levels.toml` (PER-001 to
//!   PER-005).
//! - **Stored in the product's own D1** ([`sql`]): the state for everyone
//!   (`off`, `on`, `some`), per-user settings (holding `sub`s, never
//!   emails), and an append-only, hash-chained history, every change
//!   written in one batch with its history row.
//! - **Resolved fail-closed** ([`Resolved`]): a turned-on persona's
//!   choices, else the person's own setting, else the state for everyone,
//!   else the code default. Any store error gives the code defaults.
//! - **Personas only narrow** ([`FlagService::check`] and [`Session`]): a
//!   persona's level is intersected with the account's real levels, and a
//!   persona session touches only `sample` rows.
//! - **Served as `GET /v1/flags`** ([`api`]) by the product's API Worker.
//! - **Read in the browser** by `auth_sdk::flags`, from the list
//!   [`codegen`] writes at build time: none when the app declares none.

pub mod api;
mod chain;
pub mod codegen;
#[cfg(all(feature = "d1", target_arch = "wasm32"))]
mod d1;
pub mod decl;
mod error;
mod memory;
mod resolve;
mod sample;
mod service;
pub mod sql;
#[cfg(test)]
mod tests;

pub use crate::access::{ChainBreak, HistoryStart, StoreError};
pub use chain::verify;
#[cfg(all(feature = "d1", target_arch = "wasm32"))]
pub use d1::D1FlagStore;
pub use decl::{Flag, Flags, Persona, Personas, Sample};
pub use error::FlagError;
pub use memory::MemoryFlagStore;
pub use resolve::{ActivePersona, Resolved};
pub use sample::{SAMPLE_COLUMN, Session};
pub use service::FlagService;

/// How long a turned-on persona lasts: 8 hours, in seconds (item 5).
pub const PERSONA_SECS: u64 = 8 * 60 * 60;

/// How long a Worker keeps the states for everyone in memory: 60
/// seconds (item 2).
pub const STATES_CACHE_SECS: u64 = 60;

/// The flag column of a per-user row that holds a turned-on persona. It
/// can't be a flag key, which is a plain identifier.
pub const PERSONA_FLAG: &str = "@persona";

/// The `sub` of a history row that changed the state for everyone.
pub const EVERYONE: &str = "*";

/// A flag's state for everyone.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum State {
    /// Everyone gets the default.
    Off,
    /// Everyone gets the flag's `on` choice.
    On,
    /// Only the people with their own setting get anything but the default.
    Some,
}

impl State {
    /// Its word in the store.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::On => "on",
            Self::Some => "some",
        }
    }

    /// The state a stored word names, if any.
    #[must_use]
    pub fn parse(word: &str) -> Option<Self> {
        match word {
            "off" => Some(Self::Off),
            "on" => Some(Self::On),
            "some" => Some(Self::Some),
            _ => None,
        }
    }
}

/// One row of `<tenant>_flag_states`.
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize)]
pub struct StateRow {
    pub flag: String,
    /// `off`, `on` or `some`; anything else counts as no row.
    pub state: String,
    pub set_by: String,
    /// Seconds since the Unix epoch.
    pub set_at: u64,
}

/// One person's choice for one flag (or, with [`PERSONA_FLAG`], their
/// turned-on persona), a row of `<tenant>_flag_users`.
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize)]
pub struct UserSetting {
    pub sub: String,
    pub flag: String,
    pub choice: String,
    /// Seconds since the Unix epoch; after it the row counts as gone.
    pub expires_at: Option<u64>,
    /// The admin's `sub`, or their own for a persona.
    pub set_by: String,
    pub set_at: u64,
    /// Why, as the admin wrote it.
    pub why: String,
}

impl UserSetting {
    /// Whether it still counts at `now`.
    #[must_use]
    pub fn live(&self, now: u64) -> bool {
        self.expires_at.is_none_or(|end| now < end)
    }
}

/// One change to flags, a row of the append-only `<tenant>_flag_history`.
/// It holds `sub`s, never emails.
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize)]
pub struct HistoryEntry {
    /// 1 for the first row, then one more for each.
    pub id: u64,
    pub at: u64,
    pub actor_sub: String,
    /// Whose setting changed, or [`EVERYONE`] for a state.
    pub sub: String,
    /// The flag key, or [`PERSONA_FLAG`].
    pub flag: String,
    /// The state or choice before, or `None` when there was none.
    pub before: Option<String>,
    /// The state or choice after, or `None` when it was cleared.
    pub after: Option<String>,
    pub why: String,
    pub prev_hash: String,
    pub hash: String,
}

/// A change to the flag tables, written with its history row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Change {
    /// Sets (or replaces) a flag's state for everyone.
    SetState(StateRow),
    /// Sets (or replaces) one person's setting.
    SetUser(UserSetting),
    /// Deletes one person's setting.
    ClearUser { sub: String, flag: String },
}

/// Where an app keeps its flags. Every method is one statement, except
/// [`FlagStore::commit`], which is one batch: all of it or none.
#[allow(async_fn_in_trait)] // Used in one Worker at a time, never across threads.
pub trait FlagStore {
    /// Every state for everyone.
    async fn states(&self) -> Result<Vec<StateRow>, StoreError>;
    /// `sub`'s own settings, their persona included, expired ones too.
    async fn user_settings(&self, sub: &str) -> Result<Vec<UserSetting>, StoreError>;
    /// Every per-user setting, for the admin's Flags page.
    async fn all_user_settings(&self) -> Result<Vec<UserSetting>, StoreError>;
    /// The newest history row, if any.
    async fn last_entry(&self) -> Result<Option<HistoryEntry>, StoreError>;
    /// Every history row, oldest first.
    async fn history(&self) -> Result<Vec<HistoryEntry>, StoreError>;
    /// Where the history starts: from its first row, unless the app ends
    /// its oldest ones ([`HISTORY_SECS`]).
    async fn history_start(&self) -> Result<HistoryStart, StoreError> {
        Ok(HistoryStart::default())
    }
    /// Applies `change` and appends `entry` together. Fails, changing
    /// nothing, if `entry.id` is taken (someone else changed flags first).
    async fn commit(&self, change: &Change, entry: &HistoryEntry) -> Result<(), StoreError>;
}
