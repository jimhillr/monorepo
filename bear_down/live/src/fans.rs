//! What fans send from the page: "Disagree? Tell us why"
//! (`POST /api/feedback`, the shared `feedback_worker` route) and the A/B
//! test's exposures (`POST /api/exposure`), on the page's own origin
//! (standards decision 0020 points 4 and 6). A Workers route sends only
//! `bear-down.jimhillr.com/api/*` here (infra's `worker_paths.rs`); Pages
//! serves every other path of that host.
//!
//! An exposure says Picks was opened in an arm, and the page sends one only
//! with the fan's consent. It is kept as a count per day, arm, week and
//! team, so there is no row, time or id for any one visit.
//!
//! What a fan wrote is deleted after 2 years (`feedback_worker::retention`),
//! or sooner under [`OLDER_PROMISE`], as the privacy page promises: the
//! `Recorder` Durable Object, which wakes every 15 minutes anyway, sweeps
//! once a UTC day.
//! Plain Rust, so `cargo test` checks it natively.

use bear_down_core::Team;
use feedback_worker::retention::OlderPromise;
use feedback_worker::{Config, FEEDBACK, front_door, is_synthetic};
use product_db::{Column, Insert, Kind, Table};
use serde::Deserialize;

use crate::time;

/// The shared feedback form's product, topics and rate limit. `verdict` is
/// a disagreement with a game's pick (BEAR-010), `threats` one with the
/// order of a team's Threats list (BEAR-030).
pub const FEEDBACK_CONFIG: Config = Config {
    product: "bear-down",
    topics: &["verdict", "threats"],
    limiter: "FEEDBACK_LIMITER",
};

/// The rate-limit binding for exposures, apart from feedback's, so opening
/// Picks never uses up a fan's sends.
pub const EXPOSURE_LIMITER: &str = "EXPOSURE_LIMITER";

/// The database's rows written in a UTC day past which nothing more is
/// taken from fans: half of `product_db`'s daily budget, so a script can
/// never spend what the published record needs (`src/record.rs`).
pub const FAN_ROWS_PER_DAY: u64 = product_db::budget::ROWS_WRITTEN_PER_DAY / 2;

/// What the page said until it said 2 years: "about 90 days", which stands
/// for what fans sent before 2026-12-28T00:00:00Z.
pub const OLDER_PROMISE: OlderPromise = OlderPromise {
    days: 90,
    until_ms: 1_798_416_000_000,
};

/// The largest exposure body, in bytes.
pub const MAX_EXPOSURE_BODY: usize = 256;

const ARMS: [&str; 2] = ["a", "b"];
/// What the `tab` column holds for a visit to Picks, which has one list of
/// games (decision 0025).
const PICKS: &str = "picks";
/// The rankings a page loaded before there was one list still names.
const OLD_RANKINGS: [&str; 3] = ["super_bowl", "playoffs", "nfc_north"];
/// The Super Bowl's week.
const LAST_WEEK: u8 = 22;

/// How often Picks was opened, by arm and day; rows from before there was one
/// list count each ranking opened.
pub static EXPOSURES: Table = Table {
    name: "exposures",
    columns: &[
        // Days since 1970-01-01, UTC.
        Column::new("day", Kind::Integer),
        Column::new("arm", Kind::Text),
        Column::new("season", Kind::Integer),
        Column::new("week", Kind::Integer),
        // `picks`, or the ranking opened when there were several.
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

/// Picks opened in one arm. Nothing else is accepted, so no id can
/// ride along.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Exposure {
    pub arm: String,
    pub season: u16,
    pub week: u8,
    /// The ranking a page loaded before there was one list says it opened.
    #[serde(default)]
    pub tab: Option<String>,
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

/// Whether the browser asks not to be measured: Do Not Track or Global
/// Privacy Control.
#[must_use]
pub fn opted_out(header: impl Fn(&str) -> Option<String>) -> bool {
    ["dnt", "sec-gpc"]
        .iter()
        .any(|name| header(name).is_some_and(|v| v.trim() == "1"))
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
        return Outcome::Refuse(400, "there is no such page");
    }
    // The page sends none without consent, nor under these signals; a page
    // that got it wrong is still not counted.
    if opted_out(&header) || is_synthetic(&header) {
        return Outcome::Drop;
    }
    Outcome::Count(exposure)
}

impl Exposure {
    /// Whether it names a guide the page could show now: a known arm and team,
    /// an old ranking if it names one, a week of a season, and this season (January's games are
    /// last year's season). It also bounds how many rows a script can make.
    fn is_real(&self, now: u64) -> bool {
        let year: u16 = time::format(now)
            .get(..4)
            .and_then(|y| y.parse().ok())
            .unwrap_or(0);
        ARMS.contains(&self.arm.as_str())
            && self
                .tab
                .as_deref()
                .is_none_or(|tab| OLD_RANKINGS.contains(&tab))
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
            .value("tab", self.tab.as_deref().unwrap_or(PICKS))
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

#[cfg(test)]
mod tests;
