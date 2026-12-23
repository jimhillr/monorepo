//! When each expert and the admin last opened Questions and Feedback, in
//! Blue Eel's own D1 database through `product_db` (decision 0021).
//! `migrations/0024_blue_eel_expert_opened.sql` is [`migration`], and a
//! test keeps the two equal.

use product_db::{Column, Kind, Table};

/// One account's last look at one view. Deleted when the admin removes
/// the expert.
pub static OPENED: Table = Table {
    name: "blue_eel_expert_opened",
    columns: &[
        Column::new("sub", Kind::Text),
        // `questions` or `feedback`.
        Column::new("view", Kind::Text),
        // When they last opened it: what the left bar counts from.
        Column::new("opened_at", Kind::Integer),
        // When they opened it the visit before: what the lists mark from,
        // so a reload keeps the marks.
        Column::new("since", Kind::Integer),
        // For Questions, when they first saw each question, as JSON: a
        // question comes with a deploy, so it has no time of its own.
        Column::optional("questions", Kind::Text),
    ],
    key: &["sub", "view"],
    indexes: &[],
};

/// The migration that makes [`OPENED`].
///
/// # Errors
///
/// A table `product_db` refuses.
pub fn migration() -> Result<String, product_db::Error> {
    product_db::migration(&[&OPENED])
}
