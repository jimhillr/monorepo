//! How a history ends its oldest rows (decision 0002 item 5): after
//! [`HISTORY_SECS`] a product's own daily sweep deletes them, and keeps the
//! number and hash of the last one gone in `<tenant>_history_starts`, so
//! the chain goes on from there and still finds an edited or missing row.
//! The access history and the flags history ([`crate::flags`]) share the
//! table, a row each. It names nobody.

use super::sql::Sql;

/// How long a history row is kept at least: three years of 365 days.
pub const HISTORY_SECS: u64 = 3 * 365 * 24 * 60 * 60;

/// The access history's row in `<tenant>_history_starts`.
pub const ACCESS_LOG: &str = "access";

/// The flags history's row there.
pub const FLAGS_LOG: &str = "flags";

impl Sql {
    /// The migration that lets the access history end, for a product that
    /// sweeps it: the table of starts, and a trigger that refuses to delete
    /// a row under three years old, or one the start doesn't cover. An app
    /// commits it after [`Sql::migration`]; it is safe to run twice. Its
    /// store then takes [`Sql::ending`].
    #[must_use]
    pub fn end_migration(&self) -> String {
        let t = &self.tenant;
        format!(
            "-- The `{t}` tenant's access history may end after three years, from\n\
             -- auth_sdk_authz::access::Sql::end_migration.\n{}",
            end_history(t, ACCESS_LOG, "access")
        )
    }

    /// The statements for tables with [`Sql::end_migration`].
    #[must_use]
    pub fn ending(self) -> Self {
        Self { ends: true, ..self }
    }

    /// Where the access history starts, as [`super::HistoryStart`]; `None`
    /// when it never ends.
    #[must_use]
    pub fn history_start(&self) -> Option<String> {
        self.ends.then(|| start(&self.tenant, ACCESS_LOG))
    }
}

pub(crate) fn start(tenant: &str, log: &str) -> String {
    format!("SELECT id, hash FROM {tenant}_history_starts WHERE log = '{log}'")
}

/// The table of starts, and `<tenant>_<kind>_history`'s new delete trigger.
pub(crate) fn end_history(t: &str, log: &str, kind: &str) -> String {
    format!(
        "CREATE TABLE IF NOT EXISTS {t}_history_starts (\n  \
           log TEXT NOT NULL,\n  \
           id INTEGER NOT NULL,\n  \
           hash TEXT NOT NULL,\n  \
           PRIMARY KEY (log)\n\
         );\n\
         DROP TRIGGER IF EXISTS {t}_{kind}_history_no_delete;\n\
         CREATE TRIGGER {t}_{kind}_history_no_delete\n\
         BEFORE DELETE ON {t}_{kind}_history\n\
         WHEN OLD.at > CAST(strftime('%s', 'now') AS INTEGER) - {HISTORY_SECS}\n  \
           OR NOT EXISTS (SELECT 1 FROM {t}_history_starts WHERE log = '{log}' AND id >= OLD.id)\n\
         BEGIN SELECT RAISE(ABORT, '{kind} history is kept for three years'); END;\n"
    )
}
