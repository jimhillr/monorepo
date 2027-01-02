//! Importing a product file into the catalog.
//!
//! A product file holds one or more campaigns' products. Importing one
//! adds them to the catalog and leaves customers, orders and stock
//! counts alone. The user first chooses whether catalog numbers are kept
//! with a dash ("123-456") or without, and the whole product list and
//! every saved order line are brought to that spelling.
//!
//! Ported from `Cmd_Import_Click` in `Av4_Utilities.frm`. The file
//! itself is read by `av4_import::product_file`.

use rusqlite::{Connection, params};

use super::{Product, add, baseline, catalog_number, get};
use crate::campaign::{self, Campaign};
use crate::db::Result;
use crate::money::Money;

/// How catalog numbers are kept, chosen before an import.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dash {
    /// With a dash in the middle of six characters.
    Keep,
    /// With no dash.
    Remove,
}

impl Dash {
    /// A catalog number in this spelling.
    #[must_use]
    pub fn spell(self, number: &str) -> String {
        match self {
            Dash::Keep => catalog_number::with_dash(number),
            Dash::Remove => catalog_number::without_dash(number),
        }
    }
}

/// One product read from a product file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileProduct {
    /// The product as the file has it. Its campaign is ignored when the
    /// file is from before products had campaigns.
    pub product: Product,
    /// The regular price, when the file has that column. Older files do
    /// not: a product added from one has no regular price, and one
    /// updated from it keeps the regular price it had.
    pub reg_price: Option<Money>,
    /// The notes, when the file has that column (layout 16 on). Like
    /// the regular price, a file without it leaves them as they were.
    pub notes: Option<String>,
    /// The special price, when the file has that column (layout 16 on).
    pub special_price: Option<Money>,
}

/// What an import did.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Counts {
    /// Products read from the file and brought in.
    pub processed: usize,
    /// Products new to their campaign's catalog.
    pub added: usize,
    /// Products already there, updated.
    pub updated: usize,
}

/// Why an import was not started.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum Refused {
    /// The year typed for a file from before products had campaigns is
    /// not from 2000 to 2099.
    #[error("Invalid Campaign Year, Import Cancelled.")]
    Year,
    /// The campaign number typed for such a file is not from 1 to 30.
    #[error("Invalid Campaign Number, Import Cancelled.")]
    Number,
}

/// Checks the campaign typed for a file from before products had
/// campaigns: a year from 2000 to 2099 and a campaign from 1 to 30.
///
/// # Errors
///
/// [`Refused`] with the old program's message when either is out of
/// range.
pub fn assigned_campaign(year: i64, number: i64) -> std::result::Result<Campaign, Refused> {
    let year = u16::try_from(year)
        .ok()
        .filter(|year| (2000..=2099).contains(year))
        .ok_or(Refused::Year)?;
    let number = u16::try_from(number)
        .ok()
        .filter(|number| (campaign::FIRST..=campaign::LAST).contains(number))
        .ok_or(Refused::Number)?;
    Ok(Campaign { year, number })
}

/// Brings the product list and every saved order line to one spelling
/// of catalog numbers. When two products of a campaign come to the same
/// number, the one already spelled that way stays and the other goes. A
/// product whose number is respelled loses its regular price.
///
/// # Errors
///
/// Fails when the database cannot be written.
pub fn respell(db: &Connection, dash: Dash) -> Result<()> {
    let products: Vec<(i64, i64, String)> = {
        let mut statement = db.prepare(
            "SELECT campaign_year, campaign_number, catalog_number FROM products
             ORDER BY campaign_year, campaign_number, catalog_number COLLATE NOCASE",
        )?;
        statement
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))?
            .collect::<rusqlite::Result<_>>()?
    };
    for (year, number, old) in products {
        let new = dash.spell(&old);
        if old.trim_matches(' ').eq_ignore_ascii_case(&new) {
            continue;
        }
        let taken: bool = db.query_row(
            "SELECT EXISTS (SELECT 1 FROM products WHERE campaign_year = ?1
               AND campaign_number = ?2 AND catalog_number = ?3 COLLATE NOCASE)",
            params![year, number, new],
            |row| row.get(0),
        )?;
        if taken {
            db.execute(
                "DELETE FROM products WHERE campaign_year = ?1 AND campaign_number = ?2
                   AND catalog_number = ?3",
                params![year, number, old],
            )?;
        } else {
            db.execute(
                "UPDATE products SET catalog_number = ?1, reg_price = 0, baseline_update = ''
                 WHERE campaign_year = ?2 AND campaign_number = ?3 AND catalog_number = ?4",
                params![new, year, number, old],
            )?;
        }
    }
    let lines: Vec<(i64, String)> = {
        let mut statement =
            db.prepare("SELECT rowid, catalog_number FROM orders WHERE internal_flag = 'DETAIL'")?;
        statement
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
            .collect::<rusqlite::Result<_>>()?
    };
    for (rowid, old) in lines {
        let new = dash.spell(&old);
        if !old.eq_ignore_ascii_case(&new) {
            db.execute(
                "UPDATE orders SET catalog_number = ?1 WHERE rowid = ?2",
                params![new, rowid],
            )?;
        }
    }
    Ok(())
}

/// Imports the products of a product file.
///
/// The catalog is first brought to the chosen spelling ([`respell`]).
/// Each product goes into its own campaign's catalog, or into `assign`
/// when the file is from before products had campaigns; the file's
/// baseline products (year or campaign 0) are left out. A product new to
/// its catalog is added as the file has it. One already there takes the
/// file's values and keeps its stock on hand. Last, the baseline catalog
/// is brought up to date ([`baseline::update_from_campaigns`]).
///
/// # Errors
///
/// Fails when the database cannot be written. Run it inside a
/// transaction so a failure leaves the catalog as it was.
pub fn import(
    db: &Connection,
    file: &[FileProduct],
    dash: Dash,
    assign: Option<Campaign>,
) -> Result<Counts> {
    respell(db, dash)?;
    let mut counts = Counts::default();
    for row in file {
        let campaign = match assign {
            Some(campaign) => campaign,
            None if row.product.campaign.year == 0 || row.product.campaign.number == 0 => continue,
            None => row.product.campaign,
        };
        counts.processed += 1;
        let number = dash.spell(&row.product.catalog_number);
        let existing = get(db, campaign, &number)?;
        let product = Product {
            campaign,
            catalog_number: number,
            quantity_on_hand: existing
                .as_ref()
                .map_or(row.product.quantity_on_hand, |old| old.quantity_on_hand),
            reg_price: row
                .reg_price
                .or(existing.as_ref().map(|old| old.reg_price))
                .unwrap_or(Money::ZERO),
            ..row.product.clone()
        };
        if existing.is_some() {
            update(db, &product)?;
            counts.updated += 1;
        } else {
            add(db, &product, "Y")?;
            counts.added += 1;
        }
        keep_notes(db, &product, row)?;
    }
    baseline::update_from_campaigns(db)?;
    Ok(counts)
}

/// Writes the two columns layout 16 added, for a file that has them.
fn keep_notes(db: &Connection, product: &Product, row: &FileProduct) -> Result<()> {
    if row.notes.is_none() && row.special_price.is_none() {
        return Ok(());
    }
    db.execute(
        "UPDATE products
         SET notes = COALESCE(?1, notes), special_price = COALESCE(?2, special_price)
         WHERE campaign_year = ?3 AND campaign_number = ?4
           AND catalog_number = ?5 COLLATE NOCASE",
        params![
            row.notes,
            row.special_price.map(Money::raw),
            product.campaign.year,
            product.campaign.number,
            product.catalog_number,
        ],
    )?;
    Ok(())
}

/// Overwrites a product already in its catalog and marks it for the
/// baseline update.
fn update(db: &Connection, product: &Product) -> Result<()> {
    db.execute(
        "UPDATE products
         SET catalog_number = ?1, page = ?2, description = ?3, shade_color_fragrance = ?4,
             size = ?5, tax1 = ?6, tax2 = ?7, last_price = ?8, reg_price = ?9,
             earnings_flag = ?10, delete_flag = 0, baseline_update = 'Y'
         WHERE campaign_year = ?11 AND campaign_number = ?12
           AND catalog_number = ?1 COLLATE NOCASE",
        params![
            product.catalog_number,
            product.page,
            product.description,
            product.shade,
            product.size,
            product.tax1,
            product.tax2,
            product.last_price.raw(),
            product.reg_price.raw(),
            product.earnings_flag,
            product.campaign.year,
            product.campaign.number,
        ],
    )?;
    Ok(())
}
