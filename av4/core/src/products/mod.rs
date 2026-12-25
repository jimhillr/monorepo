//! Products: the catalog an order line is filled in from.
//!
//! A product belongs to one campaign's catalog. The products kept under
//! no campaign (year 0, campaign 0) are the baseline catalog: one row per
//! catalog number with its regular price, where stock on hand is counted.
//!
//! Ported from `Grd_Orders_BeforeColUpdate`, `Find_Lower_Prices`,
//! `Ms_Add_To_Products` and `Ms_BaseLine_Products` in `Av4_Order.frm`,
//! `Update_Product_Baseline` in `Av4_Load.bas` and `Cmd_Import_Click` in
//! `Av4_Utilities.frm`. `docs/legacy/products.md` walks through them.

pub mod baseline;
pub mod catalog_number;
pub mod import;
pub mod lookup;
pub mod lower_price;
pub mod save;
pub mod stock;

use rusqlite::{Connection, OptionalExtension, Row, params};

use crate::campaign::Campaign;
use crate::db::Result;
use crate::money::Money;

/// The campaign the baseline catalog is kept under: year 0, campaign 0.
pub const BASELINE: Campaign = Campaign { year: 0, number: 0 };

/// What an order line's "from campaign" reads when the item came out of
/// the representative's own stock.
pub const FROM_STOCK: i64 = 99;

/// One product in one campaign's catalog, or in the baseline catalog.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Product {
    /// The campaign whose catalog this is, or [`BASELINE`].
    pub campaign: Campaign,
    /// The catalog number, with or without its dash.
    pub catalog_number: String,
    /// Brochure page.
    pub page: String,
    /// Product name.
    pub description: String,
    /// Shade, color or fragrance.
    pub shade: String,
    /// Size.
    pub size: String,
    /// Tax 1 applies.
    pub tax1: bool,
    /// Tax 2 applies.
    pub tax2: bool,
    /// How many the representative has in stock. Counted on the baseline
    /// product.
    pub quantity_on_hand: i64,
    /// The price it last sold at in this campaign.
    pub last_price: Money,
    /// The regular price.
    pub reg_price: Money,
    /// The earnings type code ("R", "F" or the user's own).
    pub earnings_flag: String,
}

/// The columns [`from_row`] reads, in its order.
pub(crate) const COLUMNS: &str = "campaign_year, campaign_number, catalog_number, page, \
    description, shade_color_fragrance, size, tax1, tax2, quantity_on_hand, last_price, \
    reg_price, earnings_flag";

/// A product from a row selected with [`COLUMNS`].
pub(crate) fn from_row(row: &Row<'_>) -> rusqlite::Result<Product> {
    Ok(Product {
        campaign: Campaign {
            year: row.get(0)?,
            number: row.get(1)?,
        },
        catalog_number: row.get(2)?,
        page: row.get(3)?,
        description: row.get(4)?,
        shade: row.get(5)?,
        size: row.get(6)?,
        tax1: row.get(7)?,
        tax2: row.get(8)?,
        quantity_on_hand: row.get(9)?,
        last_price: Money::from_raw(row.get(10)?),
        reg_price: Money::from_raw(row.get(11)?),
        earnings_flag: row.get(12)?,
    })
}

/// The product with exactly this catalog number in a campaign's catalog.
/// Capitals and small letters count as the same, as they did in the old
/// database.
///
/// # Errors
///
/// Fails when the database cannot be read.
pub fn get(db: &Connection, campaign: Campaign, catalog_number: &str) -> Result<Option<Product>> {
    Ok(db
        .query_row(
            &format!(
                "SELECT {COLUMNS} FROM products
                 WHERE campaign_year = ?1 AND campaign_number = ?2 AND catalog_number = ?3 COLLATE NOCASE"
            ),
            params![campaign.year, campaign.number, catalog_number],
            from_row,
        )
        .optional()?)
}

/// Adds a product to its campaign's catalog. Returns `false`, changing
/// nothing, when that catalog already has the number.
///
/// # Errors
///
/// Fails when the database cannot be written.
pub fn add(db: &Connection, product: &Product, baseline_update: &str) -> Result<bool> {
    if get(db, product.campaign, &product.catalog_number)?.is_some() {
        return Ok(false);
    }
    db.execute(
        "INSERT INTO products (
            campaign_year, campaign_number, catalog_number, page, description,
            shade_color_fragrance, size, tax1, tax2, quantity_on_hand, last_price,
            reg_price, earnings_flag, delete_flag, baseline_update
         ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, 0, ?14)",
        params![
            product.campaign.year,
            product.campaign.number,
            product.catalog_number,
            product.page,
            product.description,
            product.shade,
            product.size,
            product.tax1,
            product.tax2,
            product.quantity_on_hand,
            product.last_price.raw(),
            product.reg_price.raw(),
            product.earnings_flag,
            baseline_update,
        ],
    )?;
    Ok(true)
}
