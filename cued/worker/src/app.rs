//! Cued's API: everything behind sign-in, with no Workers code.
//!
//! An [`App`] is one moment of it. The glue has already checked who is
//! asking; every read and write below is then for that account and no
//! other, because each query filters on it.

mod list;
mod next;
mod pairing;
mod partner;
mod refresh;
mod routes;
mod search;
mod suggest;
mod titles;
mod together;
mod watched;

pub use refresh::Refreshed;
pub use routes::Asked;
pub use titles::{StoredFilm, StoredShow};

use std::cell::Cell;

use auth_sdk_account::product::Store;
use chrono::{DateTime, Datelike};
use cued_catalog::{Catalog, Paces, Source, Transport, Unanswered};
use cued_core::Day;
use cued_wire::Problem;
use product_db::{Error, Insert, Op, Select};
use serde::{Deserialize, Serialize};

use crate::tables::PACES;

/// What the title sources are told we are (`build.rs`).
pub const CLIENT: &str = env!("CUED_CLIENT");

/// An answer to send: JSON with a status.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Answer {
    pub status: u16,
    pub body: String,
}

impl Answer {
    fn json(status: u16, body: &impl Serialize) -> Self {
        serde_json::to_string(body).map_or_else(
            |_| Self::problem(500, "Something went wrong. Try again."),
            |body| Self { status, body },
        )
    }

    /// What went wrong, in words to show.
    #[must_use]
    pub fn problem(status: u16, problem: &str) -> Self {
        let problem = Problem {
            problem: problem.into(),
        };
        Self {
            status,
            body: serde_json::to_string(&problem).unwrap_or_default(),
        }
    }
}

/// Why a request wasn't done.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Fault {
    /// The request can't be done as asked: a status and words to show.
    Refused(u16, &'static str),
    /// A title source gave no answer.
    Source(Source, Unanswered),
    Database(Error),
}

impl From<Error> for Fault {
    fn from(error: Error) -> Self {
        Self::Database(error)
    }
}

impl Fault {
    /// What to tell the person. Never what broke inside.
    #[must_use]
    pub fn answer(&self) -> Answer {
        match self {
            Self::Refused(status, words) => Answer::problem(*status, words),
            Self::Source(_, Unanswered::NoSuchTitle) => {
                Answer::problem(404, "There is no such title.")
            }
            Self::Source(source, _) => {
                let name = source.name();
                let words = format!("{name} isn't answering right now. Try again in a minute.");
                Answer::problem(503, &words)
            }
            Self::Database(Error::OverBudget { .. }) => {
                let words = "Cued has saved all it can for today. Try again tomorrow.";
                Answer::problem(503, words)
            }
            Self::Database(_) => Answer::problem(500, "Something went wrong. Try again."),
        }
    }

    /// For the log: no account ID and nothing a person typed.
    #[must_use]
    pub fn for_log(&self) -> String {
        match self {
            Self::Refused(status, _) => format!("refused with {status}"),
            Self::Source(source, why) => format!("{}: {why}", source.name()),
            Self::Database(error) => error.to_string(),
        }
    }
}

/// One moment of the API.
pub struct App<'a, S, T> {
    store: &'a S,
    catalog: Catalog<T>,
    now_ms: u64,
    today: Day,
    /// Whether a source was asked, so what was asked is worth keeping.
    asked: Cell<bool>,
}

#[derive(Deserialize)]
struct PacesRow {
    paces: String,
}

impl<'a, S: Store, T: Transport> App<'a, S, T> {
    /// `day` is what the person's device says today is
    /// ([`cued_wire::DAY_HEADER`]). It counts only when it could be true
    /// somewhere on Earth; otherwise the day in UTC does.
    ///
    /// # Errors
    ///
    /// The database's.
    pub async fn open(
        store: &'a S,
        transport: T,
        now_ms: u64,
        day: Option<&str>,
    ) -> Result<Self, Fault> {
        let rows: Vec<PacesRow> = store
            .all(&Select::all(&PACES).filter("id", Op::Eq, 1))
            .await?;
        // Lost or unreadable counts start again from none.
        let paces: Paces = rows
            .first()
            .and_then(|row| serde_json::from_str(&row.paces).ok())
            .unwrap_or_default();
        Ok(Self {
            store,
            catalog: Catalog::new(transport, CLIENT, paces),
            now_ms,
            today: today(now_ms, day),
            asked: Cell::new(false),
        })
    }

    fn now(&self) -> u64 {
        self.now_ms / 1000
    }

    /// The catalog, about to be asked something.
    fn sources(&self) -> &Catalog<T> {
        self.asked.set(true);
        &self.catalog
    }

    /// Keeps what was asked of the sources, for the next request to count.
    /// Two requests at the same moment can each miss the other's. The
    /// sources allow several times what we do, and an answer of "too many"
    /// still stops us.
    ///
    /// # Errors
    ///
    /// The database's.
    pub async fn close(self) -> Result<(), Fault> {
        if !self.asked.get() {
            return Ok(());
        }
        let paces = serde_json::to_string(&self.catalog.paces()).unwrap_or_default();
        let row = Insert::row(&PACES)
            .value("id", 1)
            .value("paces", paces)
            .or_update(&["paces"]);
        Ok(self.store.write(&[row.into()]).await?)
    }
}

/// The person's day, if `day` is within a day of UTC's, else UTC's.
fn today(now_ms: u64, day: Option<&str>) -> Day {
    const DAY_MS: u64 = 24 * 60 * 60 * 1000;
    let utc = day_of(now_ms);
    let near = [
        day_of(now_ms.saturating_sub(DAY_MS)),
        utc,
        day_of(now_ms + DAY_MS),
    ];
    day.and_then(|day| day.parse().ok())
        .filter(|day| near.contains(day))
        .unwrap_or(utc)
}

/// The day in UTC at `ms`. A time no calendar has is the first day there is.
fn day_of(ms: u64) -> Day {
    let first = || Day::new(1, 1, 1).unwrap_or_else(|_| unreachable!("a real day"));
    let Some(at) = i64::try_from(ms)
        .ok()
        .and_then(DateTime::from_timestamp_millis)
    else {
        return first();
    };
    let part = |n: u32| u8::try_from(n).unwrap_or_default();
    u16::try_from(at.year())
        .ok()
        .and_then(|year| Day::new(year, part(at.month()), part(at.day())).ok())
        .unwrap_or_else(first)
}

/// Bytes as text.
#[must_use]
pub fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write as _;
    bytes.iter().fold(String::new(), |mut text, byte| {
        let _ = write!(text, "{byte:02x}");
        text
    })
}

/// A time for a database column.
fn column(ms: u64) -> i64 {
    i64::try_from(ms).unwrap_or(i64::MAX)
}

#[cfg(test)]
mod tests;
