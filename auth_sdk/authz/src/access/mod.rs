//! Appointed access levels ([decision 0002](../../docs/decisions/0002-one-admin-appoints-access-levels.md)
//! items 1, 5 and 6), behind the `levels` feature.
//!
//! An app's admins are rows in its own store like every other level
//! ([decision 0006](../../docs/decisions/0006-admin-is-an-in-app-role.md),
//! [`Access::in_app`]), or, in an app that hasn't moved yet, one sealed
//! grant in the repo ([`Access::new`]). Everyone else holds a level an
//! admin gives them in the app. [`Access`] keeps those appointments in three tables of the app's own tenant through an
//! [`AccessStore`] (the `d1` feature's `D1Store` in a Worker,
//! [`MemoryStore`] in tests), and answers [`Access::check`] from them:
//!
//! - No row, a store error or a row naming a relation that isn't a level
//!   all mean "no", for admins in the app too. Only a sealed admin, read
//!   from the Worker's secret, still passes.
//! - An app with an admin never ends up with none: the logic refuses it
//!   ([`AccessError::LastAdmin`]) and so does the database
//!   ([`Sql::admin_migration`]).
//! - Removing someone takes effect on their next request.
//! - Every change and its history row are written in one batch, and the
//!   history is append-only and hash-chained ([`chain`]).
//! - An email is kept only on an open request, whose row goes when it is
//!   answered. After that a person is their account ID and the label an
//!   admin gave them ([`Names`], standards decision 0056).

mod admins;
#[cfg(test)]
mod admins_tests;
pub mod chain;
#[cfg(all(feature = "d1", target_arch = "wasm32"))]
mod d1;
pub(crate) mod ended;
mod error;
#[cfg(test)]
mod label_tests;
mod memory;
mod names;
mod service;
pub mod sql;
mod sql_admins;
#[cfg(test)]
pub(crate) mod tests;

pub use admins::{ADMIN_NOTICE_SECS, BOOTSTRAP_REASON, Bootstrap, RECOVER_REASON};
pub use chain::{ChainBreak, HistoryStart};
#[cfg(all(feature = "d1", target_arch = "wasm32"))]
pub use d1::D1Store;
pub use ended::{ACCESS_LOG, FLAGS_LOG, HISTORY_SECS};
pub use error::{AccessError, StoreError};
pub use memory::MemoryStore;
pub use names::{MAX_NAME, Names, name};
pub use service::Access;
pub use sql::Sql;
pub use sql_admins::{BREAK_GLASS_REASON, EVERY_ADMIN};

/// Requests older than this are deleted by [`Access::prune_requests`]:
/// 30 days, in seconds.
pub const STALE_REQUEST_SECS: u64 = 30 * 24 * 60 * 60;

/// Someone signed in without access, asking for it. The email is from
/// their verified token, and the name is what they typed: both are here
/// only so the admin can tell who is asking, and go with the row.
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize)]
pub struct AccessRequest {
    pub sub: String,
    #[serde(default)]
    pub name: Option<String>,
    pub email: String,
    /// Seconds since the Unix epoch.
    pub requested_at: u64,
}

/// One person's level.
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize)]
pub struct Appointment {
    pub sub: String,
    /// A level's relation, such as `domain_expert`.
    pub relation: String,
    /// What the admins call them, such as "Ana, school therapist". Never
    /// an email, and it goes with the row.
    #[serde(default)]
    pub label: Option<String>,
    /// Always `None`, except in an app whose tables still keep emails
    /// ([`Names::Emails`], [`Names::Moving`]).
    #[serde(default)]
    pub email: Option<String>,
    /// The admin's `sub`.
    pub appointed_by: String,
    /// Seconds since the Unix epoch.
    pub appointed_at: u64,
}

/// One change to who holds what. It holds `sub`s, never emails.
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize)]
pub struct HistoryEntry {
    /// 1 for the first row, then one more for each.
    pub id: u64,
    /// Seconds since the Unix epoch.
    pub at: u64,
    pub actor_sub: String,
    pub sub: String,
    /// The level before, or `None` for an appointment.
    pub level_before: Option<String>,
    /// The level after, or `None` for a removal.
    pub level_after: Option<String>,
    pub reason: String,
    pub prev_hash: String,
    pub hash: String,
}

/// A change to the appointments table, written with its history row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Change {
    /// A new row; their access request, if any, is deleted with it.
    Appoint(Appointment),
    /// A new level for someone who has a row.
    ChangeLevel { sub: String, relation: String },
    /// Their row is deleted.
    Remove { sub: String },
}

/// Where an app keeps its appointments. Every method is one statement,
/// except [`AccessStore::commit`], which is one batch: all of it or none.
#[allow(async_fn_in_trait)] // Used in one Worker at a time, never across threads.
pub trait AccessStore {
    /// What this app's tables keep to tell people apart.
    fn names(&self) -> Names {
        Names::Labels
    }
    /// `sub`'s row, if any.
    async fn appointment(&self, sub: &str) -> Result<Option<Appointment>, StoreError>;
    /// Every row, oldest first.
    async fn appointments(&self) -> Result<Vec<Appointment>, StoreError>;
    /// Every request, oldest first.
    async fn requests(&self) -> Result<Vec<AccessRequest>, StoreError>;
    /// Adds a request, or refreshes one.
    async fn put_request(&self, request: &AccessRequest) -> Result<(), StoreError>;
    /// Deletes `sub`'s request, if any.
    async fn delete_request(&self, sub: &str) -> Result<(), StoreError>;
    /// Deletes requests made before `cutoff`.
    async fn delete_requests_before(&self, cutoff: u64) -> Result<(), StoreError>;
    /// Sets or clears the label on `sub`'s row, if they have one.
    async fn set_label(&self, sub: &str, label: Option<&str>) -> Result<(), StoreError>;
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
    /// nothing, if `entry.id` is taken (someone else changed access first)
    /// or the change doesn't apply.
    async fn commit(&self, change: &Change, entry: &HistoryEntry) -> Result<(), StoreError>;
}
