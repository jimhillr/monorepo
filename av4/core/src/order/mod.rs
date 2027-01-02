//! An order: what was typed, how it adds up and the rows that are saved.
//!
//! The old program saved an order as a run of rows in one table: one row
//! per item, then a dashed line, the subtotal, each discount, charge and
//! tax that applied, a row remembering the order's switches, the grand
//! total and, when asked, the savings. [`build`] is the port of the
//! routine that wrote those rows (`gSaveOrderRS` in `AV4_Orders.bas`,
//! v5.8.30) and of the author's own note on it (`Order Calc Logic.rtf`).

pub(crate) mod build;
mod change;
mod helper;
mod input;
mod labels;
mod open;
mod rows;
mod store;

pub use build::build;
pub use change::{
    BACK_ORDER_CAMPAIGN_MESSAGE, ChangeError, Screen, back_orders_present, change, copy_items,
    delete, first_back_order_campaign, first_copy_campaign,
};
pub use helper::{HelperDiscount, helper_discounts};
pub use input::{BackOrder, ChargePolicy, Item, OrderInput, OrderRules, Switches};
pub use open::{
    OpenSettings, OpenedOrder, Warning, open, order_numbers, running_total_line, warning_line,
};
pub use rows::{BuiltOrder, MovedItem, Row, RowKind};
pub use store::{Placement, PrintSequence, next_order_number, save};
