//! Which layouts of the original's database the import handles.
//!
//! The original numbered its database layout and brought an older one
//! up to date, a step at a time, when it opened the file. The import
//! does the same steps on the way into SQLite.
//!
//! To add a later layout: raise [`NEWEST`], add the layout's new
//! columns to `columns.rs`, and add its step to `upgrade/mod.rs` under
//! `if before < N`. `issues/import-layouts-14-to-18.md` has the list
//! for release 5.12.8.

use crate::error::Error;

/// The oldest layout the import handles.
pub const OLDEST: i64 = 2;
/// The newest layout the import handles: the one v5.8.30 wrote.
pub const NEWEST: i64 = 13;

/// What a database says about its layout.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stated {
    /// It has no table for the layout number.
    NoTable,
    /// The table is there and holds no number.
    NoNumber,
    /// The number.
    Layout(i64),
}

/// The layout to import from, or why the database is refused.
///
/// # Errors
///
/// Fails when the layout is missing, older than [`OLDEST`] or newer
/// than [`NEWEST`].
pub fn check(stated: Stated) -> Result<i64, Error> {
    match stated {
        Stated::NoTable | Stated::NoNumber => Err(Error::NoLayout),
        Stated::Layout(found) if found < OLDEST => Err(Error::TooOld { found }),
        Stated::Layout(found) if found > NEWEST => Err(Error::Newer { found }),
        Stated::Layout(found) => Ok(found),
    }
}
