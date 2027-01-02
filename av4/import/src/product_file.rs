//! Reads a product file: one or more campaigns' products, as SierraSoft
//! sent them out.
//!
//! A product file (`.AV4PD`) is a database in the original's own format
//! with a `Products` table, or a `.ZIP` holding that one file. Ported
//! from `Cmd_Import_Click` in `Av4_Utilities.frm`, v5.8.30;
//! `docs/legacy/products.md` walks through it. What the import then does
//! with the products is `av4_core::products::import`.

use std::path::Path;

use av4_core::Money;
use av4_core::campaign::Campaign;
use av4_core::products::Product;
use av4_core::products::import::{Counts, Dash, FileProduct, import};
use rusqlite::Connection;

use crate::table::Table;
use crate::upgrade::conform::coerce;
use crate::value::Value;
use crate::{columns, jet, zip};

/// What the original said before it unpacked a ZIP.
pub const ZIP_MESSAGE: &str = "This file appears to be a ZIP file.\n\nAV4 will attempt to UNZIP \
    this file.";
/// What it said when that failed, before it went on with the file as it
/// was.
pub const NOT_UNZIPPED_MESSAGE: &str = "Error attempting to UNZIP the product database zip \
    file. Will attempt to process as an UNZIPPED file.";

/// Why a product file was not imported. Most are the original's words.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// There is no such file.
    #[error("Database not Found.")]
    NotFound,
    /// The file could not be read from disk.
    #[error("the file could not be read: {0}")]
    Io(#[source] std::io::Error),
    /// A ZIP with more than one file in it.
    #[error("This file contains more than 1 zipped file.  Action Cancelled.")]
    MoreThanOneFile,
    /// Not a database, zipped or not.
    #[error("This is not a valid database.")]
    NotADatabase,
    /// A database that is damaged, or in a file format the port cannot
    /// read.
    #[error(transparent)]
    File(jet::Error),
    /// A database with no Products table.
    #[error("The Products table is missing.")]
    NoProducts,
    /// A Products table without a column the import needs.
    #[error("Can Not import from an Old Version of an AV4 database.")]
    OldVersion,
    /// A column holds a value of a kind it should not.
    #[error("the {column} column of the Products table holds something that does not belong there")]
    Column {
        /// The column, by its name in the original.
        column: &'static str,
    },
    /// The file is from before products had a campaign, and none was
    /// given for it.
    #[error("Enter Campaign Year to assign to this import.")]
    NeedsCampaign,
    /// The catalog could not be written. It is as it was.
    #[error(transparent)]
    Database(#[from] av4_core::db::Error),
}

/// A product file, read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProductFile {
    /// Its products, in the file's order.
    pub products: Vec<FileProduct>,
    /// Whether its products say which campaign they belong to. When not,
    /// the person is asked for a year and a campaign.
    pub has_campaigns: bool,
    /// It is named as a ZIP but could not be unpacked, and was read as
    /// it is ([`NOT_UNZIPPED_MESSAGE`]).
    pub not_unzipped: bool,
}

/// Whether the original took a file for a ZIP: by its name alone.
#[must_use]
pub fn is_zip_name(path: &Path) -> bool {
    path.to_string_lossy().to_uppercase().contains(".ZIP")
}

/// Reads a product file from disk. The file is only ever read, and a
/// ZIP is unpacked in memory.
///
/// # Errors
///
/// Fails when the file is not there or is not a product file.
pub fn open(path: &Path) -> Result<ProductFile, Error> {
    #[expect(
        clippy::disallowed_methods,
        reason = "reading the product file the person chose is what the import is"
    )]
    let bytes = std::fs::read(path).map_err(|error| match error.kind() {
        std::io::ErrorKind::NotFound => Error::NotFound,
        _ => Error::Io(error),
    })?;
    read(path, bytes)
}

/// Reads the bytes of a product file. The name says whether it is a
/// ZIP.
///
/// # Errors
///
/// As [`open`].
pub fn read(name: &Path, bytes: Vec<u8>) -> Result<ProductFile, Error> {
    let mut not_unzipped = false;
    let bytes = if is_zip_name(name) {
        match zip::only_member(&bytes) {
            Ok(member) => member,
            Err(zip::Error::MoreThanOne) => return Err(Error::MoreThanOneFile),
            Err(zip::Error::Unreadable) => {
                not_unzipped = true;
                bytes
            }
        }
    } else {
        bytes
    };
    let table = jet::Database::open(bytes)
        .and_then(|database| database.table("Products"))
        .map_err(|error| match error {
            jet::Error::NotADatabase => Error::NotADatabase,
            other => Error::File(other),
        })?
        .ok_or(Error::NoProducts)?;
    let has_campaigns = table.column("Products Campaign Year").is_some();
    if table.column("Products Catalog Number").is_none()
        || has_campaigns && table.column("Products Campaign Number").is_none()
    {
        return Err(Error::OldVersion);
    }
    let products = table
        .rows
        .iter()
        .filter(|row| !table.value(row, "Products Catalog Number").is_null())
        .map(|row| product(&table, row))
        .collect::<Result<_, _>>()?;
    Ok(ProductFile {
        products,
        has_campaigns,
        not_unzipped,
    })
}

/// Imports a product file into the catalog, all or nothing. `campaign`
/// is the one the person typed for a file from before products had
/// campaigns; a file that has them ignores it.
///
/// # Errors
///
/// [`Error::NeedsCampaign`] when the file needs a campaign and none is
/// given; otherwise a database failure.
pub fn import_into(
    db: &mut Connection,
    file: &ProductFile,
    dash: Dash,
    campaign: Option<Campaign>,
) -> Result<Counts, Error> {
    let assign = if file.has_campaigns {
        None
    } else {
        Some(campaign.ok_or(Error::NeedsCampaign)?)
    };
    let transaction = db.transaction().map_err(av4_core::db::Error::from)?;
    let counts = import(&transaction, &file.products, dash, assign)?;
    transaction.commit().map_err(av4_core::db::Error::from)?;
    Ok(counts)
}

/// One row as a product. What is empty or missing becomes `""` or 0, as
/// the original made it at the end of its import.
fn product(table: &Table, row: &[Value]) -> Result<FileProduct, Error> {
    let cell = Cells { table, row };
    Ok(FileProduct {
        product: Product {
            campaign: Campaign {
                year: cell.campaign("Products Campaign Year")?,
                number: cell.campaign("Products Campaign Number")?,
            },
            catalog_number: cell.text("Products Catalog Number")?,
            page: cell.text("Products Page")?,
            description: cell.text("Products Description")?,
            shade: cell.text("Products Shade Color Fragrance")?,
            size: cell.text("Products Size")?,
            tax1: cell.whole("Products Tax1")? != 0,
            tax2: cell.whole("Products Tax2")? != 0,
            quantity_on_hand: cell.whole("Products Quanity On Hand")?,
            last_price: cell.money("Products Last Price")?,
            reg_price: Money::ZERO,
            earnings_flag: cell.text("Products Earnings Flag")?,
        },
        reg_price: cell.when_there("Products Reg Price", Cells::money)?,
        notes: cell.when_there("Products Notes", Cells::text)?,
        special_price: cell.when_there("Products Special Price", Cells::money)?,
    })
}

/// The cells of one row, by column name.
struct Cells<'file> {
    table: &'file Table,
    row: &'file [Value],
}

impl Cells<'_> {
    /// A cell as the kind the catalog keeps its column in.
    fn get(&self, column: &'static str) -> Result<Value, Error> {
        let kind = columns::table("Products")
            .and_then(|map| map.columns.iter().find(|(name, _, _)| *name == column))
            .map(|(_, _, kind)| *kind)
            .ok_or(Error::Column { column })?;
        coerce(self.table.value(self.row, column), kind).ok_or(Error::Column { column })
    }

    fn text(&self, column: &'static str) -> Result<String, Error> {
        Ok(self.get(column)?.text().to_owned())
    }

    fn whole(&self, column: &'static str) -> Result<i64, Error> {
        Ok(self.get(column)?.as_int().unwrap_or(0))
    }

    fn money(&self, column: &'static str) -> Result<Money, Error> {
        Ok(Money::from_raw(self.get(column)?.as_money().unwrap_or(0)))
    }

    /// A campaign's year or number.
    fn campaign(&self, column: &'static str) -> Result<u16, Error> {
        u16::try_from(self.whole(column)?).map_err(|_| Error::Column { column })
    }

    /// A value only when the file has its column.
    fn when_there<T>(
        &self,
        column: &'static str,
        read: fn(&Self, &'static str) -> Result<T, Error>,
    ) -> Result<Option<T>, Error> {
        self.table
            .column(column)
            .map(|_| read(self, column))
            .transpose()
    }
}
