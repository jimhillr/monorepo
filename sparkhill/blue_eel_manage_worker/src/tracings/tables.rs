//! The tracing tables in Blue Eel's own D1 database, declared for
//! `product_db` (decision 0021). `migrations/0006_blue_eel_tracings.sql`
//! is [`migration`], and a test keeps the two equal.

use product_db::{Column, Index, Kind, Table};

/// One uploaded tracing (plan section 6): an adult's own, with no name.
pub static TRACINGS: Table = Table {
    name: "blue_eel_tracings",
    columns: &[
        // The SHA-256 of `file`: the same tracing uploaded twice is one row.
        Column::new("id", Kind::Text),
        // The lettering version's key, `v2`.
        Column::new("version", Kind::Text),
        Column::new("aligned", Kind::Integer),
        // The letter or word traced.
        Column::new("expression", Kind::Text),
        Column::new("technique", Kind::Text),
        // `right` or `wrong`, and why a wrong one is.
        Column::new("label", Kind::Text),
        Column::optional("reason", Kind::Text),
        // The checked tracing, one JSON line as `tracing/tracings/` keeps it.
        Column::new("file", Kind::Text),
        Column::new("uploaded_by", Kind::Text),
        Column::new("at", Kind::Integer),
        // `new`, or `taken_up` once the daily sync copied it to the repo.
        Column::new("state", Kind::Text),
    ],
    key: &["id"],
    indexes: &[Index {
        name: "blue_eel_tracings_by_time",
        columns: &["at"],
    }],
};

/// Every change to the tracings, append-only: triggers in the migration
/// refuse an update or delete.
pub static HISTORY: Table = Table {
    name: "blue_eel_tracings_history",
    columns: &[
        Column::new("id", Kind::Text),
        Column::new("at", Kind::Integer),
        Column::new("actor_sub", Kind::Text),
        Column::new("tracing_id", Kind::Text),
        // `uploaded`, and `taken_up` from the daily sync.
        Column::new("change", Kind::Text),
    ],
    key: &["id"],
    indexes: &[Index {
        name: "blue_eel_tracings_history_by_tracing",
        columns: &["tracing_id"],
    }],
};

/// The triggers that keep [`HISTORY`] append-only.
const APPEND_ONLY: &str = "CREATE TRIGGER IF NOT EXISTS blue_eel_tracings_history_no_update
BEFORE UPDATE ON blue_eel_tracings_history
BEGIN SELECT RAISE(ABORT, 'tracing history is append-only'); END;
CREATE TRIGGER IF NOT EXISTS blue_eel_tracings_history_no_delete
BEFORE DELETE ON blue_eel_tracings_history
BEGIN SELECT RAISE(ABORT, 'tracing history is append-only'); END;
";

/// The migration that makes the tracing tables, with the history's
/// triggers.
///
/// # Errors
///
/// A table `product_db` refuses.
pub fn migration() -> Result<String, product_db::Error> {
    let mut sql = product_db::migration(&[&TRACINGS, &HISTORY])?;
    sql.push_str(APPEND_ONLY);
    Ok(sql)
}
