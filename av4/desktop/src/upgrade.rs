//! Opening a database of the original AV4: what is asked first, where the
//! new database goes, and what the person is told afterwards.
//!
//! The original upgraded an older database in place when it was opened
//! (`Gs_Upgrade_DB` and `Gs_Set_Defaults_Products` in `Av4_Load.bas`).
//! Here the old file is only read, and a new database is made beside it by
//! `av4_import` (docs/legacy/import.md). The questions and notes are the
//! original's words; what is new says so in the text around them.

use std::path::{Path, PathBuf};

use av4_import::{Answers, Legacy, Report, jet, layout};
use rusqlite::Connection;

use crate::files::{self, Error, Result};
use crate::{VERSION, disk};

/// The layout that started keeping a regular price with each product. The
/// original asked about the prices of a database from before it.
const REGULAR_PRICES: i64 = 6;

/// The layout that moved payments out of the orders table.
const PAYMENTS_TABLE: i64 = 13;

/// The status bar while the new database is made.
pub const WORKING_STATUS: &str = "Upgrading database, this may take several minutes...";

/// The title of the question about prices.
pub const PRICES_TITLE: &str = "Update New Regular Product Price";

/// The question about prices, in the original's words and spelling. Its
/// box started on No; the system's box cannot, so the last line says so.
pub const PRICES_QUESTION: &str = "This upgrade has a new feature that stores the Regular Product Price with the products.\r\nThese regular prices will come from 3 places.\r\n\r\n1. Entered when using order entry\r\n2. Updated manually on the products screen\r\n3. Imported via the product import process\r\n\r\nYou have the option of updating the regular price with the current price stored with the products. \r\nOr\r\nYou have the option to set the regular price to ZERO. \r\n\r\nThe regular prices will be updated with acutal prices as the program is used.\r\n\r\nDO YOU WISH TO UPDATE ALL BASELINE PRICES TO ZERO !\r\n\r\nIf you are not sure, answer No. Your prices then stay as they are.";

/// The path of the new database when the person is not asked for one:
/// beside the old one, under its name with the new version added.
/// `Smith.AV4DB` gives `Smith_V6.AV4DB`, and when that is taken
/// `Smith_V6_2.AV4DB`, and so on.
#[must_use]
pub fn new_path(old: &Path) -> PathBuf {
    let name = old
        .file_stem()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    let version = VERSION.split('.').next().unwrap_or(VERSION);
    let plain = format!("{name}_V{version}");
    let mut names = (1_u32..).map(|number| {
        let name = match number {
            1 => format!("{plain}.{}", files::EXTENSION),
            _ => format!("{plain}_{number}.{}", files::EXTENSION),
        };
        old.with_file_name(name)
    });
    names
        .find(|path| !disk::exists(path))
        .unwrap_or_else(|| old.with_extension(files::EXTENSION))
}

/// What is asked before anything is written. The first sentences are the
/// original's.
#[must_use]
pub fn question(old: &Path, new: &Path) -> String {
    format!(
        "Your Database {} requires upgrading to utilize the new features.  This may take several minutes.\r\n\r\nYour old database will not be changed. Your customers, orders, payments and products will be copied into a new database:\r\n\r\n{}",
        old.display(),
        new.display()
    )
}

/// A database of the original, read into memory and found to be one that
/// can be brought over.
#[derive(Debug)]
pub struct OldDatabase {
    legacy: Legacy,
    layout: i64,
}

impl OldDatabase {
    /// Reads the file. Nothing is written.
    ///
    /// # Errors
    ///
    /// Fails with what to tell the user when the file cannot be read or is
    /// one the import refuses. No message holds customer data.
    pub fn read(path: &Path) -> Result<OldDatabase> {
        let database =
            jet::Database::open(disk::read_database(path)?).map_err(av4_import::Error::from)?;
        let legacy = Legacy::read(&database).map_err(av4_import::Error::from)?;
        let layout = layout::check(legacy.stated)?;
        Ok(OldDatabase { legacy, layout })
    }

    /// Whether the original asked [`PRICES_QUESTION`] of a database this
    /// old.
    #[must_use]
    pub fn asks_about_prices(&self) -> bool {
        self.layout < REGULAR_PRICES
    }

    /// Makes the new database. It is built under a work file's name and
    /// takes its own name only when it is complete, so a stopped import
    /// never leaves something that looks like a database.
    ///
    /// # Errors
    ///
    /// Fails when a file called `new` is there, when the copy does not add
    /// up to the old database, or when it cannot be written. Then there is
    /// no new database.
    pub fn bring_into(self, new: &Path, zero_baseline_prices: bool) -> Result<Report> {
        files::check_name(new)?;
        if disk::exists(new) {
            return Err(Error::AlreadyThere(new.display().to_string()));
        }
        let work = new.with_extension(files::ARCHIVE_EXTENSION);
        if disk::exists(&work) {
            disk::remove(&work)?;
        }
        let answers = Answers {
            zero_baseline_prices,
            ..Answers::default()
        };
        let mut db = Connection::open(&work)?;
        let imported = av4_import::import(self.legacy, &mut db, &answers);
        let closed = db.close().map_err(|(_, error)| error);
        let done = match (imported, closed) {
            (Ok(report), Ok(())) => disk::rename(&work, new)
                .map(|()| report)
                .map_err(Error::from),
            (Err(error), _) => Err(error.into()),
            (_, Err(error)) => Err(error.into()),
        };
        if done.is_err() {
            // The work file is refused by Open and cleared out after a
            // month if it cannot be deleted now.
            let _ = disk::remove(&work);
        }
        done
    }
}

/// What the person is told when the new database is open: where it is, the
/// original's notes, and the counts.
#[must_use]
pub fn report_message(report: &Report, old: &Path, new: &Path) -> String {
    let mut text = format!(
        "Upgrade Complete.\r\n\r\n{} has been created and is now open.\r\n\r\nYour old database was not changed:\r\n{}\r\n",
        new.display(),
        old.display()
    );
    for note in &report.notes {
        text.push_str(&format!("\r\n{note}\r\n"));
    }
    let rows: Vec<String> = report
        .tables
        .iter()
        .filter(|table| table.read > 0 || table.written > 0)
        .map(|table| {
            let count = format!("{} {}", table.table, table.written);
            if table.read == table.written {
                count
            } else {
                format!("{count} ({} in the old database)", table.read)
            }
        })
        .collect();
    text.push_str(&format!("\r\nRows copied: {}.\r\n", rows.join(", ")));
    if report.layout < PAYMENTS_TABLE {
        text.push_str("\r\nYour old database kept payments with the orders. They now have a table of their own.\r\n");
    }
    for (count, what) in [
        (
            report.duplicate_order_rows,
            "Order rows left out because they were in the file twice",
        ),
        (
            report.duplicate_product_rows,
            "Products left out because they were in the file twice",
        ),
        (
            report.payments_renumbered,
            "Payments given a new number because two had the same one",
        ),
    ] {
        if count > 0 {
            text.push_str(&format!("{what}: {count}\r\n"));
        }
    }
    text.push_str(&format!(
        "\r\nChecked against the old database: {} order totals and {} customer balances, all the same.",
        report.orders_checked, report.customers_checked
    ));
    text
}
