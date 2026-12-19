//! The feedback tables in Blue Eel's own D1 database, declared for
//! `product_db` (decision 0021). `migrations/0002_blue_eel_feedback.sql`
//! is [`migration`], and a test keeps the two equal.

use product_db::{Column, Index, Kind, Table};

/// One note on one letter at one lettering version.
pub static FEEDBACK: Table = Table {
    name: "blue_eel_feedback",
    columns: &[
        Column::new("id", Kind::Text),
        // The version's key, `v2`, as `sparkhill_tracing` declares it.
        Column::new("version", Kind::Text),
        // 1 when the note is about the letter stretched onto the guide
        // lines.
        Column::new("aligned", Kind::Integer),
        Column::new("letter", Kind::Text),
        // The tags, joined with `,`.
        Column::new("tags", Kind::Text),
        Column::new("body", Kind::Text),
        Column::new("author_sub", Kind::Text),
        Column::new("author_name", Kind::Text),
        Column::new("at", Kind::Integer),
        // `open`, `taken_up` or `done`.
        Column::new("state", Kind::Text),
        // The version a `done` note was answered in.
        Column::optional("done_in", Kind::Text),
        // 1 when the author ticked the old "Don't copy this to the repo";
        // unused since notes stay in Blue Eel (Jim, 2026-12-15).
        Column::new("keep_out_of_repo", Kind::Integer),
    ],
    key: &["id"],
    indexes: &[Index {
        name: "blue_eel_feedback_by_time",
        columns: &["at"],
    }],
};

/// A reply to a note.
pub static REPLIES: Table = Table {
    name: "blue_eel_feedback_replies",
    columns: &[
        Column::new("id", Kind::Text),
        Column::new("feedback_id", Kind::Text),
        Column::new("body", Kind::Text),
        Column::new("author_sub", Kind::Text),
        Column::new("author_name", Kind::Text),
        Column::new("at", Kind::Integer),
    ],
    key: &["id"],
    indexes: &[Index {
        name: "blue_eel_feedback_replies_by_time",
        columns: &["at"],
    }],
};

/// Every change to the notes, append-only: triggers in the migration
/// refuse an update or delete.
pub static HISTORY: Table = Table {
    name: "blue_eel_feedback_history",
    columns: &[
        Column::new("id", Kind::Text),
        Column::new("at", Kind::Integer),
        Column::new("actor_sub", Kind::Text),
        Column::new("feedback_id", Kind::Text),
        // `added`, `replied` or `state`.
        Column::new("change", Kind::Text),
        // For a state change, the new state (and version).
        Column::optional("detail", Kind::Text),
    ],
    key: &["id"],
    indexes: &[Index {
        name: "blue_eel_feedback_history_by_note",
        columns: &["feedback_id"],
    }],
};

/// The triggers that keep [`HISTORY`] append-only.
const APPEND_ONLY: &str = "CREATE TRIGGER IF NOT EXISTS blue_eel_feedback_history_no_update
BEFORE UPDATE ON blue_eel_feedback_history
BEGIN SELECT RAISE(ABORT, 'feedback history is append-only'); END;
CREATE TRIGGER IF NOT EXISTS blue_eel_feedback_history_no_delete
BEFORE DELETE ON blue_eel_feedback_history
BEGIN SELECT RAISE(ABORT, 'feedback history is append-only'); END;
";

/// The migration that makes the feedback tables (and `product_db`'s
/// budget table), with the history's triggers.
///
/// # Errors
///
/// A table `product_db` refuses.
pub fn migration() -> Result<String, product_db::Error> {
    let mut sql = product_db::migration(&[&FEEDBACK, &REPLIES, &HISTORY])?;
    sql.push_str(APPEND_ONLY);
    Ok(sql)
}
