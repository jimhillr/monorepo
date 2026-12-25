//! Finding the product for an order line and filling the line in.
//!
//! Ported from the catalog number and description cells of
//! `Grd_Orders_BeforeColUpdate` in `Av4_Order.frm`.

use rusqlite::{Connection, OptionalExtension, params};

use super::{BASELINE, COLUMNS, Product, catalog_number, from_row};
use crate::campaign::Campaign;
use crate::db::Result;
use crate::money::Money;
use crate::order::Item;

/// A product found for an order line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Found {
    /// The product.
    pub product: Product,
    /// It was not in the current campaign's catalog and came from the
    /// baseline catalog.
    pub from_baseline: bool,
    /// How many are in stock, added up over every catalog.
    pub on_hand: i64,
}

/// What an order line remembers about its lookup besides the cells the
/// user sees. The old grid kept these in hidden columns.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LineMarks {
    /// The price came from the baseline catalog.
    pub baseline_price_used: bool,
    /// The price before a lower one from a past campaign was taken.
    pub entered_unit_price: Money,
    /// The page before a lower price changed it to "C#nn-ppp".
    pub entered_page: String,
    /// A lower price from a past campaign was taken.
    pub entered_used_lower_price: bool,
}

/// Looks a typed catalog number up: in the current campaign's catalog,
/// then in the baseline catalog, each time as typed, without dashes and
/// with a dash added. `number` is the cell after
/// [`catalog_number::as_typed`].
///
/// # Errors
///
/// Fails when the database cannot be read.
pub fn by_catalog_number(
    db: &Connection,
    current: Campaign,
    number: &str,
) -> Result<Option<Found>> {
    let spellings = catalog_number::spellings(number);
    let (product, from_baseline) = match in_campaign(db, current, &spellings)? {
        Some(product) => (product, false),
        None => match in_campaign(db, BASELINE, &spellings)? {
            Some(product) => (product, true),
            None => return Ok(None),
        },
    };
    let on_hand = db.query_row(
        "SELECT COALESCE(SUM(quantity_on_hand), 0) FROM products
         WHERE catalog_number COLLATE NOCASE IN (?1, ?2, ?3)",
        params![spellings[0], spellings[1], spellings[2]],
        |row| row.get(0),
    )?;
    Ok(Some(Found {
        product,
        from_baseline,
        on_hand,
    }))
}

/// Looks a typed description up, for a line with no catalog number yet:
/// in the current campaign's catalog, then in the baseline catalog.
/// Capitals and small letters count as the same.
///
/// Picking a product from the description list instead goes through
/// [`by_catalog_number`] with the picked product's number.
///
/// # Errors
///
/// Fails when the database cannot be read.
pub fn by_description(
    db: &Connection,
    current: Campaign,
    description: &str,
) -> Result<Option<Found>> {
    let (product, from_baseline) = match described(db, current, description)? {
        Some(product) => (product, false),
        None => match described(db, BASELINE, description)? {
            Some(product) => (product, true),
            None => return Ok(None),
        },
    };
    let on_hand = db.query_row(
        "SELECT COALESCE(SUM(quantity_on_hand), 0) FROM products WHERE catalog_number = ?1 COLLATE NOCASE",
        [&product.catalog_number],
        |row| row.get(0),
    )?;
    Ok(Some(Found {
        product,
        from_baseline,
        on_hand,
    }))
}

/// Fills an order line from the product found for it. Only cells that
/// are still empty are filled, except the catalog number, which always
/// becomes the product's own so one product is not saved under two
/// spellings.
///
/// Returns `true` when the price was filled in. A lower price from a
/// past campaign is then looked for ([`super::lower_price`]).
pub fn fill(item: &mut Item, marks: &mut LineMarks, found: &Found, tax_exempt: bool) -> bool {
    let product = &found.product;
    marks.baseline_price_used = found.from_baseline;
    let nothing_typed = item.product.is_empty()
        && item.shade.is_empty()
        && item.page.is_empty()
        && item.size.is_empty();
    if nothing_typed {
        item.tax1 = product.tax1 && !tax_exempt;
        item.tax2 = product.tax2 && !tax_exempt;
        item.earnings_flag.clone_from(&product.earnings_flag);
    }
    item.catalog_number.clone_from(&product.catalog_number);
    fill_empty(&mut item.page, &product.page);
    fill_empty(&mut item.product, &product.description);
    fill_empty(&mut item.shade, &product.shade);
    fill_empty(&mut item.size, &product.size);
    if item.reg_price.is_zero() {
        item.reg_price = product.reg_price;
    }
    if !item.unit_price.is_zero() {
        return false;
    }
    item.unit_price = product.last_price;
    if item.reg_price.is_zero() {
        item.reg_price = item.unit_price;
    }
    marks.entered_unit_price = item.unit_price;
    marks.entered_page.clone_from(&item.page);
    marks.entered_used_lower_price = false;
    true
}

fn fill_empty(cell: &mut String, value: &str) {
    if cell.is_empty() {
        value.clone_into(cell);
    }
}

/// The first product in one catalog under any of the three spellings.
fn in_campaign(
    db: &Connection,
    campaign: Campaign,
    spellings: &[String; 3],
) -> Result<Option<Product>> {
    Ok(db
        .query_row(
            &format!(
                "SELECT {COLUMNS} FROM products
                 WHERE campaign_year = ?1 AND campaign_number = ?2
                   AND catalog_number COLLATE NOCASE IN (?3, ?4, ?5)
                 ORDER BY catalog_number COLLATE NOCASE LIMIT 1"
            ),
            params![
                campaign.year,
                campaign.number,
                spellings[0],
                spellings[1],
                spellings[2]
            ],
            from_row,
        )
        .optional()?)
}

/// The first product in one catalog with this description.
fn described(db: &Connection, campaign: Campaign, description: &str) -> Result<Option<Product>> {
    Ok(db
        .query_row(
            &format!(
                "SELECT {COLUMNS} FROM products
                 WHERE campaign_year = ?1 AND campaign_number = ?2
                   AND description = ?3 COLLATE NOCASE
                 ORDER BY catalog_number COLLATE NOCASE LIMIT 1"
            ),
            params![campaign.year, campaign.number, description],
            from_row,
        )
        .optional()?)
}
