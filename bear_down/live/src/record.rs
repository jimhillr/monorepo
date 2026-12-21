//! The published record (BEAR-016, Bear Down decision 0016): the
//! `Recorder` Durable Object reads what every guide on the live site says
//! after each build and keeps it, one row a build, in Bear Down's own D1
//! database through `product_db` (decision 0021). Nothing serves the rows:
//! the site's deploy reads them with [`READ_SQL`] through `wrangler d1
//! execute` and its own token, and scores them (`bear_down record score`).
//!
//! The table is append-only: triggers in the migration refuse any update
//! or delete, so a published prediction can't be changed after the fact.
//! Each row keeps the build's inputs key, and a build whose key is already
//! kept adds no row (decision 0019 point 3). `migrations/0001` and `0003`
//! make [`migration`]'s table between them, and a test keeps them equal.
//! Plain Rust, so `cargo test` checks it natively.

use bear_down_core::record::Entry;
use product_db::{Column, Index, Insert, Kind, Select, Table};
use serde::Deserialize;

/// How often the recorder looks for a new build, in seconds. A build is
/// recorded within this long of going live.
pub const RECORD_EVERY: u64 = 15 * 60;

/// What the site's deploy runs to read the record, oldest build first
/// (`bear_down/cloudflare/mise.toml`, which a test keeps in step).
pub const READ_SQL: &str = "SELECT entry FROM bear_down_record ORDER BY published_at";

/// One published build.
pub static RECORD: Table = Table {
    name: "bear_down_record",
    columns: &[
        // The guides' `generated_at`, RFC 3339 UTC: one build, recorded once.
        Column::new("published_at", Kind::Text),
        Column::new("season", Kind::Integer),
        Column::new("week", Kind::Integer),
        // The model version the guides name.
        Column::optional("model", Kind::Text),
        // The commit the site was deployed from (its `/version.json`).
        Column::optional("commit_sha", Kind::Text),
        // The whole `bear_down_core::record::Entry` as JSON.
        Column::new("entry", Kind::Text),
        // The guides' inputs key (decision 0019 point 3): a build whose key
        // is already kept published the same odds, so it isn't kept again.
        // Last because `migrations/0003` adds it to the table 0001 made.
        Column::optional("inputs", Kind::Text),
    ],
    key: &["published_at"],
    indexes: &[
        Index {
            name: "bear_down_record_by_season",
            columns: &["season", "week"],
        },
        Index {
            name: "bear_down_record_by_inputs",
            columns: &["inputs"],
        },
    ],
};

/// `migrations/0003_bear_down_record_inputs.sql`: adds the `inputs` column
/// and its index to the table `0001` made. D1 applies the migrations in
/// order, so `0001` stays as it shipped; a test checks that the two
/// together make the same table as [`migration`] does on a new database.
pub const ADD_INPUTS: &str = include_str!("../migrations/0003_bear_down_record_inputs.sql");

/// The triggers that keep [`RECORD`] append-only.
const APPEND_ONLY: &str = "CREATE TRIGGER IF NOT EXISTS bear_down_record_no_update
BEFORE UPDATE ON bear_down_record
BEGIN SELECT RAISE(ABORT, 'the record is append-only'); END;
CREATE TRIGGER IF NOT EXISTS bear_down_record_no_delete
BEFORE DELETE ON bear_down_record
BEGIN SELECT RAISE(ABORT, 'the record is append-only'); END;
";

/// The record table as it is now (and `product_db`'s budget table), with
/// its triggers: what `migrations/0001` and `0003` make between them.
///
/// # Errors
///
/// A table `product_db` refuses.
pub fn migration() -> Result<String, product_db::Error> {
    let mut sql = product_db::migration(&[&RECORD])?;
    sql.push_str(APPEND_ONLY);
    Ok(sql)
}

/// The row for one build.
///
/// # Errors
///
/// An entry that doesn't serialize.
pub fn insert(entry: &Entry) -> Result<Insert, String> {
    let json = serde_json::to_string(entry).map_err(|e| e.to_string())?;
    Ok(Insert::row(&RECORD)
        .value("published_at", entry.published_at.as_str())
        .value("season", i64::from(entry.season))
        .value("week", i64::from(entry.week))
        .value("model", entry.model.clone())
        .value("commit_sha", entry.commit.clone())
        .value("entry", json)
        .value("inputs", entry.inputs.clone()))
}

/// Whether a build with this inputs key is already kept: its row, if any.
/// The recorder adds no row for a key it already has (decision 0019 point
/// 3): the odds are the same, only the build time differs.
#[must_use]
pub fn kept_inputs(inputs: &str) -> Select {
    Select::all(&RECORD)
        .columns(&["published_at"])
        .filter("inputs", product_db::Op::Eq, inputs)
        .limit(1)
}

/// Whether a build is already recorded: its row, if any.
#[must_use]
pub fn recorded(published_at: &str) -> Select {
    Select::all(&RECORD)
        .columns(&["published_at"])
        .filter("published_at", product_db::Op::Eq, published_at)
        .limit(1)
}

/// A row of [`recorded`].
#[derive(Debug, Deserialize)]
pub struct StampRow {
    pub published_at: String,
}

/// What the recorder does on an alarm, given the build the site shows now
/// and the last build it handled.
#[derive(Debug, PartialEq, Eq)]
pub enum Step {
    /// The site couldn't be read as a guide: try again next time.
    Unreadable,
    /// The same build as last time: nothing to do.
    Same,
    /// A new build: read all 32 guides and record it.
    New(String),
}

/// The step for the Bears guide's text and the last stamp handled.
#[must_use]
pub fn step(bears_guide: Option<&str>, last: Option<&str>) -> Step {
    match bears_guide.and_then(bear_down_core::record::published_at) {
        None => Step::Unreadable,
        Some(stamp) if Some(stamp.as_str()) == last => Step::Same,
        Some(stamp) => Step::New(stamp),
    }
}

#[cfg(test)]
mod tests;
