//! Runs statements in an in-memory SQLite database, as D1 would.

use rusqlite::types::Value as Sql;
use rusqlite::{Connection, params_from_iter};

use crate::{Scope, Select, Statement, Tenant, Value, Write, WriteBatch, migration};

use super::tables::{FEEDBACK, NOTES};

pub fn db() -> Connection {
    let db = Connection::open_in_memory().unwrap();
    db.execute_batch(&migration(&[&FEEDBACK, &NOTES]).unwrap())
        .unwrap();
    db
}

pub fn scope(tenant: &str) -> Scope {
    Scope::new(Tenant::new(tenant).unwrap())
}

fn params(statement: &Statement) -> Vec<Sql> {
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

pub fn run(db: &Connection, statement: &Statement) -> usize {
    db.execute(statement.sql(), params_from_iter(params(statement)))
        .unwrap()
}

/// Every row as text, columns joined with `|`.
pub fn rows(db: &Connection, scope: &Scope, query: &Select) -> Vec<String> {
    let statement = scope.select(query).unwrap();
    let mut prepared = db.prepare(statement.sql()).unwrap();
    let n = prepared.column_count();
    prepared
        .query_map(params_from_iter(params(&statement)), |row| {
            Ok((0..n)
                .map(|i| match row.get::<_, Sql>(i).unwrap() {
                    Sql::Text(t) => t,
                    Sql::Integer(n) => n.to_string(),
                    Sql::Real(n) => n.to_string(),
                    Sql::Null => "NULL".to_owned(),
                    Sql::Blob(_) => "BLOB".to_owned(),
                })
                .collect::<Vec<_>>()
                .join("|"))
        })
        .unwrap()
        .map(Result::unwrap)
        .collect()
}

/// Runs a write batch as one transaction, as D1 runs a batch.
pub fn write(
    db: &mut Connection,
    scope: &Scope,
    day: u64,
    budget: u64,
    writes: &[Write],
) -> Result<(), crate::Error> {
    let batch = WriteBatch::new(scope, day, budget, writes)?;
    let tx = db.transaction().unwrap();
    for statement in &batch.statements {
        if let Err(e) = tx.execute(statement.sql(), params_from_iter(params(statement))) {
            return Err(crate::budget::refused(
                scope.tenant(),
                budget,
                &e.to_string(),
            ));
        }
    }
    tx.commit().unwrap();
    Ok(())
}

/// The rows of any statement, as text.
pub fn rows_raw(db: &Connection, statement: &Statement) -> Vec<String> {
    let mut prepared = db.prepare(statement.sql()).unwrap();
    prepared
        .query_map(params_from_iter(params(statement)), |row| {
            row.get::<_, i64>(0)
        })
        .unwrap()
        .map(|n| n.unwrap().to_string())
        .collect()
}
