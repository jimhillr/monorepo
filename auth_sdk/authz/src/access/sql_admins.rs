//! The SQL that keeps an app from losing its last admin, and the one
//! reviewed way past it (decision 0006 items 3 and 7).

use crate::Error;
use crate::levels::ADMIN;

use super::chain::{self, GENESIS};
use super::{HistoryEntry, Sql};

/// What the database says when a change would leave no admin.
pub(super) const ALWAYS_ONE: &str = "an app always has an admin";

/// The history reason, and the `actor_sub`, of a break-glass.
pub const BREAK_GLASS_REASON: &str = "break-glass";

/// The `sub` of a break-glass history row: it names nobody, because its
/// migration is committed to a public repo.
pub const EVERY_ADMIN: &str = "every-admin";

/// Its name's ending, and when it fires on `<tenant>_appointments`.
const TRIGGERS: [&str; 3] = ["delete", "update", "insert"];

impl Sql {
    /// The migration an app with [`super::Access::in_app`] commits after
    /// [`Sql::migration`]: triggers that abort any change to the
    /// appointments that would leave no `admin` row, whoever runs it. It is
    /// safe to run twice, and does nothing while there is no admin yet.
    ///
    /// The insert trigger is there for `INSERT OR REPLACE`, which deletes
    /// the old row without running delete triggers (`SQLite` runs them only
    /// with `recursive_triggers` on).
    #[must_use]
    pub fn admin_migration(&self) -> String {
        let t = &self.tenant;
        format!(
            "-- The `{t}` tenant always keeps an admin (auth_sdk decision 0006 item 3),\n\
             -- from auth_sdk_authz::access::Sql::admin_migration.\n{}",
            self.admin_triggers()
        )
    }

    fn admin_triggers(&self) -> String {
        let t = &self.tenant;
        let rows = format!("SELECT 1 FROM {t}_appointments WHERE relation = '{ADMIN}'");
        let abort = format!("BEGIN SELECT RAISE(ABORT, '{ALWAYS_ONE}'); END;\n");
        let name = |event: &str| format!("{t}_appointments_keep_admin_{event}");
        let [delete, update, insert] = TRIGGERS.map(name);
        format!(
            "CREATE TRIGGER IF NOT EXISTS {delete}\n\
             BEFORE DELETE ON {t}_appointments\n\
             WHEN OLD.relation = '{ADMIN}'\n  \
               AND NOT EXISTS ({rows} AND sub IS NOT OLD.sub)\n\
             {abort}\
             CREATE TRIGGER IF NOT EXISTS {update}\n\
             BEFORE UPDATE ON {t}_appointments\n\
             WHEN NEW.relation <> '{ADMIN}' AND EXISTS ({rows})\n  \
               AND NOT EXISTS ({rows} AND sub IS NOT OLD.sub AND sub IS NOT NEW.sub)\n\
             {abort}\
             CREATE TRIGGER IF NOT EXISTS {insert}\n\
             BEFORE INSERT ON {t}_appointments\n\
             WHEN NEW.relation <> '{ADMIN}' AND EXISTS ({rows})\n  \
               AND NOT EXISTS ({rows} AND sub IS NOT NEW.sub)\n\
             {abort}"
        )
    }

    /// The break-glass migration (decision 0006 item 7), for an app whose
    /// admins can't sign in any more: removes every admin row, with a
    /// history row that names nobody, so [`super::Access::bootstrap`] can
    /// make the first admin again. `last_id` and `last_hash` are the newest
    /// history row's (`0` and [`GENESIS`] when there is none). If access
    /// changed since they were read, the history insert comes first and
    /// fails, and nothing is removed.
    ///
    /// Only for a PR that Jim approves; see
    /// `auth_sdk/docs/runbooks/break-glass-admin.md`.
    ///
    /// # Errors
    ///
    /// [`Error::BadReference`] when `last_hash` isn't a history hash.
    pub fn remove_every_admin(
        &self,
        last_id: u64,
        last_hash: &str,
        now: u64,
    ) -> Result<String, Error> {
        let is_hash = last_hash.len() == GENESIS.len()
            && last_hash
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b));
        if !is_hash {
            return Err(Error::BadReference {
                text: last_hash.to_owned(),
                message: "a history hash is 64 lowercase hex digits".to_owned(),
            });
        }
        let t = &self.tenant;
        let mut entry = HistoryEntry {
            id: last_id + 1,
            at: now,
            actor_sub: BREAK_GLASS_REASON.to_owned(),
            sub: EVERY_ADMIN.to_owned(),
            level_before: Some(ADMIN.to_owned()),
            level_after: None,
            reason: BREAK_GLASS_REASON.to_owned(),
            prev_hash: last_hash.to_owned(),
            hash: String::new(),
        };
        entry.hash = chain::hash(&entry);
        let drops = TRIGGERS
            .map(|event| format!("DROP TRIGGER IF EXISTS {t}_appointments_keep_admin_{event};\n"));
        let drops = drops.concat();
        Ok(format!(
            "-- Break-glass: removes every admin of the `{t}` tenant, so the first one\n\
             -- is made again (auth_sdk/docs/runbooks/break-glass-admin.md).\n\
             INSERT INTO {t}_access_history\n  \
               (id, at, actor_sub, sub, level_before, level_after, reason, prev_hash, hash)\n\
             VALUES ({id}, {now}, '{BREAK_GLASS_REASON}', '{EVERY_ADMIN}', '{ADMIN}', NULL,\n  \
               '{BREAK_GLASS_REASON}', '{last_hash}', '{hash}');\n\
             {drops}\
             DELETE FROM {t}_appointments WHERE relation = '{ADMIN}';\n\
             {triggers}",
            id = entry.id,
            hash = entry.hash,
            triggers = self.admin_triggers(),
        ))
    }
}
