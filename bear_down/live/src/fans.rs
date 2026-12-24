//! What fans send from the page: "Disagree? Tell us why"
//! (`POST /api/feedback`, the shared `feedback_worker` route) and the A/B
//! test's exposures (`POST /api/exposure`), on the page's own origin
//! (standards decision 0020 points 4 and 6). A Workers route sends only
//! `bear-down.jimhillr.com/api/*` here (infra's `worker_paths.rs`); Pages
//! serves every other path of that host.
//!
//! An exposure says a ranking was opened in an arm, and the page sends one
//! only with the fan's consent. It is kept as a count per day, arm, week,
//! tab and team, so there is no row, time or id for any one visit.
//!
//! What a fan wrote is deleted after [`KEEP_NOTES_DAYS`], as the privacy
//! page promises: the `Recorder` Durable Object, which wakes every 15
//! minutes anyway, sweeps once a UTC day ([`expired`], [`delete_through`]).
//! Plain Rust, so `cargo test` checks it natively.

use bear_down_core::Team;
use feedback_worker::{Config, FEEDBACK, front_door, is_synthetic};
use product_db::{Column, Delete, Insert, Kind, Op, Order, Select, Table};
use serde::Deserialize;

use crate::time;

/// The shared feedback form's product, topics and rate limit.
pub const FEEDBACK_CONFIG: Config = Config {
    product: "bear-down",
    topics: &["verdict"],
    limiter: "FEEDBACK_LIMITER",
};

/// The rate-limit binding for exposures, apart from feedback's, so opening
/// rankings never uses up a fan's sends.
pub const EXPOSURE_LIMITER: &str = "EXPOSURE_LIMITER";

/// The database's rows written in a UTC day past which nothing more is
/// taken from fans: half of `product_db`'s daily budget, so a script can
/// never spend what the published record needs (`src/record.rs`).
pub const FAN_ROWS_PER_DAY: u64 = product_db::budget::ROWS_WRITTEN_PER_DAY / 2;

/// Days a fan's feedback is kept: the "about 2 years" of
/// `../docs/privacy.toml` and the user guide (Jim, 2026-12-24: "We need
/// plenty of time to incorporate it", which may be the off season).
pub const KEEP_NOTES_DAYS: u64 = 2 * 365;

/// Days feedback sent before [`OLD_PROMISE_UNTIL`] is kept: the page said
/// "about 90 days" when the fan sent it, and that promise stands.
pub const OLD_PROMISE_DAYS: u64 = 90;

/// 2026-12-28T00:00:00Z, once the page says 2 years.
pub const OLD_PROMISE_UNTIL: u64 = 1_798_416_000;

/// The most feedback one step of the sweep reads and deletes, so a step
/// spends little of the database's day.
pub const SWEEP_PAGE: u32 = 200;

/// The largest exposure body, in bytes.
pub const MAX_EXPOSURE_BODY: usize = 256;

const ARMS: [&str; 2] = ["a", "b"];
const TABS: [&str; 3] = ["super_bowl", "playoffs", "nfc_north"];
/// The Super Bowl's week.
const LAST_WEEK: u8 = 22;

/// How often each ranking was opened, by arm and day.
pub static EXPOSURES: Table = Table {
    name: "exposures",
    columns: &[
        // Days since 1970-01-01, UTC.
        Column::new("day", Kind::Integer),
        Column::new("arm", Kind::Text),
        Column::new("season", Kind::Integer),
        Column::new("week", Kind::Integer),
        Column::new("tab", Kind::Text),
        // The team whose guide showed, such as `CHI`.
        Column::new("team", Kind::Text),
        Column::new("seen", Kind::Integer),
    ],
    key: &["day", "arm", "season", "week", "tab", "team"],
    indexes: &[],
};

/// `migrations/0005_bear_down_feedback.sql`: the shared feedback table and
/// [`EXPOSURES`], in Bear Down's own database.
///
/// # Errors
///
/// A table `product_db` refuses.
pub fn migration() -> Result<String, product_db::Error> {
    product_db::migration(&[&FEEDBACK, &EXPOSURES])
}

/// One ranking opened in one arm. Nothing else is accepted, so no id can
/// ride along.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Exposure {
    pub arm: String,
    pub season: u16,
    pub week: u8,
    pub tab: String,
    pub team: String,
}

/// What to do with a request to `/api/exposure`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// Answer with this status and short text, and count nothing.
    Refuse(u16, &'static str),
    /// Answer 202 and count nothing: synthetic traffic, or a browser that
    /// asks not to be measured.
    Drop,
    /// Rate-limit, then count it.
    Count(Exposure),
}

/// Decides what to do with an exposure. `header` looks a request header up
/// by its lowercase name, `origin` is the request URL's own origin and
/// `now` is Unix seconds.
#[must_use]
pub fn check(
    method: &str,
    origin: &str,
    header: impl Fn(&str) -> Option<String>,
    body: &[u8],
    now: u64,
) -> Outcome {
    let body = match front_door(method, origin, &header, body, MAX_EXPOSURE_BODY) {
        Ok(body) => body,
        Err((status, words)) => return Outcome::Refuse(status, words),
    };
    let Ok(exposure) = serde_json::from_str::<Exposure>(body) else {
        return Outcome::Refuse(400, "it isn't an exposure");
    };
    if !exposure.is_real(now) {
        return Outcome::Refuse(400, "there is no such ranking");
    }
    // The page sends none without consent, nor under these signals; a page
    // that got it wrong is still not counted.
    let opted_out = ["dnt", "sec-gpc"]
        .iter()
        .any(|name| header(name).is_some_and(|v| v.trim() == "1"));
    if opted_out || is_synthetic(&header) {
        return Outcome::Drop;
    }
    Outcome::Count(exposure)
}

impl Exposure {
    /// Whether it names a ranking the page could show now: a known arm, tab
    /// and team, a week of a season, and this season (January's games are
    /// last year's season). It also bounds how many rows a script can make.
    fn is_real(&self, now: u64) -> bool {
        let year: u16 = time::format(now)
            .get(..4)
            .and_then(|y| y.parse().ok())
            .unwrap_or(0);
        ARMS.contains(&self.arm.as_str())
            && TABS.contains(&self.tab.as_str())
            && (1..=LAST_WEEK).contains(&self.week)
            && (self.season == year || self.season.checked_add(1) == Some(year))
            && Team::from_abbr(&self.team).is_some_and(|t| t.abbr() == self.team)
    }

    /// Adds this one to its day's count.
    #[must_use]
    pub fn insert(&self, now: u64) -> Insert {
        Insert::row(&EXPOSURES)
            .value("day", i64::try_from(now / time::DAY).unwrap_or(0))
            .value("arm", self.arm.as_str())
            .value("season", i64::from(self.season))
            .value("week", i64::from(self.week))
            .value("tab", self.tab.as_str())
            .value("team", self.team.as_str())
            .value("seen", 1)
            .or_add(&["seen"])
    }
}

/// Whether fans' writes still fit the day, given the rows the database has
/// written today.
#[must_use]
pub fn within_day(rows_written: u64) -> bool {
    rows_written < FAN_ROWS_PER_DAY
}

/// When a fan sent something, in Unix milliseconds, from [`expired`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub struct SentAt {
    pub created_at: i64,
}

/// Whether today's sweep is still to do, given the UTC day (since
/// 1970-01-01) the last one finished.
#[must_use]
pub fn sweep_due(last_swept: Option<u64>, now: u64) -> bool {
    last_swept != Some(now / time::DAY)
}

/// The UTC day of a finished sweep as a date, such as `2027-03-24`.
#[must_use]
pub fn swept_date(day: u64) -> Option<String> {
    time::format(day.checked_mul(time::DAY)?)
        .get(..10)
        .map(str::to_owned)
}

/// The time (Unix seconds) before which all feedback is too old at `now`:
/// [`KEEP_NOTES_DAYS`] back, or [`OLD_PROMISE_DAYS`] back for what was sent
/// under the old promise.
#[must_use]
pub fn kept_since(now: u64) -> u64 {
    let old_promise = now
        .saturating_sub(OLD_PROMISE_DAYS * time::DAY)
        .min(OLD_PROMISE_UNTIL);
    now.saturating_sub(KEEP_NOTES_DAYS * time::DAY)
        .max(old_promise)
}

/// The oldest feedback that is too old at `now` ([`kept_since`]), at most
/// [`SWEEP_PAGE`] of it, oldest first.
#[must_use]
pub fn expired(now: u64) -> Select {
    let before = kept_since(now) * 1000;
    Select::all(&FEEDBACK)
        .columns(&["created_at"])
        .filter("created_at", Op::Lt, i64::try_from(before).unwrap_or(0))
        .order_by("created_at", Order::Asc)
        .limit(SWEEP_PAGE)
}

/// Deletes all feedback sent up to and including `last`, the newest that
/// [`expired`] found.
#[must_use]
pub fn delete_through(last: SentAt) -> Delete {
    Delete::rows(&FEEDBACK).filter("created_at", Op::Le, last.created_at)
}

#[cfg(test)]
mod tests;
