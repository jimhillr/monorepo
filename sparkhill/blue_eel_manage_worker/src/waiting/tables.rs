//! Whether anyone waits too long, as the hourly run last counted it.
//! `migrations/0034_blue_eel_waiting.sql` is [`migration`], and a test
//! keeps the two equal.

use product_db::{Column, Kind, Table};

/// One row: when it was counted and two yes-or-no answers. Nothing here is
/// about a person.
pub static SUMMARY: Table = Table {
    name: "blue_eel_waiting",
    columns: &[
        Column::new("id", Kind::Text),
        // Unix seconds.
        Column::new("counted_at", Kind::Integer),
        // 1 when a question waited too long for an expert.
        Column::new("question_waits", Kind::Integer),
        // 1 when an answer or a note waited too long for the admin.
        Column::new("admin_waits", Kind::Integer),
    ],
    key: &["id"],
    indexes: &[],
};

/// The migration that makes [`SUMMARY`] and the shared
/// `feedback_worker::seen` table, for the count of new feedback.
///
/// # Errors
///
/// A table `product_db` refuses.
pub fn migration() -> Result<String, product_db::Error> {
    product_db::migration(&[&SUMMARY, &feedback_worker::seen::SEEN])
}
