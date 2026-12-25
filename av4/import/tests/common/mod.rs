//! Shared by the test files: made-up databases in the original's file
//! format. Nothing here comes from a real database.
#![allow(
    dead_code,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::missing_panics_doc,
    clippy::cast_possible_truncation
)]

pub mod jet_file;
pub mod made_up;
pub mod rows;

use av4_import::{Answers, Error, Report};
use rusqlite::Connection;

/// Imports a made-up database into a new SQLite database in memory.
pub fn import(database: &made_up::MadeUp) -> (Connection, Report) {
    import_with(database, &Answers::default())
}

/// The same, with answers to what the original asked.
pub fn import_with(database: &made_up::MadeUp, answers: &Answers) -> (Connection, Report) {
    let mut db = Connection::open_in_memory().unwrap();
    let report = av4_import::import_bytes(database.bytes(), &mut db, answers).unwrap();
    (db, report)
}

/// Tries to import bytes and returns why they were refused, having
/// checked that nothing was left behind.
pub fn refused(bytes: Vec<u8>) -> Error {
    let mut db = Connection::open_in_memory().unwrap();
    let error = av4_import::import_bytes(bytes, &mut db, &Answers::default()).unwrap_err();
    assert_eq!(count(&db, "SELECT COUNT(*) FROM sqlite_master"), 0);
    error
}

/// A whole number from a query.
pub fn count(db: &Connection, sql: &str) -> i64 {
    db.query_row(sql, [], |row| row.get(0)).unwrap()
}

/// Text from a query.
pub fn text(db: &Connection, sql: &str) -> String {
    db.query_row(sql, [], |row| row.get(0)).unwrap()
}
