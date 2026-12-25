//! What can stop an import.

use crate::jet;
use crate::layout::{NEWEST, OLDEST};

/// Why a database was not imported. No message holds anything from a
/// row: only table and column names, layout numbers and counts.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// The file could not be opened or read from disk.
    #[error("the file could not be read: {0}")]
    Io(#[from] std::io::Error),
    /// The file is not a database this version can read.
    #[error(transparent)]
    File(#[from] jet::Error),
    /// The database has no layout number, so it is from before layout 2.
    #[error(
        "this database was made by an early version of AV4 and does not say which layout it \
         has. This version of AV4 opens layouts {OLDEST} to {NEWEST}. Open the database once in \
         your old AV4 to bring it up to date, then try again."
    )]
    NoLayout,
    /// The database's layout is older than the import handles.
    #[error(
        "this database has layout {found}. This version of AV4 opens layouts {OLDEST} to \
         {NEWEST}. Open the database once in your old AV4 to bring it up to date, then try again."
    )]
    TooOld {
        /// The layout the file says it has.
        found: i64,
    },
    /// The database was made by a later version (the original's words,
    /// then both numbers).
    #[error(
        "Your current database was created with a later version of AV4. It has layout {found}, \
         and this version of AV4 opens layouts up to {NEWEST}."
    )]
    Newer {
        /// The layout the file says it has.
        found: i64,
    },
    /// A column holds a value of a kind it should not.
    #[error("the {column} column of the {table} table holds something that does not belong there")]
    Column {
        /// The table, by its name in the original.
        table: &'static str,
        /// The column, by its name in the original.
        column: &'static str,
    },
    /// Two rows that must differ have the same key.
    #[error("two rows of the {table} table have the same key")]
    Duplicate {
        /// The table, by its name in SQLite.
        table: &'static str,
    },
    /// The copy does not add up to what the file holds. Nothing was
    /// kept.
    #[error(
        "the import was stopped because the copy did not match the original: {orders} order \
         totals and {customers} customer balances came out different"
    )]
    TotalsDiffer {
        /// How many orders' grand totals differ.
        orders: usize,
        /// How many customers' balances differ.
        customers: usize,
    },
    /// The new database could not be made.
    #[error(transparent)]
    Database(#[from] av4_core::db::Error),
    /// The new database could not be written.
    #[error("the new database could not be written: {0}")]
    Sqlite(#[from] rusqlite::Error),
}
