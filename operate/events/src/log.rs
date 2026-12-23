//! The ordered log and each subscription's place in it.
//!
//! One Durable Object runs one [`Log`] call at a time, and a call never
//! waits on anything, so each is all or nothing. Times are Unix seconds.

use events_envelope::{Deliver, Event, Subscription};
use serde::Serialize;

use crate::report::{Report, Standing};
use crate::retry::{self, Outcome};
use crate::sql::{Row, Sql, Value};

/// How long an event stays in the log.
pub const KEEP: i64 = 7 * 24 * 3600;
/// How often old events are cleared out and the hub reports.
pub const SWEEP: i64 = 24 * 3600;
/// The most events in the log. A week at 100 times today's rate fits; past
/// it `publish` refuses, so a sender in a loop can't run up storage.
pub const MAX_KEPT: i64 = 200_000;
/// The most events one read gives.
pub const MAX_READ: u32 = 100;
/// If the hub dies during an attempt, the next one is this much later.
const LEASE: i64 = 60;
/// Past any place in the log, and exact as a JavaScript number.
const LAST: i64 = 1 << 52;

const TABLES: [&str; 3] = [
    "CREATE TABLE IF NOT EXISTS facts (name TEXT PRIMARY KEY, value TEXT NOT NULL) WITHOUT ROWID",
    "CREATE TABLE IF NOT EXISTS events (
       seq INTEGER PRIMARY KEY, id TEXT NOT NULL UNIQUE, type TEXT NOT NULL,
       at INTEGER NOT NULL, body TEXT NOT NULL)",
    // `place`: the last event it is done with. `flight`: the last event of
    // the delivery being tried, kept so a retry sends the same events under
    // the same ID. `spec`: the subscription as it was, to notice a change.
    "CREATE TABLE IF NOT EXISTS places (
       subscription TEXT PRIMARY KEY, spec TEXT NOT NULL, place INTEGER NOT NULL,
       flight INTEGER, tries INTEGER NOT NULL DEFAULT 0, since INTEGER,
       next INTEGER NOT NULL DEFAULT 0, parked INTEGER NOT NULL DEFAULT 0,
       why TEXT, missed INTEGER NOT NULL DEFAULT 0) WITHOUT ROWID",
];

/// What `publish` answers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Receipt {
    /// The event's place in the log.
    pub seq: i64,
    /// The hub already had it; nothing was added.
    pub duplicate: bool,
}

/// One delivery to try now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Attempt {
    pub subscription: String,
    pub last: i64,
    /// `webhook-id`: the same on every retry of the same events.
    pub id: String,
    /// The events, oldest first, as a JSON array.
    pub body: String,
}

/// What `read` answers.
#[derive(Debug, PartialEq, Eq)]
pub struct Page {
    /// The events, oldest first, as a JSON array.
    pub events: String,
    /// Pass this as `after` next time to say these are done with.
    pub next: i64,
    /// Whether more were waiting than fit.
    pub more: bool,
    /// How many of its events left the log before it was done with them,
    /// since the last time it moved its place.
    pub missed: i64,
}

#[derive(Debug, Clone, Default)]
struct Place {
    place: i64,
    flight: Option<i64>,
    tries: i64,
    since: Option<i64>,
    next: i64,
    parked: bool,
    why: Option<String>,
    missed: i64,
}

/// The log, over one database.
pub struct Log<'a, S: Sql> {
    sql: &'a S,
    subscriptions: &'a [Subscription],
}

impl<'a, S: Sql> Log<'a, S> {
    /// The log of a database [`Log::open`] has already readied.
    #[must_use]
    pub fn new(sql: &'a S, subscriptions: &'a [Subscription]) -> Self {
        Self { sql, subscriptions }
    }

    /// Opens the log and brings the places in line with the subscriptions
    /// this build has. A new one starts at the end of the log, so it hears
    /// what happens from now on; one that is gone or off loses its place;
    /// a changed one is tried again at once.
    ///
    /// # Errors
    ///
    /// Only the database's own.
    pub fn open(sql: &'a S, subscriptions: &'a [Subscription]) -> Result<Self, String> {
        for table in TABLES {
            sql.run(table, vec![])?;
        }
        let log = Self::new(sql, subscriptions);
        let head = log.head()?;
        for row in sql.run("SELECT subscription, spec FROM places", vec![])? {
            let [key, spec] = texts(row)?;
            let found = log.listening().find(|s| s.key == key);
            match found {
                None => {
                    sql.run(
                        "DELETE FROM places WHERE subscription = ?",
                        vec![key.as_str().into()],
                    )?;
                }
                Some(s) if spec_of(s)? != spec => {
                    sql.run(
                        "UPDATE places SET spec = ?, flight = NULL, next = 0 WHERE subscription = ?",
                        vec![spec_of(s)?.as_str().into(), key.as_str().into()],
                    )?;
                }
                Some(_) => {}
            }
        }
        for s in log.listening() {
            sql.run(
                "INSERT INTO places (subscription, spec, place) VALUES (?, ?, ?)
                 ON CONFLICT (subscription) DO NOTHING",
                vec![
                    s.key.as_str().into(),
                    spec_of(s)?.as_str().into(),
                    head.into(),
                ],
            )?;
        }
        Ok(log)
    }

    fn listening(&self) -> impl Iterator<Item = &'a Subscription> + use<'a, S> {
        self.subscriptions.iter().filter(|s| s.on)
    }

    fn pushed(&self) -> impl Iterator<Item = &'a Subscription> + use<'a, S> {
        self.listening().filter(|s| s.deliver != Deliver::Pull)
    }

    /// Adds an event, unless the log holds one with its ID.
    ///
    /// # Errors
    ///
    /// A full log ([`MAX_KEPT`]), or the database's own.
    pub fn publish(&self, event: &Event, now: i64) -> Result<Receipt, String> {
        let id = event.id().as_str();
        let held = self
            .sql
            .run("SELECT seq FROM events WHERE id = ?", vec![id.into()])?;
        if let Some(seq) = first_int(&held) {
            return Ok(Receipt {
                seq,
                duplicate: true,
            });
        }
        let head = self.head()?;
        let oldest = first_int(&self.sql.run("SELECT MIN(seq) FROM events", vec![])?);
        if oldest.is_some_and(|o| head - o + 1 >= MAX_KEPT) {
            return Err("the log is full".into());
        }
        let seq = head + 1;
        self.set_fact("head", &seq.to_string())?;
        self.sql.run(
            "INSERT INTO events (seq, id, type, at, body) VALUES (?, ?, ?, ?, ?)",
            vec![
                seq.into(),
                id.into(),
                event.kind().name().into(),
                now.into(),
                event.to_json()?.as_str().into(),
            ],
        )?;
        Ok(Receipt {
            seq,
            duplicate: false,
        })
    }

    /// The deliveries to try now, at most one for each subscription. Each
    /// is on record as being tried, so ask [`Log::finish`] with how it went.
    ///
    /// # Errors
    ///
    /// Only the database's own.
    pub fn due(&self, now: i64) -> Result<Vec<Attempt>, String> {
        let mut attempts = Vec::new();
        for s in self.pushed() {
            let place = self.place(&s.key)?;
            if self.ready_at(s, &place, now)?.is_none_or(|at| at > now) {
                continue;
            }
            let rows = self.waiting(s, place.place, place.flight, s.batch.max_events)?;
            let (Some((first, _, _)), Some((last, _, _))) = (rows.first(), rows.last()) else {
                continue;
            };
            self.sql.run(
                "UPDATE places SET flight = ?, next = ? WHERE subscription = ?",
                vec![(*last).into(), (now + LEASE).into(), s.key.as_str().into()],
            )?;
            attempts.push(Attempt {
                subscription: s.key.clone(),
                last: *last,
                id: format!("{}:{first}-{last}", s.key),
                body: array(&rows),
            });
        }
        Ok(attempts)
    }

    /// Records how an attempt ended.
    ///
    /// # Errors
    ///
    /// Only the database's own.
    pub fn finish(&self, attempt: &Attempt, outcome: Outcome, now: i64) -> Result<(), String> {
        let key = attempt.subscription.as_str();
        let place = self.place(key)?;
        if outcome == Outcome::Delivered {
            return self.done(key, &place, attempt.last);
        }
        let since = place.since.unwrap_or(now);
        let tries = place.tries + 1;
        let mut next = retry::after(outcome, tries, since, now);
        if place.parked {
            next.parked = true;
            next.at = next.at.max(now + retry::PROBE);
        }
        self.sql.run(
            "UPDATE places SET tries = ?, since = ?, next = ?, parked = ?, why = ?
             WHERE subscription = ?",
            vec![
                tries.into(),
                since.into(),
                next.at.into(),
                next.parked.into(),
                outcome.why().as_str().into(),
                key.into(),
            ],
        )?;
        Ok(())
    }

    /// Reads a subscription's events after `after`, which also says it is
    /// done with everything up to there; with no `after`, reads from its
    /// place and moves nothing. A place never goes back. `None` when no such
    /// subscription is on.
    ///
    /// # Errors
    ///
    /// Only the database's own.
    pub fn read(&self, key: &str, after: Option<i64>, limit: u32) -> Result<Option<Page>, String> {
        let Some(s) = self.listening().find(|s| s.key == key) else {
            return Ok(None);
        };
        let head = self.head()?;
        let mut place = self.place(key)?;
        let missed = place.missed;
        if let Some(after) = after.map(|a| a.min(head)).filter(|a| *a >= place.place) {
            self.done(key, &place, after)?;
            place.place = after;
        }
        let limit = limit.clamp(1, MAX_READ);
        let mut rows = self.waiting(s, place.place, None, limit + 1)?;
        let more = rows.len() > limit as usize;
        rows.truncate(limit as usize);
        let next = match rows.last() {
            Some((seq, _, _)) if more => *seq,
            _ => head,
        };
        Ok(Some(Page {
            events: array(&rows),
            next,
            more,
            missed,
        }))
    }

    /// Clears out events older than [`KEEP`]. A subscription still waiting
    /// on some of them has missed them, and the report says how many.
    ///
    /// # Errors
    ///
    /// Only the database's own.
    pub fn sweep(&self, now: i64) -> Result<(), String> {
        let kept = self.sql.run(
            "SELECT seq FROM events WHERE at > ? ORDER BY seq LIMIT 1",
            vec![(now - KEEP).into()],
        )?;
        let cut = first_int(&kept).map_or(self.head()?, |seq| seq - 1);
        for s in self.listening() {
            let place = self.place(&s.key)?;
            if place.place >= cut {
                continue;
            }
            let missed = self.count(s, place.place, cut)?;
            self.sql.run(
                "UPDATE places SET place = ?, missed = missed + ?,
                   flight = CASE WHEN flight <= ? THEN NULL ELSE flight END
                 WHERE subscription = ?",
                vec![cut.into(), missed.into(), cut.into(), s.key.as_str().into()],
            )?;
        }
        self.sql
            .run("DELETE FROM events WHERE seq <= ?", vec![cut.into()])?;
        Ok(())
    }

    /// Records that a sweep and its report are done.
    ///
    /// # Errors
    ///
    /// Only the database's own.
    pub fn swept(&self, now: i64) -> Result<(), String> {
        self.set_fact("swept", &now.to_string())
    }

    /// When the hub next has something to do: a delivery or a sweep.
    ///
    /// # Errors
    ///
    /// Only the database's own.
    pub fn wake_at(&self, now: i64) -> Result<i64, String> {
        let mut at = self.sweep_at(now)?;
        for s in self.pushed() {
            if let Some(ready) = self.ready_at(s, &self.place(&s.key)?, now)? {
                at = at.min(ready);
            }
        }
        Ok(at.max(now))
    }

    /// When the next sweep is due. A new log's first is due at once, which
    /// also writes its first report.
    ///
    /// # Errors
    ///
    /// Only the database's own.
    pub fn sweep_at(&self, now: i64) -> Result<i64, String> {
        Ok(self
            .fact("swept")?
            .and_then(|t| t.parse::<i64>().ok())
            .map_or(now, |t| t + SWEEP))
    }

    /// How the hub and every subscription are doing.
    ///
    /// # Errors
    ///
    /// Only the database's own.
    pub fn report(&self, now: i64) -> Result<Report, String> {
        let head = self.head()?;
        let mut standings = Vec::new();
        for s in self.listening() {
            let p = self.place(&s.key)?;
            standings.push(Standing {
                subscription: s.key.clone(),
                pushed: s.deliver != Deliver::Pull,
                place: p.place,
                waiting: self.count(s, p.place, head)?,
                failed_tries: p.tries,
                failing_since: p.since,
                parked: p.parked,
                why: p.why,
                missed: p.missed,
            });
        }
        Ok(Report::new(now, head, standings))
    }

    /// Whether these alerts differ from the last ones [`Log::told`].
    ///
    /// # Errors
    ///
    /// Only the database's own.
    pub fn news(&self, alerts: &str) -> Result<bool, String> {
        Ok(self.fact("alerts")?.as_deref() != Some(alerts))
    }

    /// Records that these alerts have gone out.
    ///
    /// # Errors
    ///
    /// Only the database's own.
    pub fn told(&self, alerts: &str) -> Result<(), String> {
        self.set_fact("alerts", alerts)
    }

    /// The last event's place in the log, 0 before the first.
    fn head(&self) -> Result<i64, String> {
        Ok(self.fact("head")?.and_then(|t| t.parse().ok()).unwrap_or(0))
    }

    /// When a delivery to `s` may go: `None` with nothing waiting.
    fn ready_at(&self, s: &Subscription, p: &Place, now: i64) -> Result<Option<i64>, String> {
        if p.flight.is_some() {
            return Ok(Some(p.next));
        }
        let rows = self.waiting(s, p.place, None, s.batch.max_events)?;
        let Some((_, oldest, _)) = rows.first() else {
            return Ok(None);
        };
        let full = rows.len() >= s.batch.max_events as usize;
        let gathered = if full {
            now
        } else {
            oldest + i64::from(s.batch.wait_seconds)
        };
        Ok(Some(gathered.max(p.next)))
    }

    /// Moves a place to `to` with a clean record, and lands any flight it
    /// passed.
    fn done(&self, key: &str, place: &Place, to: i64) -> Result<(), String> {
        let flight = place.flight.filter(|f| *f > to);
        self.sql.run(
            "UPDATE places SET place = MAX(place, ?), flight = ?, tries = 0, since = NULL,
               next = 0, parked = 0, why = NULL, missed = 0
             WHERE subscription = ?",
            vec![to.into(), flight.into(), key.into()],
        )?;
        Ok(())
    }

    /// `(seq, at, body)` of up to `limit` events `s` wants after `after`,
    /// up to `until`.
    fn waiting(
        &self,
        s: &Subscription,
        after: i64,
        until: Option<i64>,
        limit: u32,
    ) -> Result<Vec<(i64, i64, String)>, String> {
        let mut values: Vec<Value> = vec![after.into(), until.unwrap_or(LAST).into()];
        values.extend(s.types.iter().map(|t| Value::from(t.name())));
        values.push(i64::from(limit).into());
        let rows = self.sql.run(
            &format!(
                "SELECT seq, at, body FROM events
                 WHERE seq > ? AND seq <= ? AND type IN ({}) ORDER BY seq LIMIT ?",
                marks(s)
            ),
            values,
        )?;
        rows.into_iter()
            .map(|row| match <[Value; 3]>::try_from(row) {
                Ok([Value::Int(seq), Value::Int(at), Value::Text(body)]) => Ok((seq, at, body)),
                _ => Err("a row of events has another shape".into()),
            })
            .collect()
    }

    fn count(&self, s: &Subscription, after: i64, until: i64) -> Result<i64, String> {
        let mut values: Vec<Value> = vec![after.into(), until.into()];
        values.extend(s.types.iter().map(|t| Value::from(t.name())));
        let rows = self.sql.run(
            &format!(
                "SELECT COUNT(*) FROM events WHERE seq > ? AND seq <= ? AND type IN ({})",
                marks(s)
            ),
            values,
        )?;
        Ok(first_int(&rows).unwrap_or(0))
    }

    fn place(&self, key: &str) -> Result<Place, String> {
        let rows = self.sql.run(
            "SELECT place, flight, tries, since, next, parked, why, missed FROM places
             WHERE subscription = ?",
            vec![key.into()],
        )?;
        let Some(row) = rows.into_iter().next() else {
            return Err("the subscription has no place".into());
        };
        let n = |i: usize| row.get(i).and_then(Value::int);
        Ok(Place {
            place: n(0).unwrap_or(0),
            flight: n(1),
            tries: n(2).unwrap_or(0),
            since: n(3),
            next: n(4).unwrap_or(0),
            parked: n(5) == Some(1),
            missed: n(7).unwrap_or(0),
            why: row.into_iter().nth(6).and_then(Value::text),
        })
    }

    fn fact(&self, name: &str) -> Result<Option<String>, String> {
        let rows = self
            .sql
            .run("SELECT value FROM facts WHERE name = ?", vec![name.into()])?;
        Ok(rows
            .into_iter()
            .next()
            .and_then(|row| row.into_iter().next())
            .and_then(Value::text))
    }

    fn set_fact(&self, name: &str, value: &str) -> Result<(), String> {
        self.sql.run(
            "INSERT INTO facts (name, value) VALUES (?, ?)
             ON CONFLICT (name) DO UPDATE SET value = excluded.value",
            vec![name.into(), value.into()],
        )?;
        Ok(())
    }
}

fn spec_of(s: &Subscription) -> Result<String, String> {
    serde_json::to_string(s).map_err(|e| e.to_string())
}

/// `?` for each type `s` wants.
fn marks(s: &Subscription) -> String {
    vec!["?"; s.types.len()].join(", ")
}

/// The bodies as one JSON array.
fn array(rows: &[(i64, i64, String)]) -> String {
    let bodies: Vec<&str> = rows.iter().map(|(_, _, body)| body.as_str()).collect();
    format!("[{}]", bodies.join(","))
}

fn first_int(rows: &[Row]) -> Option<i64> {
    rows.first()?.first()?.int()
}

fn texts<const N: usize>(row: Row) -> Result<[String; N], String> {
    row.into_iter()
        .map(Value::text)
        .collect::<Option<Vec<_>>>()
        .and_then(|v| v.try_into().ok())
        .ok_or_else(|| "a row of places has another shape".into())
}
