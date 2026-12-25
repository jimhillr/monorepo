//! Keeping the product list up to date as orders are saved.
//!
//! Representatives build their product list by typing orders: every
//! saved line with a catalog number becomes a product in the current
//! campaign's catalog, or updates the one there.
//!
//! Ported from `Ms_Add_To_Products` in `Av4_Order.frm`.

use rusqlite::{Connection, params};

use super::lookup::LineMarks;
use super::lower_price::page_number;
use super::{Product, add, baseline, get};
use crate::campaign::Campaign;
use crate::db::Result;
use crate::order::{BackOrder, Item};

/// What saving an order needs to know to update the product list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rules {
    /// The campaign the representative is working in.
    pub current: Campaign,
    /// Options, "override product price": a product already in the
    /// catalog takes the price typed on the order.
    pub override_product_price: bool,
    /// The customer is tax exempt, so the line's tax boxes say nothing
    /// about the product.
    pub tax_exempt: bool,
}

/// Updates the product list from one saved order line.
///
/// A line with no catalog number, with no name, shade or size, or with a
/// back order flag changes nothing. A line whose "from campaign" is not
/// the current campaign (a past campaign's price, or stock) only reaches
/// the baseline catalog. Any other line adds its product to the current
/// campaign's catalog or updates it there, and the baseline with it.
///
/// # Errors
///
/// Fails when the database cannot be written.
pub fn record_line(db: &Connection, rules: &Rules, item: &Item, marks: &LineMarks) -> Result<()> {
    if item.catalog_number.trim_matches(' ').is_empty()
        || (item.product.is_empty() && item.shade.is_empty() && item.size.is_empty())
        || item.back_order != BackOrder::None
    {
        return Ok(());
    }
    let unit_price = item.unit_price.round_cents();
    let reg_price = item.reg_price.round_cents();
    let page = if marks.entered_used_lower_price {
        page_number(&marks.entered_page)
    } else {
        page_number(&item.page)
    };
    let new = Product {
        campaign: rules.current,
        catalog_number: item.catalog_number.clone(),
        page: page.to_owned(),
        description: item.product.clone(),
        shade: item.shade.clone(),
        size: item.size.clone(),
        tax1: rules.tax_exempt || item.tax1,
        tax2: rules.tax_exempt || item.tax2,
        quantity_on_hand: 0,
        last_price: unit_price,
        reg_price,
        earnings_flag: item.earnings_flag.clone(),
    };
    if item.from_campaign != i64::from(rules.current.number) {
        return baseline::merge_sold(db, &new, reg_price);
    }
    let Some(existing) = get(db, rules.current, &item.catalog_number)? else {
        baseline::merge_sold(db, &new, reg_price)?;
        add(db, &new, "N")?;
        return Ok(());
    };
    let updated = Product {
        catalog_number: existing.catalog_number,
        page: page_number(&item.page).to_owned(),
        tax1: if rules.tax_exempt {
            existing.tax1
        } else {
            item.tax1
        },
        tax2: if rules.tax_exempt {
            existing.tax2
        } else {
            item.tax2
        },
        last_price: if rules.override_product_price {
            unit_price
        } else {
            existing.last_price
        },
        ..new
    };
    baseline::merge_sold(db, &updated, reg_price)?;
    db.execute(
        "UPDATE products
         SET page = ?1, description = ?2, shade_color_fragrance = ?3, size = ?4, tax1 = ?5,
             tax2 = ?6, earnings_flag = ?7, quantity_on_hand = 0, last_price = ?8, reg_price = ?9
         WHERE campaign_year = ?10 AND campaign_number = ?11
           AND catalog_number = ?12 COLLATE NOCASE",
        params![
            updated.page,
            updated.description,
            updated.shade,
            updated.size,
            updated.tax1,
            updated.tax2,
            updated.earnings_flag,
            updated.last_price.raw(),
            updated.reg_price.raw(),
            rules.current.year,
            rules.current.number,
            updated.catalog_number,
        ],
    )?;
    Ok(())
}
