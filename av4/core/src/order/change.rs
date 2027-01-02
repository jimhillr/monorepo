//! Changing, deleting and copying a saved order, and the back order
//! rules checked at every save.
//!
//! Ported from `Ms_Save`, `Ms_Delete`, `Cmd_Copy_Order_Click` and
//! `mLoadBackCopyOrders` in `Av4_Order.frm`, v5.8.30.

use rusqlite::{Connection, params};

use crate::campaign::Campaign;
use crate::db;
use crate::order::build::build;
use crate::order::input::{BackOrder, Item, OrderInput, OrderRules};
use crate::order::open::{ITEM_COLUMNS, item_from};
use crate::order::store::{Placement, save_in};
use crate::products::{lookup::LineMarks, save as product_list};

/// The old program's words when a save is stopped because the campaign
/// for back orders is not later than the current one.
pub const BACK_ORDER_CAMPAIGN_MESSAGE: &str = "Back Order Campaign Year/Number must Greater than \
    the Current Campaign Year/Number.  See the Backorder Option Tab to adjust campaign.";

/// Why an order was not saved.
#[derive(Debug, thiserror::Error)]
pub enum ChangeError {
    /// A line is flagged B, S or U and the campaign for back orders is
    /// not later than the current one. Only the points were saved.
    #[error("{BACK_ORDER_CAMPAIGN_MESSAGE}")]
    BackOrderCampaign,
    /// The database refused something. The order and the product list
    /// are as they were.
    #[error(transparent)]
    Database(#[from] db::Error),
}

impl From<rusqlite::Error> for ChangeError {
    fn from(error: rusqlite::Error) -> ChangeError {
        ChangeError::Database(error.into())
    }
}

/// True when a save processes back orders: a line is flagged B (back
/// ordered), S (substituted) or U (unavailable). A line flagged P has
/// been dealt with and does not count.
#[must_use]
pub fn back_orders_present(items: &[Item]) -> bool {
    items.iter().any(|item| {
        matches!(
            item.back_order,
            BackOrder::BackOrdered | BackOrder::Substituted | BackOrder::Unavailable
        )
    })
}

/// The campaign the order screen first offers for back orders: the next
/// one, or campaign 1 of the next year after the year's last campaign
/// number set in Options.
#[must_use]
pub fn first_back_order_campaign(current: Campaign, last_campaign_of_year: u16) -> Campaign {
    let number = current.number.saturating_add(1);
    if number > last_campaign_of_year {
        Campaign {
            year: current.year.saturating_add(1),
            number: 1,
        }
    } else {
        Campaign {
            year: current.year,
            number,
        }
    }
}

/// What the order screen holds besides the order itself, and a save
/// writes elsewhere: to the customer and to the product list.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Screen {
    /// What each grid line remembers about its lookup, in the order of
    /// [`OrderInput::items`]. A line with none here remembers nothing.
    /// These are used up by the save and not kept with the order.
    pub marks: Vec<LineMarks>,
    /// The nine points boxes.
    pub points: [i64; 9],
    /// Options, "override product price".
    pub override_product_price: bool,
    /// The customer is tax exempt.
    pub tax_exempt: bool,
}

/// Saves the order screen's grid, replacing the saved order it was
/// opened from, and returns the order's number.
///
/// The saved order `opened_number` (0 for a new order) in the placement's
/// campaign is deleted, the grid is sorted by the print sequence and
/// saved as a new order under the customer's lowest unused number, which
/// can be the number just freed. Payments recorded against the old
/// number are left as they are. Back orders are processed when a line is
/// flagged B, S or U, whatever `input.process_back_orders` says.
///
/// The points boxes are saved to the customer first, so they are saved
/// even when the order then is not, as in the old program. After the
/// order, each line as it was typed updates the product list
/// ([`product_list::record_line`]).
///
/// # Errors
///
/// [`ChangeError::BackOrderCampaign`] when back orders are present and
/// their campaign is not later than the order's; otherwise a database
/// failure. The order and the product list are unchanged in either
/// case.
pub fn change(
    db: &mut Connection,
    opened_number: i64,
    placement: &Placement,
    input: &OrderInput,
    rules: &OrderRules,
    screen: &Screen,
) -> Result<i64, ChangeError> {
    save_points(db, placement.customer, &screen.points)?;
    let process_back_orders = back_orders_present(&input.items);
    if process_back_orders && placement.back_order_campaign <= placement.campaign {
        return Err(ChangeError::BackOrderCampaign);
    }
    let typed = &input.items;
    let mut input = input.clone();
    input.process_back_orders = process_back_orders;
    placement.print_sequence.sort(&mut input.items);
    let built = build(&input, rules);

    let tx = db.transaction()?;
    delete_rows(&tx, placement.customer, placement.campaign, opened_number)?;
    let number = save_in(&tx, placement, &built, rules)?;
    record_products(&tx, placement.campaign, typed, screen)?;
    tx.commit()?;
    Ok(number)
}

/// Saves the nine points boxes to the customer (`Ms_Update_Points`).
fn save_points(db: &Connection, customer: i64, points: &[i64; 9]) -> db::Result<()> {
    let [p1, p2, p3, p4, p5, p6, p7, p8, p9] = points;
    db.execute(
        "UPDATE customers
         SET points1 = ?2, points2 = ?3, points3 = ?4, points4 = ?5, points5 = ?6,
             points6 = ?7, points7 = ?8, points8 = ?9, points9 = ?10
         WHERE number = ?1",
        params![customer, p1, p2, p3, p4, p5, p6, p7, p8, p9],
    )?;
    Ok(())
}

/// Brings the product list up to date from the grid's lines, in the
/// order they were typed.
fn record_products(
    db: &Connection,
    current: Campaign,
    typed: &[Item],
    screen: &Screen,
) -> db::Result<()> {
    let rules = product_list::Rules {
        current,
        override_product_price: screen.override_product_price,
        tax_exempt: screen.tax_exempt,
    };
    let no_marks = LineMarks::default();
    for (index, item) in typed.iter().enumerate() {
        let marks = screen.marks.get(index).unwrap_or(&no_marks);
        product_list::record_line(db, &rules, item, marks)?;
    }
    Ok(())
}

/// Deletes a saved order and returns how many rows went. Payments
/// recorded against its number stay.
///
/// # Errors
///
/// Fails when the database cannot be written.
pub fn delete(
    db: &Connection,
    customer: i64,
    campaign: Campaign,
    number: i64,
) -> db::Result<usize> {
    delete_rows(db, customer, campaign, number)
}

fn delete_rows(
    db: &Connection,
    customer: i64,
    campaign: Campaign,
    number: i64,
) -> db::Result<usize> {
    Ok(db.execute(
        "DELETE FROM orders
         WHERE customer_number = ?1 AND campaign_year = ?2 AND campaign_number = ?3
           AND order_number = ?4",
        params![customer, campaign.year, campaign.number, number],
    )?)
}

/// The items of a saved order, ready to add to the order screen's grid:
/// the "copy an order" tab. Each item's "campaign it is from" becomes
/// the current campaign's number; nothing else on the order is copied.
///
/// The old program then said "n Order details copied." or, for none,
/// "No order found.", and asked whether to delete the source order
/// ([`delete`]).
///
/// # Errors
///
/// Fails when the database cannot be read.
pub fn copy_items(
    db: &Connection,
    customer: i64,
    campaign: Campaign,
    number: i64,
    current: Campaign,
) -> db::Result<Vec<Item>> {
    let mut statement = db.prepare(&format!(
        "SELECT {ITEM_COLUMNS} FROM orders
         WHERE customer_number = ?1 AND campaign_year = ?2 AND campaign_number = ?3
           AND order_number = ?4 AND internal_flag = 'DETAIL'
         ORDER BY sequence_number"
    ))?;
    let mut items = statement
        .query_map(
            params![customer, campaign.year, campaign.number, number],
            item_from,
        )?
        .collect::<rusqlite::Result<Vec<Item>>>()?;
    for item in &mut items {
        item.from_campaign = i64::from(current.number);
    }
    Ok(items)
}

/// The campaign the "copy an order" tab first offers: the one before
/// the current campaign. Before campaign 1 it is campaign 30 of the year
/// before, and when no order is that old, campaign 1 of the oldest year
/// with orders (the current year when there are no orders at all).
///
/// # Errors
///
/// Fails when the database cannot be read.
pub fn first_copy_campaign(db: &Connection, current: Campaign) -> db::Result<Campaign> {
    if current.number > 1 {
        return Ok(Campaign {
            year: current.year,
            number: current.number - 1,
        });
    }
    let oldest: Option<u16> = db.query_row("SELECT MIN(campaign_year) FROM orders", [], |row| {
        row.get(0)
    })?;
    let year = current.year.saturating_sub(1);
    Ok(match oldest {
        Some(oldest) if year < oldest => Campaign {
            year: oldest,
            number: 1,
        },
        // With no orders the old program's oldest year was 0.
        _ => Campaign { year, number: 30 },
    })
}
