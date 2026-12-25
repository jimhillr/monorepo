//! Keeping the baseline catalog in step with the campaign catalogs.
//!
//! The baseline catalog has one row per catalog number, under year 0 and
//! campaign 0. It holds the product's regular price and is where stock
//! on hand is counted, whichever campaign the stock was entered under.
//!
//! Ported from `Ms_BaseLine_Products` in `Av4_Order.frm` (one product,
//! when an order is saved) and `Update_Product_Baseline` in
//! `Av4_Load.bas` (every changed product, after an import).

use rusqlite::{Connection, params};

use super::{BASELINE, COLUMNS, Product, add, from_row};
use crate::db::Result;
use crate::money::Money;

/// Brings one product into the baseline catalog as an order is saved.
///
/// A product new to the baseline is added at `price`, with no page. One
/// already there keeps its prices; its description, shade, size, taxes
/// and earnings type follow the order line unless it has stock on hand.
/// Then the stock counted for this number under any campaign is moved
/// onto the baseline product.
///
/// # Errors
///
/// Fails when the database cannot be written.
pub fn merge_sold(db: &Connection, product: &Product, price: Money) -> Result<()> {
    add(
        db,
        &Product {
            campaign: BASELINE,
            page: String::new(),
            quantity_on_hand: 0,
            last_price: price,
            reg_price: price,
            ..product.clone()
        },
        "N",
    )?;
    describe_unstocked(db, product)?;
    db.execute(
        "UPDATE products SET baseline_update = 'N'
         WHERE catalog_number = ?1 COLLATE NOCASE AND campaign_year = 0
           AND campaign_number = 0 AND quantity_on_hand = 0",
        [&product.catalog_number],
    )?;
    let on_hand = on_hand(db, &product.catalog_number)?;
    move_stock(db, &product.catalog_number, on_hand)
}

/// Brings every campaign product marked for it into the baseline
/// catalog, oldest campaign first so the newest has the last word, and
/// clears the marks. Run after a product file is imported.
///
/// A product new to the baseline is added at its regular price. One
/// already there takes the regular price when that is not zero. Stock
/// counted under a campaign moves onto the baseline product, and a
/// baseline product with no stock takes the campaign product's
/// description, shade, size, taxes and earnings type.
///
/// Returns how many campaign products were brought in.
///
/// # Errors
///
/// Fails when the database cannot be written.
pub fn update_from_campaigns(db: &Connection) -> Result<usize> {
    let marked: Vec<Product> = {
        let mut statement = db.prepare(&format!(
            "SELECT {COLUMNS} FROM products
             WHERE campaign_year > 0 AND campaign_number > 0 AND baseline_update = 'Y'
             ORDER BY campaign_year, campaign_number, catalog_number"
        ))?;
        statement
            .query_map([], from_row)?
            .collect::<rusqlite::Result<_>>()?
    };
    for product in &marked {
        let added = add(
            db,
            &Product {
                campaign: BASELINE,
                quantity_on_hand: 0,
                last_price: product.reg_price,
                ..product.clone()
            },
            "N",
        )?;
        if !added && !product.reg_price.is_zero() {
            db.execute(
                "UPDATE products SET last_price = ?1, reg_price = ?1
                 WHERE campaign_year = 0 AND campaign_number = 0
                   AND catalog_number = ?2 COLLATE NOCASE",
                params![product.reg_price.raw(), product.catalog_number],
            )?;
        }
        let on_hand = on_hand(db, &product.catalog_number)?;
        if on_hand > 0 {
            move_stock(db, &product.catalog_number, on_hand)?;
        }
        describe_unstocked(db, product)?;
    }
    db.execute("UPDATE products SET baseline_update = 'N'", [])?;
    Ok(marked.len())
}

/// Stock on hand for a catalog number, added up over every catalog.
fn on_hand(db: &Connection, catalog_number: &str) -> Result<i64> {
    Ok(db.query_row(
        "SELECT COALESCE(SUM(quantity_on_hand), 0) FROM products
         WHERE catalog_number = ?1 COLLATE NOCASE",
        [catalog_number],
        |row| row.get(0),
    )?)
}

/// Clears a number's stock everywhere and counts it on the baseline
/// product.
fn move_stock(db: &Connection, catalog_number: &str, on_hand: i64) -> Result<()> {
    db.execute(
        "UPDATE products SET quantity_on_hand = 0 WHERE catalog_number = ?1 COLLATE NOCASE",
        [catalog_number],
    )?;
    db.execute(
        "UPDATE products SET quantity_on_hand = ?1
         WHERE catalog_number = ?2 COLLATE NOCASE AND campaign_year = 0 AND campaign_number = 0",
        params![on_hand, catalog_number],
    )?;
    Ok(())
}

/// Gives the baseline product the campaign product's words, unless it
/// has stock on hand.
fn describe_unstocked(db: &Connection, product: &Product) -> Result<()> {
    db.execute(
        "UPDATE products
         SET description = ?1, shade_color_fragrance = ?2, size = ?3, tax1 = ?4, tax2 = ?5,
             earnings_flag = ?6
         WHERE catalog_number = ?7 COLLATE NOCASE AND campaign_year = 0
           AND campaign_number = 0 AND quantity_on_hand = 0",
        params![
            product.description,
            product.shade,
            product.size,
            product.tax1,
            product.tax2,
            product.earnings_flag,
            product.catalog_number,
        ],
    )?;
    Ok(())
}
