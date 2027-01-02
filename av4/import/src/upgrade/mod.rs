//! The original's upgrade, from the layout a database has to layout
//! 18, in the original's order.
//!
//! The steps to layout 13 are `Gs_Upgrade_DB` in the v5.8.30 source
//! (`Av4_Load.bas`). The steps after it, and the layout each belongs
//! to, were read from the 5.12.8 program (`docs/legacy/layout-18.md`).

mod baseline;
pub(crate) mod conform;
mod customers;
mod helpers;
mod inventory;
mod options;
mod orders;
mod payments;
mod products;
mod repair;

use crate::Answers;
use crate::error::Error;
use crate::legacy::Legacy;
use crate::report::Report;

/// Brings every table to layout 18. `before` is the layout the
/// database had. Counts and notes go into the report.
///
/// # Errors
///
/// Fails when a column holds a value that cannot be what the column of
/// that name is in layout 18.
pub fn run(
    legacy: &mut Legacy,
    before: i64,
    answers: &Answers,
    report: &mut Report,
) -> Result<(), Error> {
    report.values_rounded += repair::run(legacy);
    let delivery_dates = customers::old_delivery_dates(legacy.table_mut("Customers"));
    conform::all(legacy)?;
    customers::keep_old_delivery_dates(legacy.table_mut("Customers"), delivery_dates);
    if before < 13 {
        report.duplicate_order_rows = orders::copy(legacy.table_mut("Orders"));
        report.duplicate_product_rows = products::copy(legacy.table_mut("Products"));
    }
    customers::defaults(legacy.table_mut("Customers"), before);
    options::defaults(
        legacy.table_mut("Options"),
        before,
        answers,
        &mut report.notes,
    );
    orders::defaults(legacy.table_mut("Orders"), before, &mut report.notes);
    if before < 13 {
        report.payments_renumbered = payments::from_order_rows(legacy);
    }
    products::defaults(
        legacy.table_mut("Products"),
        before,
        answers,
        &mut report.notes,
    );
    if before < 9 {
        helpers::percents_from_customers(legacy);
    }
    if before < 16 {
        inventory::from_stock_on_hand(legacy);
    }
    report.values_rounded += repair::run(legacy);
    baseline::update(legacy.table_mut("Products"));
    Ok(())
}
