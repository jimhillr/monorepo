//! Writes the upgraded tables into the new SQLite database.

use rusqlite::types::Value as Sql;
use rusqlite::{Connection, ErrorCode};

use crate::columns::{TABLES, TableMap};
use crate::error::Error;
use crate::legacy::Legacy;
use crate::table::Table;
use crate::value::{Kind, Value, iso_date};

/// Writes every table. A table the original's database had rows for
/// replaces what a new database starts with (the starting options,
/// earnings types and campaign totals).
///
/// # Errors
///
/// Fails when two rows of a table have the same key, or the database
/// cannot be written.
pub fn all(db: &Connection, legacy: &Legacy) -> Result<(), Error> {
    for map in TABLES {
        let Some(table) = legacy.table(map.legacy) else {
            continue;
        };
        if table.rows.is_empty() {
            continue;
        }
        db.execute(&format!("DELETE FROM {}", map.sqlite), [])?;
        one(db, map, table)?;
    }
    Ok(())
}

/// Writes one table's rows.
fn one(db: &Connection, map: &'static TableMap, table: &Table) -> Result<(), Error> {
    let names: Vec<&str> = map.columns.iter().map(|(_, sqlite, _)| *sqlite).collect();
    let marks: Vec<String> = (1..=names.len())
        .map(|number| format!("?{number}"))
        .collect();
    let sql = format!(
        "INSERT INTO {} ({}) VALUES ({})",
        map.sqlite,
        names.join(", "),
        marks.join(", ")
    );
    let mut insert = db.prepare(&sql)?;
    for row in &table.rows {
        let values = map
            .columns
            .iter()
            .zip(row)
            .map(|((_, _, kind), value)| stored(value, *kind));
        insert
            .execute(rusqlite::params_from_iter(values))
            .map_err(|error| match error {
                rusqlite::Error::SqliteFailure(failure, _)
                    if failure.code == ErrorCode::ConstraintViolation =>
                {
                    Error::Duplicate { table: map.sqlite }
                }
                other => Error::Sqlite(other),
            })?;
    }
    Ok(())
}

/// A value as SQLite keeps it. Money is whole ten-thousandths, a date
/// is ISO text, and only a date may be empty.
fn stored(value: &Value, kind: Kind) -> Sql {
    match (value, kind) {
        (Value::Int(number), _) => Sql::Integer(*number),
        (Value::Money(raw), _) => Sql::Integer(*raw),
        (Value::Real(number), _) => Sql::Real(*number),
        (Value::Text(text), _) => Sql::Text(text.clone()),
        (Value::Date(days), _) => iso_date(*days).map_or(Sql::Null, Sql::Text),
        (Value::Null | Value::Other, Kind::Text | Kind::Memo) => Sql::Text(String::new()),
        (Value::Null | Value::Other, Kind::Int | Kind::Money) => Sql::Integer(0),
        (Value::Null | Value::Other, Kind::Real) => Sql::Real(0.0),
        (Value::Null | Value::Other, Kind::Date | Kind::Other) => Sql::Null,
    }
}
