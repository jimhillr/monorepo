//! How much Blue Eel is used
//! ([decision 0010](../../docs/decisions/0010-count-use-without-tracking.md)):
//! numbers only, never about anyone, and nothing during a learner's session.
//!
//! - **Visitors and visits**, signed in or not: the page posts one yes or
//!   no to [`VISIT_PATH`] and the shared `telemetry_visits` counts it. Two
//!   numbers a day are kept.
//! - **Signed-in adults**: how many different ones used Blue Eel in the last
//!   30 days ([`adults`]), counted from the date Blue Eel already keeps of
//!   each adult's last sign-in. The hourly run after midnight UTC keeps the
//!   day's total ([`Total`]). Only while [`ADULTS_SWITCH`] is `on`.
//! - **Crash reports** from a signed-in adult's page ([`crash`]).
//!
//! The admin reads all three on **Usage** ([`USAGE_PATH`]). This file is
//! plain Rust; `usage/object.rs` connects it to the Workers runtime.

pub mod crash;
#[cfg(target_arch = "wasm32")]
pub mod object;

use feedback_worker::{front_door, is_synthetic};
use product_db::{Op, Select};
use serde::{Deserialize, Serialize};
use telemetry_visits::count::{DayCount, MONTH, Opened, Span, Traffic, is_crawler, opted_out};

use crate::feedback::store::FeedbackDb as Db;
use crate::guardians::count;
use crate::retention::tables::SEEN;
use crate::retention::{DAY, date};
use crash::{Crash, Kept};

/// Where a page says it opened, on Blue Eel's own origin.
pub const VISIT_PATH: &str = "/api/visit";
/// Where a signed-in adult's page says it broke, on the same origin.
pub const CRASH_PATH: &str = "/api/crash";
/// The numbers, for the admin.
pub const USAGE_PATH: &str = "/api/usage";
/// The rate limit both posts share, by address, which is never stored.
pub const LIMITER: &str = "USAGE_IP_LIMITER";
/// Posts one address may make in a minute: a class behind one address opens
/// Blue Eel together.
pub const PER_IP: u32 = 60;
/// The `[vars]` switch for counting signed-in adults. On only while the
/// learner notice says the date is used for it; a test below holds the two
/// together.
pub const ADULTS_SWITCH: &str = "COUNT_ADULTS";
/// The largest body a page may send, in bytes.
const MAX_BODY: usize = 256;
/// How many days' totals are kept, as long as the visits.
const KEEP_TOTALS: usize = telemetry_visits::count::KEEP_DAYS;

/// Which of the two posts a path is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Post {
    Visit,
    Crash,
}

/// The post `path` is, if any.
#[must_use]
pub fn post(path: &str) -> Option<Post> {
    match path {
        VISIT_PATH => Some(Post::Visit),
        CRASH_PATH => Some(Post::Crash),
        _ => None,
    }
}

/// What to do with a post.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// Answer with this status and short text, and count nothing.
    Refuse(u16, &'static str),
    /// Answer 202 and count nothing.
    Drop,
    /// Rate-limit, then count it.
    Visit(Opened),
    Crash(Crash),
}

/// Decides what to do with a post. `header` looks a request header up by
/// its lowercase name and `origin` is the request URL's own. A browser that
/// asks not to be measured is neither counted nor listened to.
#[must_use]
pub fn check(
    post: Post,
    method: &str,
    origin: &str,
    header: impl Fn(&str) -> Option<String>,
    body: &[u8],
) -> Outcome {
    let body = match front_door(method, origin, &header, body, MAX_BODY) {
        Ok(body) => body,
        Err((status, words)) => return Outcome::Refuse(status, words),
    };
    let read = match post {
        Post::Visit => serde_json::from_str(body).ok().map(Outcome::Visit),
        Post::Crash => Crash::read(body).map(Outcome::Crash),
    };
    let Some(read) = read else {
        return Outcome::Refuse(400, "it can't be read");
    };
    if opted_out(&header) || is_synthetic(&header) || is_crawler(&header) {
        return Outcome::Drop;
    }
    read
}

/// How many different adults used Blue Eel on the last 30 UTC days, today
/// included: exact, because each adult has one row with the last day they
/// were seen ([`crate::retention::signed_in`]).
///
/// # Errors
///
/// Why the database couldn't be read. It names nobody.
pub async fn adults<D: Db>(db: &D, now: u64) -> Result<u32, product_db::Error> {
    let since = (now / DAY + 1).saturating_sub(MONTH) * DAY;
    let since = i64::try_from(since).unwrap_or(i64::MAX);
    let seen = count(db, Select::all(&SEEN).filter("seen_at", Op::Ge, since)).await?;
    Ok(u32::try_from(seen).unwrap_or(u32::MAX))
}

/// Whether the hourly run at `now` is the day's first, which keeps the total.
#[must_use]
pub fn totals_at(now: u64) -> bool {
    now % DAY < 3_600
}

/// How many adults used Blue Eel in the 30 days that ended with `day`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Total {
    /// Days since 1970-01-01, UTC.
    pub day: u64,
    pub adults: u32,
}

/// Adds a day's total, replacing the same day's, dropping the oldest.
pub fn keep_total(totals: &mut Vec<Total>, total: Total) {
    totals.retain(|t| t.day != total.day);
    totals.push(total);
    let extra = totals.len().saturating_sub(KEEP_TOTALS);
    totals.drain(..extra);
}

/// Everything the counter object keeps that the admin may read.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Counted {
    pub traffic: Traffic,
    pub totals: Vec<Total>,
    pub crashes: Vec<Kept>,
}

/// `GET /api/usage`.
#[must_use]
pub fn answer(counted: &Counted, adults: Option<u32>) -> serde_json::Value {
    let on = |day: u64| date(day.saturating_mul(DAY));
    let row = |d: &DayCount| serde_json::json!({ "date": on(d.day), "visitors": d.visitors, "visits": d.visits });
    let Span {
        visits,
        visitors_at_least,
        visitors_at_most,
    } = counted.traffic.last_30_days;
    serde_json::json!({
        "today": counted.traffic.today.as_ref().map(row),
        "last_30_days": {
            "visits": visits,
            "visitors_at_least": visitors_at_least,
            "visitors_at_most": visitors_at_most,
        },
        "days": counted.traffic.days.iter().map(row).collect::<Vec<_>>(),
        // `null` while they aren't counted.
        "adults": adults.map(|now| serde_json::json!({
            "last_30_days": now,
            "days": counted.totals.iter().rev()
                .map(|t| serde_json::json!({ "date": on(t.day), "adults": t.adults }))
                .collect::<Vec<_>>(),
        })),
        "crashes": counted.crashes.iter().rev()
            .map(|c| serde_json::json!({
                "date": on(c.day),
                "version": c.crash.version,
                "page": c.crash.page,
                "place": c.crash.place,
                "times": c.times,
            }))
            .collect::<Vec<_>>(),
    })
}

#[cfg(test)]
mod tests;
