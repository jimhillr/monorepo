//! The odds tables (Bear Down decision 0019 points 3, 4 and 7): every
//! computation's guides, one row per team, in `bear_down_odds`, and the key
//! the API serves in the one row of `bear_down_odds_current`. The computing
//! job writes them with `wrangler d1 execute` and the SQL from
//! [`bear_down_core::odds`]; the Worker reads them through [`current_key`]
//! and [`guide_query`] to answer `/v1/odds/<team>.json` and
//! `/v1/odds/<team>/<inputs>.json`.
//!
//! `bear_down_odds` is append-only, as the record is: triggers refuse any
//! update or delete, so every number we served stays answerable. The
//! current key can only name a computation the table holds for every team,
//! and can't be removed. `migrations/0002_bear_down_odds.sql` is
//! [`migration`], and a test keeps the two equal.

use bear_down_core::Team;
use product_db::{Column, Index, Kind, Op, Select, Table};
use serde::Deserialize;

/// `Cache-Control` for `GET /v1/odds/<team>.json`: private (per site pass)
/// and short enough that a new final shows within a minute.
pub const CURRENT_CACHE: &str = "private, max-age=30";

/// `Cache-Control` for `GET /v1/odds/<team>/<inputs>.json`: private (per
/// site pass), and immutable because `bear_down_odds` rows are append-only.
pub const IMMUTABLE_CACHE: &str = "private, max-age=86400, immutable";

/// One team's guide from one computation.
pub static ODDS: Table = Table {
    name: "bear_down_odds",
    columns: &[
        // The computation's inputs key (decision 0019 point 1).
        Column::new("inputs", Kind::Text),
        // The team, by nflverse abbreviation.
        Column::new("team", Kind::Text),
        Column::new("season", Kind::Integer),
        // None once the season is over.
        Column::optional("week", Kind::Integer),
        // The model version the guide names.
        Column::optional("model", Kind::Text),
        // The guide's `generated_at`, RFC 3339 UTC.
        Column::new("computed_at", Kind::Text),
        // 1 when computed on a final from our live feed, not nflverse
        // (decision 0019 point 5): never served on a monetized endpoint.
        Column::new("provisional", Kind::Integer),
        // The guide as JSON, the shape of `teams/<team>.json`.
        Column::new("guide", Kind::Text),
    ],
    key: &["inputs", "team"],
    indexes: &[Index {
        name: "bear_down_odds_by_season",
        columns: &["season", "week"],
    }],
};

/// The computation the API serves: one row, `slot` 1.
pub static CURRENT: Table = Table {
    name: "bear_down_odds_current",
    columns: &[
        Column::new("slot", Kind::Integer),
        Column::new("inputs", Kind::Text),
        // When this key became current, RFC 3339 UTC.
        Column::new("set_at", Kind::Text),
    ],
    key: &["slot"],
    indexes: &[],
};

/// The triggers that keep [`ODDS`] append-only and [`CURRENT`] pointing at
/// a whole computation.
const GUARDS: &str = "CREATE TRIGGER IF NOT EXISTS bear_down_odds_no_update
BEFORE UPDATE ON bear_down_odds
BEGIN SELECT RAISE(ABORT, 'the odds are append-only'); END;
CREATE TRIGGER IF NOT EXISTS bear_down_odds_no_delete
BEFORE DELETE ON bear_down_odds
BEGIN SELECT RAISE(ABORT, 'the odds are append-only'); END;
CREATE TRIGGER IF NOT EXISTS bear_down_odds_current_whole_insert
BEFORE INSERT ON bear_down_odds_current
WHEN NEW.slot <> 1 OR (SELECT COUNT(*) FROM bear_down_odds WHERE inputs = NEW.inputs) <> 32
BEGIN SELECT RAISE(ABORT, 'the current odds must be a whole computation'); END;
CREATE TRIGGER IF NOT EXISTS bear_down_odds_current_whole_update
BEFORE UPDATE ON bear_down_odds_current
WHEN NEW.slot <> 1 OR (SELECT COUNT(*) FROM bear_down_odds WHERE inputs = NEW.inputs) <> 32
BEGIN SELECT RAISE(ABORT, 'the current odds must be a whole computation'); END;
CREATE TRIGGER IF NOT EXISTS bear_down_odds_current_no_delete
BEFORE DELETE ON bear_down_odds_current
BEGIN SELECT RAISE(ABORT, 'the current odds are only ever replaced'); END;
";

/// The migration that makes the odds tables (and `product_db`'s budget
/// table, already there from the record's), with their triggers.
///
/// # Errors
///
/// A table `product_db` refuses.
pub fn migration() -> Result<String, product_db::Error> {
    let mut sql = product_db::migration(&[&ODDS, &CURRENT])?;
    sql.push_str(GUARDS);
    Ok(sql)
}

/// The row returned by [`current_key`].
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct CurrentRow {
    pub inputs: String,
}

/// The row returned by [`guide_query`].
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct GuideRow {
    pub inputs: String,
    pub provisional: i64,
    pub guide: String,
}

/// Reads the current computation's inputs key from [`CURRENT`] (slot 1).
#[must_use]
pub fn current_key() -> Select {
    Select::all(&CURRENT)
        .columns(&["inputs"])
        .filter("slot", Op::Eq, 1_i64)
        .limit(1)
}

/// Reads one team's guide for `inputs` from [`ODDS`], refusing `provisional`
/// rows (decision 0019 point 5: `/v1/odds/` will become `monetized`, so a
/// row computed on a live-feed final is never served here).
#[must_use]
pub fn guide_query(inputs: &str, team: Team) -> Select {
    Select::all(&ODDS)
        .columns(&["inputs", "provisional", "guide"])
        .filter("inputs", Op::Eq, inputs)
        .filter("team", Op::Eq, team.abbr())
        .filter("provisional", Op::Eq, 0_i64)
        .limit(1)
}

/// Defense-in-depth check on a fetched [`GuideRow`]: refuses any
/// `provisional` row even if a caller queried without the SQL filter.
#[must_use]
pub fn non_provisional(row: GuideRow) -> Option<GuideRow> {
    (row.provisional == 0).then_some(row)
}

/// The strong `ETag` header value for `inputs` (RFC 9110).
#[must_use]
pub fn etag(inputs: &str) -> String {
    format!("\"{inputs}\"")
}

/// Whether an `If-None-Match` header matches `inputs` (RFC 9110 weak
/// comparison: `"<inputs>"`, `W/"<inputs>"`, comma-separated lists, or `*`).
#[must_use]
pub fn etag_matches(if_none_match: Option<&str>, inputs: &str) -> bool {
    let Some(header) = if_none_match else {
        return false;
    };
    let target = etag(inputs);
    header
        .split(',')
        .map(str::trim)
        .any(|tag| tag == "*" || tag == target || tag.strip_prefix("W/") == Some(target.as_str()))
}

#[cfg(test)]
mod tests;
