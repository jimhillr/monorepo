//! The published record (BEAR-016, Bear Down decision 0016): the
//! `Recorder` Durable Object reads what every guide on the live site says
//! after each build and keeps it, one row a build, in Bear Down's own D1
//! database through `product_db` (decision 0021). `GET
//! /v1/record/entries.jsonl` hands the rows out as JSON Lines, oldest
//! first, and the site's build scores them (`bear_down record score`).
//!
//! The table is append-only: triggers in the migration refuse any update
//! or delete, so a published prediction can't be changed after the fact.
//! `migrations/0001_bear_down_record.sql` is [`migration`], and a test
//! keeps the two equal. Plain Rust, so `cargo test` checks it natively.

use bear_down_core::record::Entry;
use product_db::{Column, Index, Insert, Kind, Order, Select, Table};
use serde::Deserialize;

/// How often the recorder looks for a new build, in seconds. A build is
/// recorded within this long of going live.
pub const RECORD_EVERY: u64 = 15 * 60;

/// The most rows `entries.jsonl` reads: about ten years of builds at a few
/// a day. Past it the oldest are left out and the build says so
/// ([`truncated`]).
pub const MAX_ENTRIES: u32 = 20_000;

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
    ],
    key: &["published_at"],
    indexes: &[Index {
        name: "bear_down_record_by_season",
        columns: &["season", "week"],
    }],
};

/// The triggers that keep [`RECORD`] append-only.
const APPEND_ONLY: &str = "CREATE TRIGGER IF NOT EXISTS bear_down_record_no_update
BEFORE UPDATE ON bear_down_record
BEGIN SELECT RAISE(ABORT, 'the record is append-only'); END;
CREATE TRIGGER IF NOT EXISTS bear_down_record_no_delete
BEFORE DELETE ON bear_down_record
BEGIN SELECT RAISE(ABORT, 'the record is append-only'); END;
";

/// The migration that makes the record table (and `product_db`'s budget
/// table), with its triggers.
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
        .value("entry", json))
}

/// Whether a build is already recorded: its row, if any.
#[must_use]
pub fn recorded(published_at: &str) -> Select {
    Select::all(&RECORD)
        .columns(&["published_at"])
        .filter("published_at", product_db::Op::Eq, published_at)
        .limit(1)
}

/// Every row's entry, oldest first.
#[must_use]
pub fn entries() -> Select {
    Select::all(&RECORD)
        .columns(&["entry"])
        .order_by("published_at", Order::Asc)
        .limit(MAX_ENTRIES)
}

/// A row of [`entries`].
#[derive(Debug, Deserialize)]
pub struct EntryRow {
    pub entry: String,
}

/// A row of [`recorded`].
#[derive(Debug, Deserialize)]
pub struct StampRow {
    pub published_at: String,
}

/// The rows as JSON Lines, one entry a line.
#[must_use]
pub fn json_lines(rows: &[EntryRow]) -> String {
    rows.iter().fold(String::new(), |mut out, row| {
        out.push_str(row.entry.trim());
        out.push('\n');
        out
    })
}

/// Whether [`entries`] hit its limit, so older builds were left out.
#[must_use]
pub fn truncated(rows: usize) -> bool {
    u32::try_from(rows).map_or(true, |n| n >= MAX_ENTRIES)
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
