//! Selling from the representative's own stock.
//!
//! When a catalog number is typed and the product has stock on hand, the
//! old program asked how many to take from it. Stock is counted on the
//! baseline product.
//!
//! Ported from `Grd_Orders_BeforeColUpdate` (taking) and
//! `Grd_Orders_BeforeDelete` (putting back) in `Av4_Order.frm`.

use rusqlite::{Connection, params};

use super::{FROM_STOCK, catalog_number};
use crate::db::Result;
use crate::order::Item;

/// The status bar line shown while the question is up: "There are 3
/// products 123-456 in inventory."
#[must_use]
pub fn status_line(catalog_number: &str, on_hand: i64) -> String {
    if on_hand == 1 {
        format!("There is {on_hand} product {catalog_number} in inventory.")
    } else {
        format!("There are {on_hand} products {catalog_number} in inventory.")
    }
}

/// The question asked when a product with stock on hand is typed. The
/// answer box starts at 0.
#[must_use]
pub fn question(catalog_number: &str, on_hand: i64) -> String {
    format!(
        "Product {catalog_number} has {on_hand} on hand.\n\n\
         To Adjust Quantity On Hand:  \n\
         Enter an value less than or equal to {on_hand}.  \
         This value will be SUBTRACTED from quantity on hand.  \
         The OS Column will be set to 99, which is used on the Order Summary Report.  \
         Adjusted items will NOT appear on the Inventory (Ordered Products On Hand) Report.\n\n\
         To Skip Adjustment:  \n\
         Enter zero or click CANCEL.\n\n\
         Note:  \n\
         If using 'On Hand' items and 'Regular' items on the same order, enter 2 line items.  \
         The 'On Hand' items will have OS=99 and the 'Regular' items will have OS=Campaign #.  \
         This method will enable the 'Item Count' on the order invoice to be accurate.  \
         Also the order summary will have the 'On Hand' items separate from the 'Regular' items."
    )
}

/// The title of the question's box.
pub const QUESTION_TITLE: &str = "Adjust Quantity On Hand";

/// Reads the answer to [`question`]: the number the text starts with,
/// without its sign. Text that is not a number, and Cancel, are 0.
///
/// `None` when the answer is more than is on hand: the question is asked
/// again.
#[must_use]
pub fn amount_typed(typed: &str, on_hand: i64) -> Option<i64> {
    let amount = leading_whole_number(typed);
    (amount <= on_hand).then_some(amount)
}

/// Takes `amount` of a product out of stock for an order line. The line
/// becomes one "from campaign 99" for that many, and the baseline
/// product is left with what remains of `on_hand`. Taking 0 changes
/// nothing.
///
/// `typed` is the catalog cell as it was looked up, before the line was
/// filled in. The baseline product is found under it as typed, then
/// without dashes, then with a dash added.
///
/// # Errors
///
/// Fails when the database cannot be written.
pub fn take(
    db: &Connection,
    item: &mut Item,
    typed: &str,
    on_hand: i64,
    amount: i64,
) -> Result<()> {
    if amount <= 0 {
        return Ok(());
    }
    item.from_campaign = FROM_STOCK;
    item.used_from_inventory = amount;
    item.quantity = amount;
    item.price_quantity = amount;
    for spelling in catalog_number::spellings(typed) {
        let changed = db.execute(
            "UPDATE products SET quantity_on_hand = ?1
             WHERE catalog_number = ?2 COLLATE NOCASE AND campaign_year = 0 AND campaign_number = 0",
            params![on_hand - amount, spelling],
        )?;
        if changed > 0 {
            break;
        }
    }
    Ok(())
}

/// The question asked when a line that took from stock is deleted.
/// `None` for a line that took nothing: it is deleted without asking.
#[must_use]
pub fn put_back_question(item: &Item) -> Option<String> {
    (item.used_from_inventory > 0).then(|| {
        format!(
            "Product {} was being sold from on hand inventory.\n\n\
             Do you wish to Adjust Quantity On Hand by {}?\n",
            item.catalog_number, item.used_from_inventory
        )
    })
}

/// Puts what a deleted line took back into stock, after the user said
/// Yes to [`put_back_question`].
///
/// # Errors
///
/// Fails when the database cannot be written.
pub fn put_back(db: &Connection, item: &Item) -> Result<()> {
    if item.used_from_inventory <= 0 {
        return Ok(());
    }
    for spelling in catalog_number::spellings(&item.catalog_number) {
        let changed = db.execute(
            "UPDATE products SET quantity_on_hand = quantity_on_hand + ?1
             WHERE catalog_number = ?2 COLLATE NOCASE AND campaign_year = 0 AND campaign_number = 0",
            params![item.used_from_inventory, spelling],
        )?;
        if changed > 0 {
            break;
        }
    }
    Ok(())
}

/// Visual Basic's `Abs(Val(text))` put into a whole number, a half
/// rounding to the even number.
///
/// `Val` drops spaces, tabs and line feeds wherever they are, then reads
/// the number the text starts with: digits, one point, and a power of
/// ten after an `e` or a `d`, so "1e2" is 100 and "1 2" is 12.
fn leading_whole_number(typed: &str) -> i64 {
    let text: String = typed
        .chars()
        .filter(|c| !matches!(c, ' ' | '\t' | '\n'))
        .collect();
    let text = text.trim_start_matches(['-', '+']);
    let whole_len = text.chars().take_while(char::is_ascii_digit).count();
    let (whole, mut rest) = text.split_at(whole_len);
    let mut fraction = "";
    if let Some(after_point) = rest.strip_prefix('.') {
        let len = after_point.chars().take_while(char::is_ascii_digit).count();
        (fraction, rest) = after_point.split_at(len);
    }
    if whole.is_empty() && fraction.is_empty() {
        return 0;
    }
    // Where the point sits among the digits once the power of ten has
    // moved it.
    let point = i64::try_from(whole.len())
        .unwrap_or(i64::MAX)
        .saturating_add(power_of_ten(rest));
    let digits = format!("{whole}{fraction}");
    let Ok(point) = usize::try_from(point) else {
        // Below a tenth.
        return 0;
    };
    let (kept, dropped) = if point >= digits.len() {
        (
            format!("{digits}{}", "0".repeat((point - digits.len()).min(20))),
            "",
        )
    } else {
        (digits[..point].to_owned(), &digits[point..])
    };
    let kept: i64 = if kept.is_empty() {
        0
    } else {
        // More than a whole number holds: far more than is on hand.
        kept.parse().unwrap_or(i64::MAX)
    };
    let dropped = dropped.trim_end_matches('0');
    let up = match dropped.chars().next() {
        Some(first) if first > '5' => true,
        Some('5') => dropped.len() > 1 || kept % 2 != 0,
        _ => false,
    };
    if up { kept.saturating_add(1) } else { kept }
}

/// The power of ten `Val` reads after a number: "e2", "E-1", "d+3". The
/// letter alone, or with only a sign, is not one.
fn power_of_ten(rest: &str) -> i64 {
    let Some(after_letter) = rest.strip_prefix(['e', 'E', 'd', 'D']) else {
        return 0;
    };
    let (negative, after_sign) = match after_letter.strip_prefix('-') {
        Some(after) => (true, after),
        None => (
            false,
            after_letter.strip_prefix('+').unwrap_or(after_letter),
        ),
    };
    let len = after_sign.chars().take_while(char::is_ascii_digit).count();
    if len == 0 {
        return 0;
    }
    // A power past a few hundred is already more, or less, than any
    // stock count.
    let power: i64 = after_sign[..len].parse().unwrap_or(1000).min(1000);
    if negative { -power } else { power }
}
