//! Saving a worked-out order to the database.

use rusqlite::{Connection, Transaction, params};

use crate::campaign::Campaign;
use crate::db::Result;
use crate::money::Money;
use crate::order::build::build;
use crate::order::helper;
use crate::order::input::{BackOrder, ChargePolicy, Item, OrderInput, OrderRules, Switches};
use crate::order::rows::{BuiltOrder, MovedItem, Row, RowKind};

/// The order items are saved and printed in (the "print sequence"
/// option).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PrintSequence {
    /// By page, then catalog number (PAGECAT). The old program's
    /// default.
    #[default]
    PageThenCatalogNumber,
    /// As typed (ENTERED).
    Entered,
}

impl PrintSequence {
    /// Reads the option as the old program stored it; anything that is
    /// not "ENTERED" sorts by page and catalog number.
    #[must_use]
    pub fn from_option(value: &str) -> PrintSequence {
        if value == "ENTERED" {
            PrintSequence::Entered
        } else {
            PrintSequence::PageThenCatalogNumber
        }
    }

    /// Puts items in the order they are saved in. The old database
    /// compared text without regard to case, so this does too. Items
    /// with the same page and catalog number keep the order they had.
    pub fn sort(self, items: &mut [Item]) {
        if self == PrintSequence::PageThenCatalogNumber {
            items.sort_by_cached_key(|item| {
                (item.page.to_lowercase(), item.catalog_number.to_lowercase())
            });
        }
    }
}

/// Where and when an order is saved.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Placement {
    /// The customer's number.
    pub customer: i64,
    /// The campaign the order belongs to.
    pub campaign: Campaign,
    /// The order date, as ISO 8601 text.
    pub entered: String,
    /// The moment of this save, as ISO 8601 text. Every row is stamped
    /// with it, and an order that back ordered items are added to gets
    /// it as its order date.
    pub modified: String,
    /// The order has been delivered.
    pub delivered: bool,
    /// "Set Order as Summarized" is ticked: the order has already been
    /// through the Order Summary report.
    pub summarized: bool,
    /// The customer's business helper number, written on every item.
    pub helper_number: i64,
    /// The campaign that back ordered items move to.
    pub back_order_campaign: Campaign,
    /// How the order that back ordered items are added to is sorted.
    pub print_sequence: PrintSequence,
    /// How the processing charge is decided on the order that back
    /// ordered items are added to. The old program asked "The order
    /// created in C#n contains only backordered items. Do you wish to
    /// suppress the processing charge." when that was so.
    pub back_order_charge_policy: ChargePolicy,
}

/// What a save is stamped with on every row.
struct Stamp<'a> {
    customer: i64,
    campaign: Campaign,
    number: i64,
    entered: &'a str,
    modified: &'a str,
    delivered: bool,
    summarized: bool,
    helper_number: i64,
}

/// The lowest order number the customer has not used in the campaign,
/// from 1.
///
/// # Errors
///
/// Fails when the database cannot be read.
pub fn next_order_number(db: &Connection, customer: i64, campaign: Campaign) -> Result<i64> {
    let mut statement = db.prepare(
        "SELECT DISTINCT order_number FROM orders
         WHERE customer_number = ?1 AND campaign_year = ?2 AND campaign_number = ?3
           AND order_number > 0
         ORDER BY order_number",
    )?;
    let mut next = 1;
    for number in statement.query_map(params![customer, campaign.year, campaign.number], |row| {
        row.get::<_, i64>(0)
    })? {
        if number? != next {
            break;
        }
        next += 1;
    }
    Ok(next)
}

/// Saves an order's rows under the customer's next free order number and
/// returns that number.
///
/// Back ordered items go to the campaign chosen for back orders, into
/// the customer's highest-numbered order there, or into a new order 1
/// when there is none. That order is worked out again from its items
/// and the moved ones, with its own switches, one-time discount and
/// special charge, and `rules` (`gAddBackOrders` in `AV4_Orders.bas`).
///
/// # Errors
///
/// Fails when the database cannot be written; nothing is saved then.
pub fn save(
    db: &mut Connection,
    placement: &Placement,
    order: &BuiltOrder,
    rules: &OrderRules,
) -> Result<i64> {
    let tx = db.transaction()?;
    let number = save_in(&tx, placement, order, rules)?;
    tx.commit()?;
    Ok(number)
}

/// [`save`] inside a transaction the caller commits.
pub(crate) fn save_in(
    tx: &Transaction<'_>,
    placement: &Placement,
    order: &BuiltOrder,
    rules: &OrderRules,
) -> Result<i64> {
    let number = next_order_number(tx, placement.customer, placement.campaign)?;
    let stamp = Stamp {
        customer: placement.customer,
        campaign: placement.campaign,
        number,
        entered: &placement.entered,
        modified: &placement.modified,
        delivered: placement.delivered,
        summarized: placement.summarized,
        helper_number: placement.helper_number,
    };
    insert_order(tx, &stamp, order)?;
    if !order.moved_to_next_order.is_empty() {
        add_back_orders(tx, placement, &order.moved_to_next_order, rules)?;
    }
    Ok(number)
}

/// Adds moved items to the customer's order in the back order campaign
/// and works that order out again.
fn add_back_orders(
    tx: &Transaction<'_>,
    placement: &Placement,
    moved: &[MovedItem],
    rules: &OrderRules,
) -> Result<()> {
    let campaign = placement.back_order_campaign;
    let key = params![placement.customer, campaign.year, campaign.number];
    let existing: i64 = tx.query_row(
        "SELECT COALESCE(MAX(order_number), 1) FROM orders
         WHERE customer_number = ?1 AND campaign_year = ?2 AND campaign_number = ?3",
        key,
        |row| row.get(0),
    )?;

    // The moved items come first, then the items the order already had.
    let mut input = OrderInput {
        items: moved.iter().map(|moved| moved.item.clone()).collect(),
        charge_policy: placement.back_order_charge_policy,
        ..OrderInput::default()
    };
    let mut summarized = false;
    {
        let mut statement = tx.prepare(
            "SELECT internal_flag, page, catalog_number, from_campaign, product, shade, size,
                    quantity, price_quantity, unit_price, reg_price, discount_percent,
                    backorder_flag, earnings_flag, bo_message, tax1, tax2, used_from_inventory,
                    unit_total, summary_printed
             FROM orders
             WHERE customer_number = ?1 AND campaign_year = ?2 AND campaign_number = ?3
               AND order_number = ?4
             ORDER BY sequence_number",
        )?;
        let mut rows = statement.query(params![
            placement.customer,
            campaign.year,
            campaign.number,
            existing
        ])?;
        while let Some(row) = rows.next()? {
            let flag: String = row.get(0)?;
            let catalog_number: String = row.get(2)?;
            let product: String = row.get(4)?;
            let unit_price = Money::from_raw(row.get(9)?);
            match flag.as_str() {
                "DETAIL" => {
                    summarized = row.get(19)?;
                    input.items.push(Item {
                        page: row.get(1)?,
                        catalog_number,
                        from_campaign: row.get(3)?,
                        product,
                        shade: row.get(5)?,
                        size: row.get(6)?,
                        quantity: row.get(7)?,
                        price_quantity: row.get(8)?,
                        unit_price,
                        reg_price: Money::from_raw(row.get(10)?),
                        discount_percent: Money::from_raw(row.get(11)?),
                        back_order: BackOrder::from_flag(&row.get::<_, String>(12)?),
                        earnings_flag: row.get(13)?,
                        bo_message: row.get(14)?,
                        tax1: row.get(15)?,
                        tax2: row.get(16)?,
                        used_from_inventory: row.get(17)?,
                    });
                }
                "SPECIALCHG" => {
                    // The label is "**  " and then the description.
                    input.special_charge_description = product.chars().skip(4).collect();
                    input.special_charge_amount = Money::from_raw(row.get(18)?);
                }
                "OPTIONS" => {
                    input.this_order_discount_percent = unit_price;
                    input.switches = Switches::from_letters(&catalog_number);
                }
                _ => {}
            }
        }
    }
    tx.execute(
        "DELETE FROM orders
         WHERE customer_number = ?1 AND campaign_year = ?2 AND campaign_number = ?3
           AND order_number = ?4",
        params![placement.customer, campaign.year, campaign.number, existing],
    )?;

    placement.print_sequence.sort(&mut input.items);
    let rebuilt = build(&input, rules);
    let stamp = Stamp {
        customer: placement.customer,
        campaign,
        number: next_order_number(tx, placement.customer, campaign)?,
        // The old program gave the order today's date and cleared its
        // delivered tick.
        entered: &placement.modified,
        modified: &placement.modified,
        delivered: false,
        summarized,
        helper_number: placement.helper_number,
    };
    insert_order(tx, &stamp, &rebuilt)
}

/// Writes an order's items, then the rows after them. A business
/// helper's discount rows are worked out in between, from the items
/// saved so far (`order::helper`).
fn insert_order(tx: &Transaction<'_>, stamp: &Stamp<'_>, order: &BuiltOrder) -> Result<()> {
    for row in order.details() {
        insert(tx, stamp, row)?;
    }
    for row in helper::rows_after_items(tx, stamp.customer, stamp.campaign, order)? {
        insert(tx, stamp, &row)?;
    }
    Ok(())
}

fn insert(tx: &Transaction<'_>, stamp: &Stamp<'_>, row: &Row) -> Result<()> {
    let blank = Item {
        tax1: false,
        tax2: false,
        ..Item::default()
    };
    let item = row.item.as_ref().unwrap_or(&blank);
    let is_switches = row.kind == RowKind::Options;
    let catalog_number = if is_switches {
        &row.switch_letters
    } else {
        &item.catalog_number
    };
    let unit_price = if is_switches {
        row.this_order_discount_percent
    } else {
        item.unit_price
    };
    let grand_total = if row.kind == RowKind::Total {
        row.unit_total
    } else {
        Money::ZERO
    };
    let helper_number = if row.kind == RowKind::Detail {
        stamp.helper_number
    } else {
        0
    };
    tx.execute(
        "INSERT INTO orders (
            customer_number, campaign_year, campaign_number, order_number, sequence_number,
            page, catalog_number, product, shade, size, quantity, price_quantity,
            unit_price, reg_price, unit_total, internal_flag, tax1, tax2,
            discount_percent, discount_applied, discount_message, tax_message,
            backorder_flag, earnings_flag, bo_message, used_from_inventory, from_campaign,
            payment_delivered, payment_grand_total, baseline_price_used_flag,
            entered_date, savings_message, include_on_order, summary_printed,
            business_helper_number, modified_date
         ) VALUES (
            ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18,
            ?19, ?20, ?21, ?22, ?23, ?24, ?25, ?26, ?27, ?28, ?29, 'N', ?30, ?31, ?32, ?33,
            ?34, ?35
         )",
        params![
            stamp.customer,
            stamp.campaign.year,
            stamp.campaign.number,
            stamp.number,
            row.sequence,
            item.page,
            catalog_number,
            row.product,
            item.shade,
            item.size,
            item.quantity,
            item.price_quantity,
            unit_price.raw(),
            item.reg_price.raw(),
            row.unit_total.raw(),
            row.kind.flag(),
            item.tax1,
            item.tax2,
            item.discount_percent.raw(),
            row.discount_applied.raw(),
            row.discount_message,
            row.tax_message,
            item.back_order.flag(),
            item.earnings_flag,
            item.bo_message,
            item.used_from_inventory,
            item.from_campaign,
            stamp.delivered,
            grand_total.raw(),
            stamp.entered,
            row.savings_message,
            !is_switches,
            stamp.summarized,
            helper_number,
            stamp.modified,
        ],
    )?;
    Ok(())
}
