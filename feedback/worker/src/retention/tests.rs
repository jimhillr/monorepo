//! The sweep's rules, run against `SQLite` as D1 would run them.

use product_db::{Insert, Statement, Value};
use rusqlite::types::Value as Sql;
use rusqlite::{Connection, params_from_iter};

use super::*;

/// 2030-12-22T00:00:00Z.
const NOW: i64 = 1_924_128_000_000;

/// Bear Down's: 90 days for what was sent before 2026-12-28.
const OLDER: OlderPromise = OlderPromise {
    days: 90,
    until_ms: 1_798_416_000_000,
};

fn bound(statement: &Statement) -> Vec<Sql> {
    statement
        .values()
        .iter()
        .map(|v| match v {
            Value::Text(t) => Sql::Text(t.clone()),
            Value::Int(n) => Sql::Integer(*n),
            Value::Real(n) => Sql::Real(*n),
            Value::Null => Sql::Null,
        })
        .collect()
}

fn execute(db: &Connection, statement: &Statement) -> usize {
    db.execute(statement.sql(), params_from_iter(bound(statement)))
        .unwrap()
}

fn database() -> Connection {
    let db = Connection::open_in_memory().unwrap();
    db.execute_batch(&crate::migration().unwrap()).unwrap();
    db
}

/// Keeps `count` notes, sent a second apart from `from`.
fn keep(db: &Connection, from: i64, count: i64) {
    for i in 0..count {
        let sent = from + i * 1000;
        let row = Insert::row(&FEEDBACK)
            .value("id", format!("{sent}"))
            .value("build", "abc1234")
            .value("page", "/")
            .value("topic", "other")
            .value("created_at", sent);
        execute(db, &Statement::insert(&row).unwrap());
    }
}

/// One step of the sweep, as `sweep_feedback` runs it: how many rows it
/// deleted, or `None` when nothing is old enough.
fn step(db: &Connection, now: i64, older: Option<OlderPromise>) -> Option<usize> {
    let find = Statement::select(&expired(now, older)).unwrap();
    let mut rows = db.prepare(find.sql()).unwrap();
    let created_at = rows
        .query_map(params_from_iter(bound(&find)), |r| r.get(0))
        .unwrap()
        .map(Result::unwrap)
        .last()?;
    let delete = Statement::delete(&delete_through(SentAt { created_at })).unwrap();
    Some(execute(db, &delete))
}

fn left(db: &Connection) -> i64 {
    db.query_row("SELECT COUNT(*) FROM feedback", [], |r| r.get(0))
        .unwrap()
}

#[test]
fn feedback_is_deleted_after_2_years_and_not_before() {
    // With an older promise long past, and with none, the rule is the same.
    for older in [None, Some(OLDER)] {
        let db = database();
        let limit = NOW - 730 * DAY_MS;
        keep(&db, limit - 2000, 2);
        // Sent exactly 2 years ago, and a moment ago: both stay.
        keep(&db, limit, 1);
        keep(&db, NOW, 1);
        assert_eq!(step(&db, NOW, older), Some(2));
        assert_eq!(step(&db, NOW, older), None);
        assert_eq!(left(&db), 2);
        // The next day's sweep takes the one that has turned 2 years old.
        assert_eq!(step(&db, NOW + DAY_MS, older), Some(1));
        assert_eq!(left(&db), 1);
    }
}

#[test]
fn an_older_promise_stands_for_what_was_sent_under_it() {
    let until = OLDER.until_ms;
    let db = database();
    keep(&db, until - 1000, 2);
    let old_gone = until + 90 * DAY_MS;
    assert_eq!(step(&db, old_gone - 1000, Some(OLDER)), None);
    assert_eq!(step(&db, old_gone, Some(OLDER)), Some(1));
    let new_gone = until + 730 * DAY_MS;
    assert_eq!(step(&db, new_gone, Some(OLDER)), None);
    assert_eq!(step(&db, new_gone + 1, Some(OLDER)), Some(1));
    // Without one, the same feedback stays its 2 years.
    keep(&db, until - 1000, 1);
    assert_eq!(step(&db, old_gone, None), None);
}

#[test]
fn a_sweep_goes_a_page_at_a_time_and_finishes() {
    let db = database();
    let page = i64::from(PAGE);
    keep(&db, NOW - 1000 * DAY_MS, page * 2 + 5);
    let page = usize::try_from(PAGE).unwrap();
    assert_eq!(step(&db, NOW, None), Some(page));
    assert_eq!(step(&db, NOW, None), Some(page));
    assert_eq!(step(&db, NOW, None), Some(5));
    assert_eq!(step(&db, NOW, None), None);
}

/// The sweep finds old feedback by its index, never by reading the table.
#[test]
fn a_sweep_reads_only_old_feedback() {
    let db = database();
    for statement in [
        Statement::select(&expired(NOW, None)).unwrap(),
        Statement::delete(&delete_through(SentAt { created_at: 1 })).unwrap(),
    ] {
        let plan: String = db
            .query_row(
                &format!("EXPLAIN QUERY PLAN {}", statement.sql()),
                params_from_iter(bound(&statement)),
                |r| r.get(3),
            )
            .unwrap();
        assert!(plan.contains("feedback_by_time"), "{plan}");
    }
}
