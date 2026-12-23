//! What each check said of each uploaded tracing, in Blue Eel's own D1
//! database through `product_db` (decision 0021).
//! `migrations/0027_blue_eel_tracing_scores.sql` is [`migration`], and a
//! test keeps the two equal.

use product_db::{Column, Kind, Table};

/// One tracing's result, written over when the checks change. It holds no
/// recording, letter or account; the tracing's own row has those.
pub static SCORES: Table = Table {
    name: "blue_eel_tracing_scores",
    columns: &[
        // `blue_eel_tracings.id`.
        Column::new("tracing_id", Kind::Text),
        // `sparkhill_tracing::agreement::CHECKS` when it was scored.
        Column::new("checks", Kind::Text),
        // Whether each check passed it.
        Column::new("points", Kind::Integer),
        Column::new("curves", Kind::Integer),
    ],
    key: &["tracing_id"],
    indexes: &[],
};

/// Deletes a tracing's result with the tracing, whatever deletes it.
const WITH_ITS_TRACING: &str = "CREATE TRIGGER IF NOT EXISTS blue_eel_tracing_scores_go_with_it
AFTER DELETE ON blue_eel_tracings
BEGIN DELETE FROM blue_eel_tracing_scores WHERE tracing_id = OLD.id; END;
";

/// The migration that makes [`SCORES`].
///
/// # Errors
///
/// A table `product_db` refuses.
pub fn migration() -> Result<String, product_db::Error> {
    let mut sql = product_db::migration(&[&SCORES])?;
    sql.push_str(WITH_ITS_TRACING);
    Ok(sql)
}
