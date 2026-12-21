//! The experts' requests to join, in Blue Eel's own D1 database through
//! `product_db` (sparkhill decision 0008 item 7).
//! `migrations/0007_blue_eel_expert_asks.sql` is [`migration`], and a test
//! keeps the two equal.
//!
//! `auth_sdk`'s access tables keep who is waiting and who is appointed;
//! this table keeps only what Blue Eel adds to that: the short note an
//! adult wrote when they asked, that the admin said "not this time", and
//! when an appointed expert accepted the expert agreement.

use product_db::{Column, Kind, Table};

/// One adult's request to be an expert, or an expert's acceptance of the
/// agreement. The note goes once the admin answers.
pub static ASKS: Table = Table {
    name: "blue_eel_expert_asks",
    columns: &[
        Column::new("sub", Kind::Text),
        // What they wrote about who they are, while the request waits.
        Column::optional("note", Kind::Text),
        // When they last asked; empty for an expert appointed before
        // requests had a note.
        Column::optional("asked_at", Kind::Integer),
        // When the admin declined, so their page says "Not this time".
        Column::optional("declined_at", Kind::Integer),
        // When they accepted the expert agreement, once appointed.
        Column::optional("agreed_at", Kind::Integer),
    ],
    key: &["sub"],
    indexes: &[],
};

/// The migration that makes [`ASKS`].
///
/// # Errors
///
/// A table `product_db` refuses.
pub fn migration() -> Result<String, product_db::Error> {
    product_db::migration(&[&ASKS])
}
