//! The log on real SQLite.

mod delivery;
mod places;
mod surface;

use std::cell::RefCell;

use events_envelope::event::{Change, ChecksState};
use events_envelope::{
    Batch, Branch, CommitId, Data, Deliver, Event, EventId, EventType, Link, Source, Subscription,
    Time,
};
use rusqlite::types::Value as Cell;
use rusqlite::{Connection, params_from_iter};

use crate::log::Log;
use crate::sql::{Row, Sql, Value};

pub const NOW: i64 = 1_766_480_000;
pub const DAY: i64 = 24 * 3600;

/// An in-memory SQLite, as a Durable Object's would be.
pub struct Db(RefCell<Connection>);

impl Db {
    pub fn new() -> Self {
        Self(RefCell::new(Connection::open_in_memory().unwrap()))
    }
}

impl Sql for Db {
    fn run(&self, statement: &str, values: Vec<Value>) -> Result<Vec<Row>, String> {
        let db = self.0.borrow_mut();
        let mut prepared = db.prepare(statement).map_err(|e| e.to_string())?;
        let columns = prepared.column_count();
        let values = values.into_iter().map(|v| match v {
            Value::Null => Cell::Null,
            Value::Int(n) => Cell::Integer(n),
            Value::Text(t) => Cell::Text(t),
        });
        let rows = prepared
            .query_map(params_from_iter(values), |row| {
                (0..columns)
                    .map(|i| {
                        Ok(match row.get(i)? {
                            Cell::Integer(n) => Value::Int(n),
                            Cell::Text(t) => Value::Text(t),
                            _ => Value::Null,
                        })
                    })
                    .collect()
            })
            .map_err(|e| e.to_string())?;
        rows.collect::<Result<_, _>>().map_err(|e| e.to_string())
    }
}

/// Approval number `n` on GitHub.
pub fn approved(n: u64) -> Event {
    let data = Change {
        number: n,
        head: CommitId::parse(&"a".repeat(40)).unwrap(),
        link: Link::parse("https://github.com/jimhillr/monorepo/pull/7").unwrap(),
    };
    event(n, Data::ChangeApproved(data))
}

pub fn checks(n: u64) -> Event {
    let data = events_envelope::event::Checks {
        number: n,
        head: CommitId::parse(&"a".repeat(40)).unwrap(),
        state: ChecksState::Passed,
        link: Link::parse("https://github.com/jimhillr/monorepo/pull/7").unwrap(),
    };
    event(n, Data::ChecksFinished(data))
}

fn event(n: u64, data: Data) -> Event {
    Event::new(
        EventId::parse(&format!("github:{n}")).unwrap(),
        Source::GitHub,
        Time::from_unix(1_766_480_000),
        Branch::parse("claude/x").unwrap(),
        data,
    )
    .unwrap()
}

/// `genai/inbox`, pushed over a binding, wanting approvals.
pub fn inbox() -> Subscription {
    Subscription {
        key: "genai/inbox".into(),
        description: "test".into(),
        types: vec![EventType::ChangeApproved],
        on: true,
        deliver: Deliver::Binding {
            binding: "INBOX".into(),
            path: "/events".into(),
            secret: "INBOX_WEBHOOK_SECRET".into(),
        },
        batch: Batch::default(),
    }
}

/// `pane/list`, which only reads, wanting everything.
pub fn list() -> Subscription {
    Subscription {
        key: "pane/list".into(),
        types: EventType::ALL.to_vec(),
        deliver: Deliver::Pull,
        ..inbox()
    }
}

/// The numbers of the changes in a JSON array of events.
pub fn numbers(body: &str) -> Vec<u64> {
    serde_json::from_str::<Vec<Event>>(body)
        .unwrap()
        .iter()
        .map(|e| match e.data() {
            Data::ChangeApproved(c) => c.number,
            Data::ChecksFinished(c) => c.number,
            _ => 0,
        })
        .collect()
}

pub fn publish(log: &Log<Db>, ns: impl IntoIterator<Item = u64>, now: i64) {
    for n in ns {
        log.publish(&approved(n), now).unwrap();
    }
}
