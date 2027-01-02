//! What the original set on customers as layouts went by
//! (`Gs_Set_Defaults_Customers` in `Av4_Load.bas`).

use crate::table::Table;
use crate::value::Value;

/// The column some early databases kept the delivery date in.
const OLD_DELIVERY_DATE: &str = "Customers Delivery Date Time";

/// The delivery dates of a table that still has the old "Delivery Date
/// Time" column, row by row, before the table is given today's
/// columns. `None` when it has no such column.
pub fn old_delivery_dates(customers: &Table) -> Option<Vec<Value>> {
    let index = customers.column(OLD_DELIVERY_DATE)?;
    Some(
        customers
            .rows
            .iter()
            .map(|row| match row.get(index) {
                Some(date @ Value::Date(_)) => date.clone(),
                _ => Value::Null,
            })
            .collect(),
    )
}

/// Puts the old column's dates into "Delivery Date", as the original's
/// copy of the Customers table did for every row, whatever the layout
/// (`Gfi_Upgrade_Customers_Table`).
pub fn keep_old_delivery_dates(customers: &mut Table, dates: Option<Vec<Value>>) {
    let (Some(dates), Some(index)) = (dates, customers.column("Customers Delivery Date")) else {
        return;
    };
    for (row, date) in customers.rows.iter_mut().zip(dates) {
        row[index] = date;
    }
}

/// Applies each step the database's old layout had not had yet.
pub fn defaults(customers: &mut Table, before: i64) {
    let text = |text: &str| Value::Text(text.to_owned());
    if before < 6 {
        customers.set_where_null("Customers Label Flag 2", &text("Y"));
        customers.set_all("Customers Country 1", &text(""));
        customers.set_all("Customers Country 2", &text(""));
    }
    if before < 7 {
        customers.set_where_null("Customers Delivery Pickup Message", &text(""));
    }
    if before < 10 {
        helper_invoice_detail(customers);
    }
    if before < 11 {
        customers.set_all("Customers Business Helper Use Discounted Total", &text("N"));
    }
    if before < 13 {
        customers.set_all("Customers Delivered", &text("Y"));
    }
    if before < 17 {
        customers.set_all("Customers Gender", &text("F"));
        customers.set_all("Customers Language", &text("English"));
    }
    if before < 18 {
        customers.set_all("Customers Picture URL", &text("NO Picture"));
    }
}

/// Business helpers get their invoice detail turned on, everyone else
/// off.
fn helper_invoice_detail(customers: &mut Table) {
    let (Some(flag), Some(detail)) = (
        customers.column("Customers Business Helper Flag"),
        customers.column("Customers Business Helper Invoice Detail"),
    ) else {
        return;
    };
    for row in &mut customers.rows {
        let is_helper = row[flag].text().eq_ignore_ascii_case("Y");
        row[detail] = Value::Text(if is_helper { "Y" } else { "N" }.to_owned());
    }
}
