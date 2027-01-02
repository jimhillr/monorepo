//! Brings a database of the original AV4 into the new one.
//!
//! The original kept its data in a Microsoft Jet 4 file (`.AV4DB`).
//! This crate reads that file itself ([`jet`]), does the steps the
//! original did to bring an older layout up to date ([`layout`]), and
//! writes the result into the SQLite database `av4_core` makes. The
//! old file is only ever read.
//!
//! Card details are counted and left out until the new database can
//! keep them encrypted (`issues/card-details-encrypted.md`).
//!
//! `docs/legacy/import.md` says what the import does and where it
//! differs from the original's upgrade, on purpose.

pub mod check;
pub mod columns;
pub mod error;
pub mod jet;
pub mod layout;
pub mod legacy;
pub mod product_file;
pub mod report;
pub mod table;
mod upgrade;
pub mod value;
mod write;
mod zip;

use std::path::Path;

use rusqlite::Connection;

pub use error::Error;
pub use legacy::Legacy;
pub use report::{Note, Report, TableCount};

/// The order print choices that layouts before 4 kept in a settings
/// file beside the program, not in the database. The import cannot
/// see that file, so these start as the original's own defaults.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PrintOptions {
    /// Show the customer number.
    pub customer_number: bool,
    /// Show the reporting area.
    pub reporting_area: bool,
    /// Use the second address.
    pub second_address: bool,
    /// Show the brochure count.
    pub brochure_count: bool,
    /// The top margin, as the original wrote it.
    pub top_margin: String,
    /// The bottom margin, as the original wrote it.
    pub bottom_margin: String,
}

impl Default for PrintOptions {
    fn default() -> Self {
        Self {
            customer_number: true,
            reporting_area: true,
            second_address: true,
            brochure_count: true,
            top_margin: ".75 Inches".to_owned(),
            bottom_margin: ".75 Inches".to_owned(),
        }
    }
}

/// What the original asked or looked up while it upgraded a database.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Answers {
    /// The answer to "DO YOU WISH TO UPDATE ALL BASELINE PRICES TO
    /// ZERO", asked of a database before layout 6. The original's
    /// default was No.
    pub zero_baseline_prices: bool,
    /// The order print choices for a database before layout 4.
    pub print_options: PrintOptions,
}

/// Imports the original's database file into an empty SQLite database.
/// When it fails, the SQLite database is left empty.
///
/// # Errors
///
/// Fails when the file cannot be read, is not a database this version
/// handles, or its copy does not add up to the original.
pub fn import_file(
    source: &Path,
    destination: &mut Connection,
    answers: &Answers,
) -> Result<Report, Error> {
    #[expect(
        clippy::disallowed_methods,
        reason = "reading the customer's own database file, which they chose, is what an import is"
    )]
    let bytes = std::fs::read(source)?;
    import_bytes(bytes, destination, answers)
}

/// Imports the bytes of the original's database file.
///
/// # Errors
///
/// As [`import_file`].
pub fn import_bytes(
    bytes: Vec<u8>,
    destination: &mut Connection,
    answers: &Answers,
) -> Result<Report, Error> {
    let database = jet::Database::open(bytes)?;
    let legacy = Legacy::read(&database)?;
    import(legacy, destination, answers)
}

/// Imports a database already read into memory.
///
/// # Errors
///
/// As [`import_file`].
pub fn import(
    mut legacy: Legacy,
    destination: &mut Connection,
    answers: &Answers,
) -> Result<Report, Error> {
    let before = layout::check(legacy.stated)?;
    let mut report = Report {
        layout: before,
        ..Report::default()
    };
    let read: Vec<usize> = columns::TABLES
        .iter()
        .map(|map| legacy.table(map.legacy).map_or(0, |table| table.rows.len()))
        .collect();
    let original = check::Totals::of_original(&legacy, before);
    upgrade::run(&mut legacy, before, answers, &mut report)?;
    report.tables = columns::TABLES
        .iter()
        .zip(read)
        .map(|(map, read)| TableCount {
            table: map.legacy,
            read,
            written: legacy.table(map.legacy).map_or(0, |table| table.rows.len()),
        })
        .collect();
    if legacy.customers_with_card_details > 0 {
        report
            .notes
            .push(Note::CardDetailsLeftOut(legacy.customers_with_card_details));
    }
    report.orders_checked = original.orders();
    report.customers_checked = original.customers();
    let year = current_year(&legacy);
    av4_core::db::create(destination, year)?;
    let written = fill(destination, &legacy, &original, year);
    if written.is_err() {
        empty(destination)?;
    }
    written.map(|()| report)
}

/// Writes the tables and checks the totals, all or nothing.
fn fill(
    destination: &mut Connection,
    legacy: &Legacy,
    original: &check::Totals,
    year: u16,
) -> Result<(), Error> {
    let transaction = destination.transaction()?;
    write::all(&transaction, legacy)?;
    check::Totals::of_copy(&transaction)?.same_as(original)?;
    transaction.commit()?;
    // The original gave the current year its campaigns whenever it
    // opened a database.
    av4_core::db::ensure_year(destination, year)?;
    Ok(())
}

/// Takes every table out again, so a failed import leaves nothing.
fn empty(destination: &Connection) -> Result<(), Error> {
    let mut names = destination.prepare("SELECT name FROM sqlite_master WHERE type = 'table'")?;
    let tables: Vec<String> = names
        .query_map([], |row| row.get(0))?
        .collect::<Result<_, _>>()?;
    for table in tables {
        destination.execute(&format!("DROP TABLE \"{table}\""), [])?;
    }
    Ok(())
}

/// The year the database is working in, from its Options. A database
/// with no usable year starts in 2007, the year of the release the
/// port is built on.
fn current_year(legacy: &Legacy) -> u16 {
    legacy
        .table("Options")
        .and_then(|options| {
            let row = options.rows.first()?;
            options.value(row, "Options Current Campaign Year").as_int()
        })
        .and_then(|year| u16::try_from(year).ok())
        .filter(|year| (1900..=9999).contains(year))
        .unwrap_or(2007)
}
