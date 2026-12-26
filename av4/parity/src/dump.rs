//! A database file as plain rows, the same shape whichever program
//! wrote it.
//!
//! Release 5.12.8 saves a Microsoft Jet file and version 6 saves
//! SQLite. Both are read here into table name, then rows of
//! `column=value` text, with the original's table and column names
//! turned into the port's (`av4_import::columns`). Two dumps can then
//! be compared row for row.
//!
//! Card columns are left out of both sides: the port keeps them
//! encrypted (AVF-009), so they differ on purpose, and no report should
//! carry them.

use std::collections::BTreeMap;
use std::io;
use std::path::Path;

use av4_import::value::{Value, iso_date};
use av4_import::{columns, jet};
use rusqlite::types::ValueRef;
use rusqlite::{Connection, OpenFlags};

use crate::disk;

/// Every table of a database: its name, then its rows, each row a
/// sorted list of `column=value`, the rows themselves sorted. The order
/// rows sit in a file means nothing, so it is not kept.
pub type Dump = BTreeMap<String, Vec<Vec<String>>>;

/// Why a database could not be dumped.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// The file could not be read.
    #[error("the database copy could not be read: {0}")]
    Disk(#[from] io::Error),
    /// The file is neither kind of database.
    #[error("this file is not a database of either program")]
    NotADatabase,
    /// The original's file could not be read.
    #[error(transparent)]
    Jet(#[from] jet::Error),
    /// The port's file could not be read.
    #[error(transparent)]
    Sqlite(#[from] rusqlite::Error),
}

/// What is written for a value nothing was stored in.
pub const NULL: &str = "(nothing)";
/// What is written for a picture or other value that is not compared.
pub const NOT_COMPARED: &str = "(not compared)";

/// Dumps the database at `path`, whichever program wrote it.
///
/// # Errors
///
/// Fails when the file cannot be read as either kind of database.
pub fn read(path: &Path) -> Result<Dump, Error> {
    let bytes = disk::read(path)?;
    if bytes.starts_with(b"SQLite format 3\0") {
        sqlite(path)
    } else if bytes.get(4..19) == Some(b"Standard Jet DB") {
        original(bytes)
    } else {
        Err(Error::NotADatabase)
    }
}

fn is_card(column: &str) -> bool {
    let plain = column.to_lowercase().replace(' ', "_");
    columns::CARD_COLUMNS
        .iter()
        .any(|card| card.to_lowercase().replace(' ', "_") == plain)
        || plain.starts_with("cc_")
        || plain.contains("_cc_")
        || plain.contains("card")
}

fn sorted(mut rows: Vec<Vec<String>>) -> Vec<Vec<String>> {
    for row in &mut rows {
        row.sort();
    }
    rows.sort();
    rows
}

fn sqlite(path: &Path) -> Result<Dump, Error> {
    let connection = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    let mut names = connection.prepare(
        "SELECT name FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%'",
    )?;
    let names: Vec<String> = names
        .query_map([], |row| row.get(0))?
        .collect::<Result<_, _>>()?;
    let mut dump = Dump::new();
    for name in names {
        let mut statement =
            connection.prepare(&format!("SELECT * FROM \"{}\"", name.replace('"', "\"\"")))?;
        let headings: Vec<String> = statement.column_names().map(str::to_owned).collect();
        let mut rows = statement.query([])?;
        let mut table = Vec::new();
        while let Some(row) = rows.next()? {
            let mut fields = Vec::new();
            for (at, heading) in headings.iter().enumerate() {
                if is_card(heading) {
                    continue;
                }
                let value = match row.get_ref(at)? {
                    ValueRef::Null => NULL.to_owned(),
                    ValueRef::Integer(number) => number.to_string(),
                    ValueRef::Real(number) => number.to_string(),
                    ValueRef::Text(text) => String::from_utf8_lossy(text).into_owned(),
                    ValueRef::Blob(_) => NOT_COMPARED.to_owned(),
                };
                fields.push(format!("{heading}={value}"));
            }
            table.push(fields);
        }
        dump.insert(name, sorted(table));
    }
    Ok(dump)
}

fn original(bytes: Vec<u8>) -> Result<Dump, Error> {
    let database = jet::Database::open(bytes)?;
    let names: Vec<String> = database.table_names().map(str::to_owned).collect();
    let mut dump = Dump::new();
    for legacy in names {
        let Some(table) = database.table(&legacy)? else {
            continue;
        };
        let map = columns::table(&legacy);
        let name = map.map_or_else(|| legacy.to_lowercase(), |map| map.sqlite.to_owned());
        let rows = table
            .rows
            .iter()
            .map(|row| {
                table
                    .columns
                    .iter()
                    .zip(row)
                    .filter(|(column, _)| !is_card(&column.name))
                    .map(|(column, value)| {
                        let heading = map
                            .and_then(|map| {
                                map.columns
                                    .iter()
                                    .find(|(old, _, _)| old.eq_ignore_ascii_case(&column.name))
                            })
                            .map_or_else(|| column.name.clone(), |(_, new, _)| (*new).to_owned());
                        format!("{heading}={}", plain(value))
                    })
                    .collect()
            })
            .collect();
        dump.insert(name, sorted(rows));
    }
    Ok(dump)
}

/// A value of the original as the port stores it: money in whole
/// ten-thousandths, a date as ISO text.
fn plain(value: &Value) -> String {
    match value {
        Value::Null => NULL.to_owned(),
        Value::Int(number) | Value::Money(number) => number.to_string(),
        Value::Real(number) => number.to_string(),
        Value::Date(days) => iso_date(*days).unwrap_or_else(|| NULL.to_owned()),
        Value::Text(text) => text.clone(),
        Value::Other => NOT_COMPARED.to_owned(),
    }
}
