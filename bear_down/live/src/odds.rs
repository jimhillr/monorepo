//! The odds tables (Bear Down decision 0019 points 3, 4 and 7): every
//! computation's guides, one row per team, in `bear_down_odds`, and the key
//! the API serves in the one row of `bear_down_odds_current`. The computing
//! job writes them with `wrangler d1 execute` and the SQL from
//! [`bear_down_core::odds`]; the Worker reads them through [`current_key`]
//! and [`guide_query`] to answer `/v1/odds/<team>.json` and
//! `/v1/odds/<team>/<inputs>.json`.
//!
//! A row of `bear_down_odds` never changes, and the table never holds more
//! than the newest [`KEEP`] computations and the two being served: naming a
//! computation current or provisional removes the older ones, in the
//! database itself ([`bounded_migration`]), whichever writer does it. What
//! each build published stays in the record for good. The current key can
//! only name a computation the table holds for every team, and can't be
//! removed. `migrations/0002_bear_down_odds.sql` is [`migration`], and a
//! test keeps the two equal.

use std::fmt::Write as _;

use bear_down_core::Team;
use product_db::{Column, Index, Kind, Op, Select, Table};
use serde::Deserialize;

/// `Cache-Control` for `GET /v1/odds/<team>.json`: private (per site pass)
/// and short enough that a new final shows within a minute.
pub const CURRENT_CACHE: &str = "private, max-age=30";

/// `Cache-Control` for `GET /v1/odds/<team>/<inputs>.json`: private (per
/// site pass), and immutable because a `bear_down_odds` row never changes
/// (it is removed once [`KEEP`] newer computations are in, then a 404).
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
/// a whole computation. [`bounded_migration`] replaces the one that refuses
/// every delete.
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

/// The newest provisional computation (fast-guide-refresh step 4): one
/// row, `slot` 1, naming a computation made on finals from our live feed
/// that nflverse doesn't have yet. Only `/v1/site/odds/<team>.json` reads
/// it, and only while it is newer than [`CURRENT`] (decision 0019 point 5).
pub static PROVISIONAL: Table = Table {
    name: "bear_down_odds_provisional",
    columns: &[
        Column::new("slot", Kind::Integer),
        Column::new("inputs", Kind::Text),
        // When this key was written, RFC 3339 UTC.
        Column::new("set_at", Kind::Text),
    ],
    key: &["slot"],
    indexes: &[],
};

/// The triggers that keep [`PROVISIONAL`] pointing at a whole provisional
/// computation: 32 rows, every one marked `provisional`.
const PROVISIONAL_GUARDS: &str = "CREATE TRIGGER IF NOT EXISTS bear_down_odds_provisional_whole_insert
BEFORE INSERT ON bear_down_odds_provisional
WHEN NEW.slot <> 1 OR (SELECT COUNT(*) FROM bear_down_odds WHERE inputs = NEW.inputs AND provisional = 1) <> 32
BEGIN SELECT RAISE(ABORT, 'the provisional odds must be a whole provisional computation'); END;
CREATE TRIGGER IF NOT EXISTS bear_down_odds_provisional_whole_update
BEFORE UPDATE ON bear_down_odds_provisional
WHEN NEW.slot <> 1 OR (SELECT COUNT(*) FROM bear_down_odds WHERE inputs = NEW.inputs AND provisional = 1) <> 32
BEGIN SELECT RAISE(ABORT, 'the provisional odds must be a whole provisional computation'); END;
CREATE TRIGGER IF NOT EXISTS bear_down_odds_provisional_no_delete
BEFORE DELETE ON bear_down_odds_provisional
BEGIN SELECT RAISE(ABORT, 'the provisional odds are only ever replaced'); END;
";

/// `migrations/0004_bear_down_odds_provisional.sql`: the [`PROVISIONAL`]
/// table and its triggers, beside the tables `0002` made.
///
/// # Errors
///
/// A table `product_db` refuses.
pub fn provisional_migration() -> Result<String, product_db::Error> {
    let mut sql = product_db::migration(&[&PROVISIONAL])?;
    sql.push_str(PROVISIONAL_GUARDS);
    Ok(sql)
}

/// How many computations [`ODDS`] keeps, newest first. The current and the
/// provisional one stay too, however old, so the table holds at most
/// `KEEP + 2`. At about 9 computations a day that is three days or more, and
/// up to 30 MB: 2.7 MB in each nightly backup, which keeps 87 copies in a
/// budget of 1 GiB for every database together (cost.toml).
pub const KEEP: u32 = 30;

/// The statement that removes every computation past [`KEEP`], never the
/// current or the provisional one.
fn trim() -> String {
    format!(
        "DELETE FROM bear_down_odds
WHERE inputs NOT IN (SELECT inputs FROM bear_down_odds GROUP BY inputs ORDER BY MAX(computed_at) DESC, inputs LIMIT {KEEP})
AND inputs NOT IN (SELECT inputs FROM bear_down_odds_current)
AND inputs NOT IN (SELECT inputs FROM bear_down_odds_provisional);"
    )
}

/// `migrations/0008_bear_down_odds_bounded.sql`: [`ODDS`] stops growing.
/// A delete is refused only for the computations being served, instead of
/// for every row; naming a computation in [`CURRENT`] or [`PROVISIONAL`]
/// removes the ones past [`KEEP`], in the same transaction; and the backlog
/// goes once, here, so no request or alarm pays for it.
#[must_use]
pub fn bounded_migration() -> String {
    let trim = trim();
    let mut sql = format!(
        "-- The odds table keeps the newest {KEEP} computations and the ones being served
-- (Bear Down decision 0019, amendment 2026-12-24). This removes the older rows.
DROP TRIGGER IF EXISTS bear_down_odds_no_delete;
CREATE TRIGGER IF NOT EXISTS bear_down_odds_served_no_delete
BEFORE DELETE ON bear_down_odds
WHEN OLD.inputs IN (SELECT inputs FROM bear_down_odds_current) OR OLD.inputs IN (SELECT inputs FROM bear_down_odds_provisional)
BEGIN SELECT RAISE(ABORT, 'the odds being served stay'); END;
"
    );
    for table in [CURRENT.name, PROVISIONAL.name] {
        for (suffix, event) in [("insert", "INSERT"), ("update", "UPDATE")] {
            let _ = write!(
                sql,
                "CREATE TRIGGER IF NOT EXISTS {table}_trim_{suffix}
AFTER {event} ON {table}
BEGIN {trim} END;
"
            );
        }
    }
    sql.push_str(&trim);
    sql.push('\n');
    sql
}

/// The row returned by [`current_key`].
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct CurrentRow {
    pub inputs: String,
    /// When it became current, RFC 3339 UTC.
    pub set_at: String,
}

/// The row returned by [`guide_query`].
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct GuideRow {
    pub inputs: String,
    pub provisional: i64,
    pub guide: String,
}

/// Reads the current computation's inputs key, and when it became current,
/// from [`CURRENT`] (slot 1).
#[must_use]
pub fn current_key() -> Select {
    Select::all(&CURRENT)
        .columns(&["inputs", "set_at"])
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

/// A pointer row with when it was set: [`CURRENT`]'s or [`PROVISIONAL`]'s,
/// read by [`pointer`].
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Pointer {
    pub inputs: String,
    pub set_at: String,
}

/// Reads `table`'s one pointer (slot 1) with its `set_at`.
#[must_use]
pub fn pointer(table: &'static Table) -> Select {
    Select::all(table)
        .columns(&["inputs", "set_at"])
        .filter("slot", Op::Eq, 1_i64)
        .limit(1)
}

/// Which computation our own site is shown (`/v1/site/odds/<team>.json`):
/// the provisional one while it was written after the current one became
/// current, else the current one. Answers the key and whether it is
/// provisional. A newer nflverse computation always wins, so provisional
/// odds go away as soon as nflverse's finals are in (decision 0019
/// point 5).
#[must_use]
pub fn site_pick(current: Option<Pointer>, provisional: Option<Pointer>) -> Option<(String, bool)> {
    let at = |pointer: &Pointer| crate::time::parse(&pointer.set_at);
    match (current, provisional) {
        (Some(current), Some(provisional)) => match (at(&current), at(&provisional)) {
            (Some(current_at), Some(provisional_at)) if provisional_at > current_at => {
                Some((provisional.inputs, true))
            }
            _ => Some((current.inputs, false)),
        },
        (Some(current), None) => Some((current.inputs, false)),
        (None, Some(provisional)) => Some((provisional.inputs, true)),
        (None, None) => None,
    }
}

/// Reads one team's guide for `inputs`, a provisional row when
/// `provisional` and an ordinary one otherwise: for our own site only.
#[must_use]
pub fn site_guide_query(inputs: &str, team: Team, provisional: bool) -> Select {
    Select::all(&ODDS)
        .columns(&["inputs", "provisional", "guide"])
        .filter("inputs", Op::Eq, inputs)
        .filter("team", Op::Eq, team.abbr())
        .filter("provisional", Op::Eq, i64::from(provisional))
        .limit(1)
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
