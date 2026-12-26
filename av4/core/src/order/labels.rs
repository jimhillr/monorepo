//! The words the old program wrote on an order's rows.

use crate::money::Money;
use crate::text::left;

/// Where the old routine cut the labels it cut: the discount and tax
/// rows and a helper discount's earnings type.
pub(crate) const LABEL_WIDTH: usize = 30;

/// The longest back order, discount, tax or savings message.
pub(crate) const MESSAGE_WIDTH: usize = 50;

/// The longest product name, shade or size on an item. The original held
/// 30 until its last releases widened the three fields to 255
/// (docs/legacy/newer-release.md); the port matches those.
pub(crate) const ITEM_TEXT_WIDTH: usize = 255;

/// The longest brochure page.
pub(crate) const PAGE_WIDTH: usize = 8;

/// The longest catalog number.
pub(crate) const CATALOG_NUMBER_WIDTH: usize = 10;

pub(crate) const SUBTOTAL: &str = "**  Sub Total";
pub(crate) const LINE_DISCOUNTS: &str = "**  Line Item Discounts";
pub(crate) const PROCESSING_CHARGE: &str = "**  Processing Charge";
pub(crate) const GRAND_TOTAL: &str = "**  Grand Total";
/// The words on a business helper's discount row. The earnings type's
/// name follows in the shade column.
pub(crate) const HELPER_DISCOUNT: &str = "**  Helper Discount - ";

/// Thirty dashes: the line under the items.
pub(crate) fn dashes() -> String {
    "-".repeat(LABEL_WIDTH)
}

/// "(Discount 10% for $-1.50)" on a discounted line. The amount is
/// negative, as the old program wrote it.
pub(crate) fn line_discount(percent: Money, amount: Money) -> String {
    format!(
        "(Discount {}% for ${})",
        percent.percent_label(),
        amount.grouped()
    )
}

/// "**  Special Discount 10%".
pub(crate) fn order_discount(percent: Money) -> String {
    left(
        &format!("**  Special Discount {}%", percent.percent_label()),
        LABEL_WIDTH,
    )
}

/// "**  TAX1  8.25%".
pub(crate) fn tax(description: &str, rate: Money) -> String {
    left(
        &format!("**  {description}  {}%", rate.shortest()),
        LABEL_WIDTH,
    )
}

/// "TAX1  .83": one tax's part of an item's tax message.
pub(crate) fn tax_message_part(description: &str, amount: Money) -> String {
    format!("{description}  {}", amount.grouped_no_leading_zero())
}

/// "**  Shipping": the special charge and the flat amount surcharge.
/// The old routine did not cut this label, so it is held only to the
/// width of the field it is saved in.
pub(crate) fn starred(description: &str) -> String {
    left(&format!("**  {description}"), ITEM_TEXT_WIDTH)
}

/// "**  Surcharge Percent 2.5%". Not cut by the old routine either: a
/// twenty-character name and a percent with decimals come to more than
/// thirty characters, and release 5.12.8 keeps them all.
pub(crate) fn flat_percent(description: &str, percent: Money) -> String {
    left(
        &format!("**  {description} {}%", percent.shortest_no_leading_zero()),
        ITEM_TEXT_WIDTH,
    )
}

/// "** Back Ordered ** 2@4.99": the option's message, cut short if need
/// be so the quantity and price always fit in fifty characters.
pub(crate) fn back_ordered(message: &str, quantity: i64, unit_price: Money) -> String {
    let tail = format!(" {quantity}@{}", unit_price.plain_cents_no_leading_zero());
    let room = MESSAGE_WIDTH.saturating_sub(tail.chars().count());
    format!("{}{tail}", left(message, room))
}

/// "Saved $2.00 off reg price of $10.00".
pub(crate) fn saved(saved: Money, regular: Money) -> String {
    format!(
        "Saved {} off reg price of {}",
        saved.dollars(),
        regular.dollars()
    )
}

/// "**  Total Savings $3.50".
pub(crate) fn total_savings(amount: Money) -> String {
    format!("**  Total Savings {}", amount.dollars())
}
