//! Opening a saved order for the order screen.
//!
//! Ported from `Form_Activate`, `Ms_Init_Work_Orders`, `Ms_Warning` and
//! `mLoadBackCopyOrders` in `Av4_Order.frm`, v5.8.30.

use rusqlite::{Connection, Row as SqlRow, params};

use crate::campaign::Campaign;
use crate::db::Result;
use crate::money::{Money, currency_product, div_half_even, narrow};
use crate::order::input::{BackOrder, Item, Switches};

/// The columns [`item_from`] reads, in the order it reads them.
pub(crate) const ITEM_COLUMNS: &str = "page, catalog_number, from_campaign, product, shade, size,
    quantity, price_quantity, unit_price, reg_price, discount_percent, backorder_flag,
    earnings_flag, bo_message, tax1, tax2, used_from_inventory, notes, special_price,
    bo_message_original";

/// An item from a saved row selected with [`ITEM_COLUMNS`] first.
pub(crate) fn item_from(row: &SqlRow<'_>) -> rusqlite::Result<Item> {
    Ok(Item {
        page: row.get(0)?,
        catalog_number: row.get(1)?,
        from_campaign: row.get(2)?,
        product: row.get(3)?,
        shade: row.get(4)?,
        size: row.get(5)?,
        quantity: row.get(6)?,
        price_quantity: row.get(7)?,
        unit_price: Money::from_raw(row.get(8)?),
        reg_price: Money::from_raw(row.get(9)?),
        discount_percent: Money::from_raw(row.get(10)?),
        back_order: BackOrder::from_flag(&row.get::<_, String>(11)?),
        earnings_flag: row.get(12)?,
        bo_message: row.get(13)?,
        tax1: row.get(14)?,
        tax2: row.get(15)?,
        used_from_inventory: row.get(16)?,
        notes: row.get(17)?,
        special_price: Money::from_raw(row.get(18)?),
        bo_message_original: row.get(19)?,
    })
}

/// One of the things the order screen asks the user to check, in the
/// order the old program listed them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Warning {
    /// The customer has order comments.
    Comments,
    /// The order has a special charge.
    SpecialCharge,
    /// The processing charge box is not ticked.
    ProcessingCharge,
    /// The customer has a standing discount.
    Discount,
    /// The tax box is not ticked.
    Tax,
    /// The flat amount box is not ticked.
    FlatAmount,
    /// The flat percent box is not ticked.
    FlatPercent,
}

impl Warning {
    /// The old program's word for it.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Warning::Comments => "Comments",
            Warning::SpecialCharge => "Special Chg",
            Warning::ProcessingCharge => "Proc. Chg",
            Warning::Discount => "Discount",
            Warning::Tax => "Tax",
            Warning::FlatAmount => "Flat Amount",
            Warning::FlatPercent => "Flat Percent",
        }
    }
}

/// The warning line on the order screen: "Check:  Comments/Tax", with
/// the two spaces the old program wrote, or nothing when there is
/// nothing to check.
#[must_use]
pub fn warning_line(warnings: &[Warning]) -> String {
    let mut sorted = warnings.to_vec();
    sorted.sort_unstable();
    sorted.dedup();
    if sorted.is_empty() {
        return String::new();
    }
    let labels: Vec<&str> = sorted.iter().map(|warning| warning.label()).collect();
    format!("Check:  {}", labels.join("/"))
}

/// What the order screen starts from that is not in the order itself.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OpenSettings {
    /// Options: the words a special charge starts with.
    pub special_charge_description: String,
    /// Customer: their standing discount, a percent.
    pub customer_discount_percent: Money,
    /// Customer: any of their five order comment lines has text.
    pub customer_has_order_comments: bool,
}

/// A saved order as the order screen shows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpenedOrder {
    /// The item rows, in saved order. No other row goes to the grid.
    pub items: Vec<Item>,
    /// The grid's total price of each item: its saved line total less
    /// its line discount.
    pub line_totals: Vec<Money>,
    /// The tick boxes.
    pub switches: Switches,
    /// "Discount percent, this order only".
    pub this_order_discount_percent: Money,
    /// The special charge's amount.
    pub special_charge_amount: Money,
    /// The special charge's words.
    pub special_charge_description: String,
    /// When the order was first entered, as saved. `None` on a new
    /// order and on one saved without a date: the screen then shows
    /// "(New Order)" and starts the order date at now.
    pub entered: Option<String>,
    /// When the order was last changed, as saved.
    pub modified: Option<String>,
    /// The order is marked delivered. The v5.8.30 order screen had no
    /// box for it and saved every order as delivered.
    pub delivered: bool,
    /// "Set Order as Summarized": the order has been through the Order
    /// Summary report.
    pub summarized: bool,
    /// What to check, in the old program's order.
    pub warnings: Vec<Warning>,
}

impl OpenedOrder {
    /// The sum of the grid's total prices.
    #[must_use]
    pub fn running_total(&self) -> Money {
        self.line_totals.iter().copied().sum()
    }

    /// The status bar's words for it.
    #[must_use]
    pub fn running_total_line(&self) -> String {
        running_total_line(self.running_total())
    }
}

/// The status bar's words for a running total: "Total: $ 12.50 (Not
/// including Taxes, Discounts, Processing/Special Charges)".
#[must_use]
pub fn running_total_line(total: Money) -> String {
    format!(
        "Total: $ {} (Not including Taxes, Discounts, Processing/Special Charges)",
        total.grouped()
    )
}

/// A saved line total less its line discount, as the grid shows it.
///
/// The old program held `total * percent / 100` in a `Currency`, then
/// divided by 100 into a `Currency` and multiplied by 100 again, which
/// cuts the discount to the cent. The division is done in binary, as it
/// was.
fn grid_total(unit_total: Money, discount_percent: Money) -> Money {
    let product = currency_product(unit_total, discount_percent);
    let discount = narrow(div_half_even(product, 100));
    unit_total - Money::from_raw(narrow(i128::from(hundredth_as_currency(discount)) * 100))
}

/// `Currency = Currency / 100`: the division is a `Double`, and the
/// `Double` goes back to four decimals with a tie to the even side.
#[expect(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    reason = "the old program lost the same digits; amounts here are far below 2^53"
)]
fn hundredth_as_currency(raw: i64) -> i64 {
    let hundredth = raw as f64 / 10_000.0 / 100.0;
    (hundredth * 10_000.0).round_ties_even() as i64
}

/// Opens a customer's saved order in a campaign. An order number with
/// no saved rows (0 for a new order) gives an empty order with every box
/// ticked.
///
/// # Errors
///
/// Fails when the database cannot be read.
pub fn open(
    db: &Connection,
    customer: i64,
    campaign: Campaign,
    number: i64,
    settings: &OpenSettings,
) -> Result<OpenedOrder> {
    let mut opened = OpenedOrder {
        items: Vec::new(),
        line_totals: Vec::new(),
        switches: Switches::default(),
        this_order_discount_percent: Money::ZERO,
        special_charge_amount: Money::ZERO,
        special_charge_description: settings.special_charge_description.clone(),
        entered: None,
        modified: None,
        delivered: false,
        summarized: false,
        warnings: Vec::new(),
    };
    let mut statement = db.prepare(&format!(
        "SELECT {ITEM_COLUMNS}, internal_flag, unit_total, summary_printed,
                delivered = 'Y' COLLATE NOCASE, entered_date, modified_date
         FROM orders
         WHERE customer_number = ?1 AND campaign_year = ?2 AND campaign_number = ?3
           AND order_number = ?4
         ORDER BY sequence_number"
    ))?;
    let mut rows = statement.query(params![customer, campaign.year, campaign.number, number])?;
    while let Some(row) = rows.next()? {
        let flag: String = row.get(20)?;
        let unit_total = Money::from_raw(row.get(21)?);
        match flag.as_str() {
            "DETAIL" => {
                let item = item_from(row)?;
                opened.summarized = row.get(22)?;
                opened.delivered = row.get(23)?;
                opened
                    .line_totals
                    .push(grid_total(unit_total, item.discount_percent));
                opened.items.push(item);
            }
            "SPECIALCHG" => {
                // The label is "**  " and then the description.
                let product: String = row.get(3)?;
                opened.special_charge_description = product.chars().skip(4).collect();
                opened.special_charge_amount = unit_total;
                opened.warnings.push(Warning::SpecialCharge);
            }
            "OPTIONS" => {
                opened.this_order_discount_percent = Money::from_raw(row.get(8)?);
                opened.switches = Switches::from_letters(&row.get::<_, String>(1)?);
                opened.entered = row.get(24)?;
                opened.modified = row.get(25)?;
                let off = [
                    (opened.switches.charge, Warning::ProcessingCharge),
                    (opened.switches.tax, Warning::Tax),
                    (opened.switches.flat_amount, Warning::FlatAmount),
                    (opened.switches.flat_percent, Warning::FlatPercent),
                ];
                for (on, warning) in off {
                    if !on {
                        opened.warnings.push(warning);
                    }
                }
            }
            _ => {}
        }
    }
    // A discount that is switched off is only worth a warning when the
    // customer has one, and a customer who has one always gets it.
    if !settings.customer_discount_percent.is_zero() {
        opened.warnings.push(Warning::Discount);
    }
    if settings.customer_has_order_comments {
        opened.warnings.push(Warning::Comments);
    }
    opened.warnings.sort_unstable();
    opened.warnings.dedup();
    Ok(opened)
}

/// The order numbers a customer has in a campaign, lowest first: the
/// list the "copy an order" tab fills.
///
/// # Errors
///
/// Fails when the database cannot be read.
pub fn order_numbers(db: &Connection, customer: i64, campaign: Campaign) -> Result<Vec<i64>> {
    let mut statement = db.prepare(
        "SELECT DISTINCT order_number FROM orders
         WHERE customer_number = ?1 AND campaign_year = ?2 AND campaign_number = ?3
         ORDER BY order_number",
    )?;
    let numbers = statement
        .query_map(params![customer, campaign.year, campaign.number], |row| {
            row.get(0)
        })?
        .collect::<rusqlite::Result<Vec<i64>>>()?;
    Ok(numbers)
}
