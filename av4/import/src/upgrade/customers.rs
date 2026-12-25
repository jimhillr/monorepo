//! What the original set on customers as layouts went by
//! (`Gs_Set_Defaults_Customers` in `Av4_Load.bas`).

use crate::table::Table;
use crate::value::Value;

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
