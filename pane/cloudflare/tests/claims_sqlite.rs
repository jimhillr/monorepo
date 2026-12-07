//! The ops against real SQLite with the real migration, so the SQL D1 runs
//! is the SQL these tests check.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::future::Future;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

use pane_cloudflare::claims::rules::{Ask, Refusal};
use pane_cloudflare::claims::{Db, handle};
use rusqlite::Connection;
use serde_json::Value;

struct Sqlite(Connection);

fn bind(params: &[Value]) -> Vec<rusqlite::types::Value> {
    params
        .iter()
        .map(|v| match v {
            Value::Number(n) => rusqlite::types::Value::Integer(n.as_i64().unwrap()),
            Value::String(s) => rusqlite::types::Value::Text(s.clone()),
            _ => rusqlite::types::Value::Null,
        })
        .collect()
}

fn to_json(v: rusqlite::types::ValueRef<'_>) -> Value {
    use rusqlite::types::ValueRef;
    match v {
        ValueRef::Integer(i) => Value::from(i),
        ValueRef::Text(t) => Value::from(String::from_utf8_lossy(t).to_string()),
        _ => Value::Null,
    }
}

impl Db for Sqlite {
    async fn run(&self, sql: &str, params: &[Value]) -> Result<i64, String> {
        let n = self
            .0
            .execute(sql, rusqlite::params_from_iter(bind(params)))
            .map_err(|e| e.to_string())?;
        Ok(i64::try_from(n).unwrap())
    }

    async fn rows(&self, sql: &str, params: &[Value]) -> Result<Vec<Value>, String> {
        let mut stmt = self.0.prepare(sql).map_err(|e| e.to_string())?;
        let names: Vec<String> = stmt
            .column_names()
            .iter()
            .map(|s| (*s).to_string())
            .collect();
        let mut rows = stmt
            .query(rusqlite::params_from_iter(bind(params)))
            .map_err(|e| e.to_string())?;
        let mut out = Vec::new();
        while let Some(row) = rows.next().map_err(|e| e.to_string())? {
            let mut obj = serde_json::Map::new();
            for (i, name) in names.iter().enumerate() {
                obj.insert(name.clone(), to_json(row.get_ref(i).unwrap()));
            }
            out.push(Value::Object(obj));
        }
        Ok(out)
    }
}

/// SQLite answers at once, so one poll finishes every op.
fn block_on<F: Future>(f: F) -> F::Output {
    let mut cx = Context::from_waker(Waker::noop());
    match pin!(f).poll(&mut cx) {
        Poll::Ready(v) => v,
        Poll::Pending => panic!("the SQLite Db never waits"),
    }
}

fn db() -> Sqlite {
    let c = Connection::open_in_memory().unwrap();
    c.execute_batch("PRAGMA foreign_keys = ON;").unwrap();
    c.execute_batch(include_str!("../migrations/0001_claims.sql"))
        .unwrap();
    Sqlite(c)
}

fn op(db: &Sqlite, op: &str, ask: &Ask, now: i64) -> Result<Value, Refusal> {
    block_on(handle(db, op, ask, now))
}

fn register(db: &Sqlite, kind: &str, now: i64) -> String {
    let ask = Ask {
        kind: kind.into(),
        label: format!("{kind} session"),
        link: "https://claude.ai/code/x".into(),
        ..Ask::default()
    };
    let v = op(db, "register", &ask, now).unwrap();
    v["id"].as_str().unwrap().to_string()
}

fn claim(id: &str, project: &str, item: &str) -> Ask {
    Ask {
        id: id.into(),
        project: project.into(),
        item: item.into(),
        ..Ask::default()
    }
}

fn status(r: Result<Value, Refusal>) -> u16 {
    r.err().map_or(200, |e| e.0)
}

#[test]
fn register_hands_out_distinct_ids() {
    let db = db();
    let a = register(&db, "agent", 0);
    let b = register(&db, "person", 0);
    assert_ne!(a, b);
    assert_eq!(a.len(), 16);
    let bad = Ask {
        kind: "robot".into(),
        label: "x".into(),
        ..Ask::default()
    };
    assert_eq!(status(op(&db, "register", &bad, 0)), 400);
}

#[test]
fn an_item_has_one_holder() {
    let db = db();
    let (a, b) = (register(&db, "agent", 0), register(&db, "agent", 0));
    let item = "cookbook/issues/x.md";
    assert_eq!(
        status(op(&db, "claim", &claim(&a, "cookbook", item), 1)),
        200
    );
    let r = op(&db, "claim", &claim(&b, "cookbook", item), 2);
    assert_eq!(r.as_ref().err().map(|e| e.0), Some(409));
    assert!(r.err().unwrap().1.contains("claimed by another"));
    assert_eq!(
        status(op(
            &db,
            "claim",
            &claim(&b, "cookbook", "cookbook/issues/y.md"),
            3
        )),
        200
    );
}

#[test]
fn a_project_stops_at_its_cap() {
    let db = db();
    let ids: Vec<String> = (0..3).map(|_| register(&db, "agent", 0)).collect();
    assert_eq!(
        status(op(&db, "claim", &claim(&ids[0], "bear_down", ""), 1)),
        200
    );
    assert_eq!(
        status(op(&db, "claim", &claim(&ids[1], "bear_down", ""), 1)),
        200
    );
    assert_eq!(
        status(op(&db, "claim", &claim(&ids[2], "bear_down", ""), 1)),
        409
    );
    let mut wider = claim(&ids[2], "bear_down", "");
    wider.max_holders = 3;
    assert_eq!(status(op(&db, "claim", &wider, 1)), 200);
    // Moving your own claim inside the project never counts against you.
    let mut own = claim(&ids[0], "bear_down", "bear_down/issues/b.md");
    own.max_holders = 3;
    assert_eq!(status(op(&db, "claim", &own, 2)), 200);
}

#[test]
fn release_and_leave_free_the_project() {
    let db = db();
    let ids: Vec<String> = (0..3).map(|_| register(&db, "agent", 0)).collect();
    for id in &ids[..2] {
        assert_eq!(status(op(&db, "claim", &claim(id, "pane", ""), 1)), 200);
    }
    assert_eq!(status(op(&db, "release", &claim(&ids[0], "", ""), 2)), 200);
    assert_eq!(
        status(op(&db, "claim", &claim(&ids[2], "pane", ""), 3)),
        200
    );
    assert_eq!(status(op(&db, "leave", &claim(&ids[1], "", ""), 4)), 200);
    assert_eq!(
        status(op(&db, "heartbeat", &claim(&ids[1], "", ""), 5)),
        404
    );
}

#[test]
fn a_silent_holder_lapses_and_frees_its_claim() {
    let db = db();
    let (a, b) = (register(&db, "agent", 0), register(&db, "agent", 0));
    let item = "pane/issues/p.md";
    assert_eq!(status(op(&db, "claim", &claim(&a, "pane", item), 0)), 200);
    // b keeps beating; a goes quiet past its 30-minute lease.
    assert_eq!(status(op(&db, "heartbeat", &claim(&b, "", ""), 1799)), 200);
    assert_eq!(
        status(op(&db, "claim", &claim(&b, "pane", item), 1801)),
        200
    );
    assert_eq!(status(op(&db, "heartbeat", &claim(&a, "", ""), 1801)), 404);
    let v = op(&db, "claim", &claim(&a, "pane", ""), 1802);
    assert!(v.err().unwrap().1.contains("register again"));
}

#[test]
fn a_person_keeps_a_claim_for_a_day() {
    let db = db();
    let p = register(&db, "person", 0);
    assert_eq!(status(op(&db, "claim", &claim(&p, "cookbook", ""), 0)), 200);
    let list = op(&db, "list", &Ask::default(), 6 * 3600).unwrap();
    let holders = list["holders"].as_array().unwrap();
    assert_eq!(holders.len(), 1);
    assert_eq!(holders[0]["project"], "cookbook");
    assert_eq!(holders[0]["kind"], "person");
    // The id is the holder's handle, so the list never shows it.
    assert!(holders[0].get("id").is_none());
}

#[test]
fn the_table_is_bounded() {
    let db = db();
    for _ in 0..pane_cloudflare::claims::rules::MAX_HOLDERS {
        register(&db, "agent", 0);
    }
    let ask = Ask {
        kind: "tool".into(),
        label: "loop".into(),
        ..Ask::default()
    };
    assert_eq!(status(op(&db, "register", &ask, 1)), 429);
    // Once they lapse there is room again.
    assert_eq!(status(op(&db, "register", &ask, 1801)), 200);
}

#[test]
fn unknown_ops_are_refused() {
    let db = db();
    assert_eq!(status(op(&db, "drop", &Ask::default(), 0)), 404);
}
