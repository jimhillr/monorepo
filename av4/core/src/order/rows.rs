//! The rows an order is saved as.

use crate::money::Money;
use crate::order::input::{BackOrder, Item};

/// What a saved row is. The text in brackets is the value the old
/// database kept in "Orders Internal Flag", and the new one keeps too.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RowKind {
    /// An item (DETAIL).
    Detail,
    /// The dashed line under the items (LINE).
    Line,
    /// "**  Sub Total" (SUBTOTAL).
    Subtotal,
    /// "**  Line Item Discounts" (LDISCOUNT2).
    LineDiscounts,
    /// "**  Special Discount 10%" (DISCOUNT).
    Discount,
    /// "**  Processing Charge" (CHARGE).
    Charge,
    /// Tax 1 (TAX).
    Tax1,
    /// Tax 2 (TAX2).
    Tax2,
    /// The one-off charge or credit typed on the order (SPECIALCHG).
    SpecialCharge,
    /// The flat amount or flat percent surcharge (FLATCHG).
    FlatCharge,
    /// What a business helper earned on one earnings type, taken off
    /// their order (HELPERDISC). Only [`save`](crate::order::save) adds
    /// it: it is worked out from the database.
    HelperDiscount,
    /// The order's switches, kept so the order can be opened again
    /// (OPTIONS).
    Options,
    /// "**  Grand Total" (TOTAL).
    Total,
    /// "**  Total Savings $x" (SAVINGS).
    Savings,
}

impl RowKind {
    /// The value stored in the database.
    #[must_use]
    pub fn flag(self) -> &'static str {
        match self {
            RowKind::Detail => "DETAIL",
            RowKind::Line => "LINE",
            RowKind::Subtotal => "SUBTOTAL",
            RowKind::LineDiscounts => "LDISCOUNT2",
            RowKind::Discount => "DISCOUNT",
            RowKind::Charge => "CHARGE",
            RowKind::Tax1 => "TAX",
            RowKind::Tax2 => "TAX2",
            RowKind::SpecialCharge => "SPECIALCHG",
            RowKind::FlatCharge => "FLATCHG",
            RowKind::HelperDiscount => "HELPERDISC",
            RowKind::Options => "OPTIONS",
            RowKind::Total => "TOTAL",
            RowKind::Savings => "SAVINGS",
        }
    }
}

/// One saved row of an order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    /// Position in the order, from 1. A blank grid line uses up a number
    /// without being saved, as it did in the old program.
    pub sequence: i64,
    /// What the row is.
    pub kind: RowKind,
    /// The item's name, or the row's label ("**  Sub Total").
    pub product: String,
    /// The row's amount. An item's is its line total before discounts.
    pub unit_total: Money,
    /// The item as saved; `None` on every row that is not an item,
    /// but for a helper discount row, which keeps the earnings type's
    /// name in an otherwise empty item's shade.
    pub item: Option<Item>,
    /// On an item: its line discount, or its share of the whole-order
    /// discount. Negative or 0.
    pub discount_applied: Money,
    /// On an item with a line discount: "(Discount 10% for $-1.50)".
    pub discount_message: String,
    /// On a taxed item: "TAX1  .83" and, with a second tax, " TAX2  .21".
    pub tax_message: String,
    /// On an item under its regular price, when savings are shown:
    /// "Saved $2.00 off reg price of $10.00".
    pub savings_message: String,
    /// On the switches row: the five Y/N letters.
    pub switch_letters: String,
    /// On the switches row: the "this order only" discount percent.
    pub this_order_discount_percent: Money,
}

impl Row {
    pub(crate) fn summary(sequence: i64, kind: RowKind, product: String, unit_total: Money) -> Row {
        Row {
            sequence,
            kind,
            product,
            unit_total,
            item: None,
            discount_applied: Money::ZERO,
            discount_message: String::new(),
            tax_message: String::new(),
            savings_message: String::new(),
            switch_letters: String::new(),
            this_order_discount_percent: Money::ZERO,
        }
    }

    /// The item's back order state; a row that is not an item has none.
    #[must_use]
    pub fn back_order(&self) -> BackOrder {
        self.item
            .as_ref()
            .map_or(BackOrder::None, |item| item.back_order)
    }
}

/// A back ordered item on its way to the customer's order in the
/// campaign chosen for back orders.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MovedItem {
    /// The item, marked as processed so it is not moved twice.
    pub item: Item,
    /// Its line total on that order.
    pub unit_total: Money,
}

/// An order worked out and ready to save.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BuiltOrder {
    /// The rows to save, in order.
    pub rows: Vec<Row>,
    /// Back ordered items to add to the customer's order in the campaign the
    /// user picked.
    pub moved_to_next_order: Vec<MovedItem>,
    /// The order's grand total.
    pub grand_total: Money,
}

impl BuiltOrder {
    /// The amount on the first row of a kind, or nothing when the order
    /// has no such row.
    #[must_use]
    pub fn amount(&self, kind: RowKind) -> Money {
        self.first(kind).map_or(Money::ZERO, |row| row.unit_total)
    }

    /// The first row of a kind.
    #[must_use]
    pub fn first(&self, kind: RowKind) -> Option<&Row> {
        self.rows.iter().find(|row| row.kind == kind)
    }

    /// The item rows, top to bottom.
    pub fn details(&self) -> impl Iterator<Item = &Row> {
        self.rows.iter().filter(|row| row.kind == RowKind::Detail)
    }
}
