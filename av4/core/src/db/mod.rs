//! The database: one SQLite file per representative, in place of the old
//! Microsoft Jet file (`.AV4DB`).
//!
//! `schema.sql` is the layout and `defaults.sql` is what a new file
//! starts with. Both follow `Av4_Load.bas` and `cOption.cls` of v5.8.30.
//! `layout_18.sql` and `translations.sql` add what release 5.12.8 has
//! on top, read from that program because it has no source
//! (docs/legacy/layout-18.md).

use rusqlite::Connection;

use crate::campaign;

/// The layout this code reads and writes: 18, the layout of release
/// 5.12.8, the newest the old program had. The v5.8.30 source stops at 13.
pub const LAYOUT_VERSION: i64 = 18;

const SCHEMA: &str = include_str!("schema.sql");
const DEFAULTS: &str = include_str!("defaults.sql");
const LAYOUT_18: &str = include_str!("layout_18.sql");
const TRANSLATIONS: &str = include_str!("translations.sql");

/// What can go wrong with the database.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// SQLite refused something.
    #[error("the database could not be read or written: {0}")]
    Sqlite(#[from] rusqlite::Error),
    /// The file was made by a newer version of the app.
    #[error("this database has layout {found}, and this version of AV4 reads layout {expected}")]
    Layout {
        /// The layout the file says it has.
        found: i64,
        /// The layout this code reads.
        expected: i64,
    },
}

/// A result from the database.
pub type Result<T> = std::result::Result<T, Error>;

/// Makes every table in an empty database and fills in the starting
/// options, the two starting earnings types and the year's campaigns.
///
/// # Errors
///
/// Fails when the database already has the tables or cannot be written.
pub fn create(db: &mut Connection, current_year: u16) -> Result<()> {
    let tx = db.transaction()?;
    tx.execute_batch(SCHEMA)?;
    tx.execute_batch(&DEFAULTS.replace("?1", &current_year.to_string()))?;
    tx.execute_batch(LAYOUT_18)?;
    tx.execute_batch(TRANSLATIONS)?;
    tx.execute("UPDATE database_version SET version = ?1", [LAYOUT_VERSION])?;
    tx.commit()?;
    ensure_year(db, current_year)
}

/// Gives a year its thirty campaign totals rows, once. The old program
/// did this whenever a database was opened or the year was changed
/// (`Gs_Create_New_Year`).
///
/// # Errors
///
/// Fails when the database cannot be written.
pub fn ensure_year(db: &mut Connection, year: u16) -> Result<()> {
    let tx = db.transaction()?;
    let existing: i64 = tx.query_row(
        "SELECT COUNT(*) FROM totals WHERE campaign_year = ?1",
        [year],
        |row| row.get(0),
    )?;
    if existing == 0 {
        for number in campaign::FIRST..=campaign::LAST {
            tx.execute(
                "INSERT INTO totals (campaign_year, campaign_number, due) VALUES (?1, ?2, 0)",
                [year, number],
            )?;
        }
    }
    tx.commit()?;
    Ok(())
}

/// The layout number the database says it has.
///
/// # Errors
///
/// Fails when the database cannot be read.
pub fn layout_version(db: &Connection) -> Result<i64> {
    Ok(db.query_row("SELECT version FROM database_version", [], |row| row.get(0))?)
}

/// Checks that this code can use the database.
///
/// # Errors
///
/// Fails with [`Error::Layout`] when the file has another layout.
pub fn check_layout(db: &Connection) -> Result<()> {
    let found = layout_version(db)?;
    if found == LAYOUT_VERSION {
        Ok(())
    } else {
        Err(Error::Layout {
            found,
            expected: LAYOUT_VERSION,
        })
    }
}

/// The campaign the representative is working in, from Options.
///
/// # Errors
///
/// Fails when the database cannot be read.
pub fn current_campaign(db: &Connection) -> Result<campaign::Campaign> {
    Ok(db.query_row(
        "SELECT current_campaign_year, current_campaign_number FROM options",
        [],
        |row| {
            Ok(campaign::Campaign {
                year: row.get(0)?,
                number: row.get(1)?,
            })
        },
    )?)
}

/// Moves the current campaign one on (`forward`) or one back, and saves
/// it. Returns `false`, changing nothing, at campaign 30 or campaign 1.
///
/// # Errors
///
/// Fails when the database cannot be read or written.
pub fn step_campaign(db: &Connection, forward: bool) -> Result<bool> {
    let current = current_campaign(db)?;
    let Some(next) = (if forward {
        current.next()
    } else {
        current.previous()
    }) else {
        return Ok(false);
    };
    db.execute(
        "UPDATE options SET current_campaign_number = ?1",
        [next.number],
    )?;
    Ok(true)
}
