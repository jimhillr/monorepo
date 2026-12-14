//! The tables for learners who share with experts (sparkhill decision
//! 0005), in Blue Eel's own D1 database through `product_db`.
//! `migrations/0003_blue_eel_learner_sharing.sql` is [`migration`], and a
//! test keeps the two equal.
//!
//! A learner is only ever the SHA-256 of the random key on their device
//! (`learner_id`): no name, no account, no device detail.

use product_db::{Column, Index, Kind, Table};

/// Who a learner shares with: one row per learner and expert. Deleting the
/// row ends the expert's access at once.
pub static GRANTS: Table = Table {
    name: "blue_eel_learner_grants",
    columns: &[
        Column::new("learner_id", Kind::Text),
        // The appointed expert's Auth0 `sub`, found from the email the
        // adult typed when they shared (decision 0002 item 10).
        Column::new("expert_sub", Kind::Text),
        // The email as the adult typed it, lower case, so their list
        // names the expert as they know them.
        Column::new("email", Kind::Text),
        Column::new("granted_at", Kind::Integer),
    ],
    key: &["learner_id", "expert_sub"],
    indexes: &[Index {
        name: "blue_eel_learner_grants_by_expert",
        columns: &["expert_sub"],
    }],
};

/// How a learner did on each letter or word since they first shared.
pub static LETTERS: Table = Table {
    name: "blue_eel_learner_letters",
    columns: &[
        Column::new("learner_id", Kind::Text),
        Column::new("expression", Kind::Text),
        Column::new("level", Kind::Text),
        Column::new("tries", Kind::Integer),
        Column::new("passes", Kind::Integer),
        Column::new("last_at", Kind::Integer),
    ],
    key: &["learner_id", "expression"],
    indexes: &[],
};

/// The newest few drawings of each letter or word
/// ([`super::wire::KEEP_PER_EXPRESSION`]).
pub static TRACINGS: Table = Table {
    name: "blue_eel_learner_tracings",
    columns: &[
        Column::new("id", Kind::Text),
        Column::new("learner_id", Kind::Text),
        Column::new("expression", Kind::Text),
        Column::new("at", Kind::Integer),
        Column::new("passed", Kind::Integer),
        Column::new("technique", Kind::Text),
        Column::new("lettering", Kind::Text),
        // The recording as JSON, re-written by the Worker from the typed
        // fields only.
        Column::new("recording", Kind::Text),
    ],
    key: &["id"],
    indexes: &[Index {
        name: "blue_eel_learner_tracings_by_learner",
        columns: &["learner_id", "expression"],
    }],
};

/// Every grant and every stop, append-only: triggers in the migration
/// refuse an update or delete. It holds the learner's hash and the
/// expert's `sub`, never an email.
pub static HISTORY: Table = Table {
    name: "blue_eel_learner_grant_history",
    columns: &[
        Column::new("id", Kind::Text),
        Column::new("at", Kind::Integer),
        Column::new("learner_id", Kind::Text),
        Column::new("expert_sub", Kind::Text),
        // `granted`, `revoked` or `stopped` (every expert, data deleted).
        Column::new("change", Kind::Text),
    ],
    key: &["id"],
    indexes: &[Index {
        name: "blue_eel_learner_history_by_learner",
        columns: &["learner_id"],
    }],
};

/// The triggers that keep [`HISTORY`] append-only.
const APPEND_ONLY: &str = "CREATE TRIGGER IF NOT EXISTS blue_eel_learner_grant_history_no_update
BEFORE UPDATE ON blue_eel_learner_grant_history
BEGIN SELECT RAISE(ABORT, 'learner grant history is append-only'); END;
CREATE TRIGGER IF NOT EXISTS blue_eel_learner_grant_history_no_delete
BEFORE DELETE ON blue_eel_learner_grant_history
BEGIN SELECT RAISE(ABORT, 'learner grant history is append-only'); END;
";

/// The migration that makes the sharing tables, with the history's
/// triggers.
///
/// # Errors
///
/// A table `product_db` refuses.
pub fn migration() -> Result<String, product_db::Error> {
    let mut sql = product_db::migration(&[&GRANTS, &LETTERS, &TRACINGS, &HISTORY])?;
    sql.push_str(APPEND_ONLY);
    Ok(sql)
}
