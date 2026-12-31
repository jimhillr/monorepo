//! The SQL for the three flag tables in a product's tenant (decision 0007
//! item 2), shared by the D1 store and the SQLite tests so both run the
//! same statements. Like the access tables ([`crate::access::sql`]), the
//! tenant is a checked identifier written into the SQL, and every value is
//! a bound `?N` parameter.

pub use crate::access::sql::{Statement, Value};

use crate::Error;
use crate::access::{FLAGS_LOG, ended};

use super::{Change, HistoryEntry};

/// The statements for one tenant's flag tables.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sql {
    tenant: String,
    /// The history ends its oldest rows ([`Sql::ending`]).
    ends: bool,
}

impl Sql {
    /// The statements for `tenant`, such as `blue_eel`.
    ///
    /// # Errors
    ///
    /// [`Error::BadReference`] unless `tenant` is a plain identifier.
    pub fn new(tenant: &str) -> Result<Self, Error> {
        crate::access::Sql::new(tenant)?;
        Ok(Self {
            tenant: tenant.to_owned(),
            ends: false,
        })
    }

    /// The migration that lets the flags history end, as
    /// [`crate::access::Sql::end_migration`] does the access history.
    #[must_use]
    pub fn end_migration(&self) -> String {
        let t = &self.tenant;
        format!(
            "-- The `{t}` tenant's flags history may end after three years, from\n\
             -- auth_sdk_authz::flags::sql::Sql::end_migration.\n{}",
            ended::end_history(t, FLAGS_LOG, "flag")
        )
    }

    /// The statements for tables with [`Sql::end_migration`].
    #[must_use]
    pub fn ending(self) -> Self {
        Self { ends: true, ..self }
    }

    /// Where the flags history starts, as [`crate::access::HistoryStart`];
    /// `None` when it never ends.
    #[must_use]
    pub fn history_start(&self) -> Option<String> {
        self.ends.then(|| ended::start(&self.tenant, FLAGS_LOG))
    }

    /// The migration that makes the tables and the triggers that keep the
    /// history append-only. An app commits it as one of its D1 migrations;
    /// it is safe to run twice.
    #[must_use]
    pub fn migration(&self) -> String {
        let t = &self.tenant;
        format!(
            "-- Flag tables for the `{t}` tenant (auth_sdk decision 0007 item 2),\n\
             -- from auth_sdk_authz::flags::sql::Sql::migration.\n\
             CREATE TABLE IF NOT EXISTS {t}_flag_states (\n  \
               flag TEXT PRIMARY KEY,\n  \
               state TEXT NOT NULL CHECK (state IN ('off', 'on', 'some')),\n  \
               set_by TEXT NOT NULL,\n  \
               set_at INTEGER NOT NULL\n\
             );\n\
             CREATE TABLE IF NOT EXISTS {t}_flag_users (\n  \
               sub TEXT NOT NULL,\n  \
               flag TEXT NOT NULL,\n  \
               choice TEXT NOT NULL,\n  \
               expires_at INTEGER,\n  \
               set_by TEXT NOT NULL,\n  \
               set_at INTEGER NOT NULL,\n  \
               why TEXT NOT NULL,\n  \
               PRIMARY KEY (sub, flag)\n\
             );\n\
             CREATE TABLE IF NOT EXISTS {t}_flag_history (\n  \
               id INTEGER PRIMARY KEY,\n  \
               at INTEGER NOT NULL,\n  \
               actor_sub TEXT NOT NULL,\n  \
               sub TEXT NOT NULL,\n  \
               flag TEXT NOT NULL,\n  \
               before TEXT,\n  \
               after TEXT,\n  \
               why TEXT NOT NULL,\n  \
               prev_hash TEXT NOT NULL,\n  \
               hash TEXT NOT NULL UNIQUE\n\
             );\n\
             CREATE TRIGGER IF NOT EXISTS {t}_flag_history_no_update\n\
             BEFORE UPDATE ON {t}_flag_history\n\
             BEGIN SELECT RAISE(ABORT, 'flag history is append-only'); END;\n\
             CREATE TRIGGER IF NOT EXISTS {t}_flag_history_no_delete\n\
             BEFORE DELETE ON {t}_flag_history\n\
             BEGIN SELECT RAISE(ABORT, 'flag history is append-only'); END;\n"
        )
    }

    /// Every state. Columns as [`super::StateRow`].
    #[must_use]
    pub fn states(&self) -> String {
        format!(
            "SELECT flag, state, set_by, set_at FROM {}_flag_states ORDER BY flag",
            self.tenant
        )
    }

    /// `?1` sub. Columns as [`super::UserSetting`].
    #[must_use]
    pub fn user_settings(&self) -> String {
        format!("{} WHERE sub = ?1 ORDER BY flag", self.user_columns())
    }

    /// Every per-user setting.
    #[must_use]
    pub fn all_user_settings(&self) -> String {
        format!("{} ORDER BY flag, sub", self.user_columns())
    }

    /// The newest history row. Columns as [`super::HistoryEntry`].
    #[must_use]
    pub fn last_entry(&self) -> String {
        format!("{} ORDER BY id DESC LIMIT 1", self.history_columns())
    }

    /// Every history row, oldest first.
    #[must_use]
    pub fn history(&self) -> String {
        format!("{} ORDER BY id", self.history_columns())
    }

    /// `?1` flag, `?2` state, `?3` `set_by`, `?4` `set_at`.
    #[must_use]
    pub fn put_state(&self) -> String {
        format!(
            "INSERT INTO {}_flag_states (flag, state, set_by, set_at) VALUES (?1, ?2, ?3, ?4) \
             ON CONFLICT (flag) DO UPDATE SET state = excluded.state, \
             set_by = excluded.set_by, set_at = excluded.set_at",
            self.tenant
        )
    }

    /// `?1` sub to `?7` why, in [`super::UserSetting`]'s order.
    #[must_use]
    pub fn put_user(&self) -> String {
        format!(
            "INSERT INTO {}_flag_users (sub, flag, choice, expires_at, set_by, set_at, why) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7) \
             ON CONFLICT (sub, flag) DO UPDATE SET choice = excluded.choice, \
             expires_at = excluded.expires_at, set_by = excluded.set_by, \
             set_at = excluded.set_at, why = excluded.why",
            self.tenant
        )
    }

    /// `?1` sub, `?2` flag.
    #[must_use]
    pub fn clear_user(&self) -> String {
        format!(
            "DELETE FROM {}_flag_users WHERE sub = ?1 AND flag = ?2",
            self.tenant
        )
    }

    /// `?1` id to `?10` hash, in [`super::HistoryEntry`]'s order. The id
    /// is the primary key, so two changes made at once from the same last
    /// row can't both land.
    #[must_use]
    pub fn insert_history(&self) -> String {
        format!(
            "INSERT INTO {}_flag_history \
             (id, at, actor_sub, sub, flag, before, after, why, prev_hash, hash) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            self.tenant
        )
    }

    /// The statements for [`super::FlagStore::commit`], to run as one
    /// batch, the history row last, so a taken id undoes the lot.
    #[must_use]
    pub fn commit(&self, change: &Change, entry: &HistoryEntry) -> Vec<Statement> {
        let first = match change {
            Change::SetState(row) => (
                self.put_state(),
                vec![
                    row.flag.as_str().into(),
                    row.state.as_str().into(),
                    row.set_by.as_str().into(),
                    Value::Int(row.set_at),
                ],
            ),
            Change::SetUser(s) => (
                self.put_user(),
                vec![
                    s.sub.as_str().into(),
                    s.flag.as_str().into(),
                    s.choice.as_str().into(),
                    s.expires_at.map_or(Value::Null, Value::Int),
                    s.set_by.as_str().into(),
                    Value::Int(s.set_at),
                    s.why.as_str().into(),
                ],
            ),
            Change::ClearUser { sub, flag } => (
                self.clear_user(),
                vec![sub.as_str().into(), flag.as_str().into()],
            ),
        };
        let history = (
            self.insert_history(),
            vec![
                Value::Int(entry.id),
                Value::Int(entry.at),
                entry.actor_sub.as_str().into(),
                entry.sub.as_str().into(),
                entry.flag.as_str().into(),
                entry.before.as_deref().into(),
                entry.after.as_deref().into(),
                entry.why.as_str().into(),
                entry.prev_hash.as_str().into(),
                entry.hash.as_str().into(),
            ],
        );
        vec![first, history]
    }

    fn user_columns(&self) -> String {
        format!(
            "SELECT sub, flag, choice, expires_at, set_by, set_at, why FROM {}_flag_users",
            self.tenant
        )
    }

    fn history_columns(&self) -> String {
        format!(
            "SELECT id, at, actor_sub, sub, flag, before, after, why, prev_hash, hash \
             FROM {}_flag_history",
            self.tenant
        )
    }
}
