//! The count of new feedback, run against `SQLite` as D1 would run it.

use product_db::{Statement, Value};
use rusqlite::types::Value as Sql;
use rusqlite::{Connection, OptionalExtension, params_from_iter};

use super::*;

const NOW: i64 = 1_798_609_000_000;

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

fn insert(db: &Connection, row: &Insert) {
    let row = Statement::insert(row).unwrap();
    db.execute(row.sql(), params_from_iter(bound(&row)))
        .unwrap();
}

fn number(db: &Connection, query: &Select) -> Option<i64> {
    let query = Statement::select(query).unwrap();
    db.query_row(query.sql(), params_from_iter(bound(&query)), |r| r.get(0))
        .optional()
        .unwrap()
}

fn sent(db: &Connection, at: i64) {
    let row = Insert::row(&FEEDBACK)
        .value("id", format!("{at}"))
        .value("build", "abc1234")
        .value("page", "/")
        .value("topic", "other")
        .value("created_at", at);
    insert(db, &row);
}

fn fresh(db: &Connection) -> Option<i64> {
    let last = number(db, &last_opened()).map(|opened_at| OpenedAt { opened_at });
    number(db, &since(last).count())
}

#[test]
fn opening_the_list_takes_what_is_new_to_none() {
    let db = Connection::open_in_memory().unwrap();
    db.execute_batch(&crate::migration().unwrap()).unwrap();
    db.execute_batch(&migration().unwrap()).unwrap();
    assert_eq!(fresh(&db), Some(0));
    sent(&db, NOW);
    sent(&db, NOW + 1);
    assert_eq!(fresh(&db), Some(2), "all of it, before anyone looked");
    insert(&db, &opened(NOW + 2));
    assert_eq!(fresh(&db), Some(0));
    // What comes in while the list is being read is still new.
    sent(&db, NOW + 2);
    sent(&db, NOW + 9);
    assert_eq!(fresh(&db), Some(2));
    insert(&db, &opened(NOW + 10));
    assert_eq!(fresh(&db), Some(0));
    let rows: i64 = db
        .query_row("SELECT COUNT(*) FROM feedback_seen", [], |r| r.get(0))
        .unwrap();
    assert_eq!(rows, 1);
}

#[test]
fn the_migration_is_committed() {
    assert_eq!(
        migration().unwrap(),
        include_str!("../../migrations/0004_feedback_seen.sql")
    );
}
