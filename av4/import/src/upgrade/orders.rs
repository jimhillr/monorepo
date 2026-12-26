//! What the original did to order rows as layouts went by
//! (`Gfi_Upgrade_Orders_Table` and `Gs_Set_Defaults_Orders` in
//! `Av4_Load.bas`).
//!
//! Saved order rows are kept as they are. Nothing here works an order
//! out again.

use std::collections::BTreeSet;

use crate::table::Table;
use crate::value::Value;

/// The columns that make an order row's key.
const KEY: [&str; 5] = [
    "Orders Customer Number",
    "Orders Campaign Year",
    "Orders Campaign Number",
    "Orders Order Number",
    "Orders Sequence Number",
];

/// Leaves out a row whose key an earlier row already has, as the
/// original's copy did, and numbers the rows that stay from 1 (the
/// original's new table numbered them as they were copied). Returns
/// how many rows were left out.
pub fn copy(orders: &mut Table) -> usize {
    let key_columns: Vec<usize> = KEY.iter().filter_map(|name| orders.column(name)).collect();
    let before = orders.rows.len();
    let mut seen = BTreeSet::new();
    orders.rows.retain(|row| {
        let key: Vec<i64> = key_columns
            .iter()
            .map(|index| row[*index].as_int().unwrap_or(0))
            .collect();
        seen.insert(key)
    });
    if let Some(index) = orders.column("Orders Index") {
        for (number, row) in (1_i64..).zip(&mut orders.rows) {
            row[index] = Value::Int(number);
        }
    }
    before - orders.rows.len()
}

/// Applies each step the database's old layout had not had yet.
pub fn defaults(orders: &mut Table, before: i64) {
    if before < 4 {
        dates_from_campaign_year(orders);
    }
    if before < 6 {
        regular_price_from_unit_price(orders);
    }
    if before < 8 {
        orders.set_all("Orders Savings Message", &Value::Text(String::new()));
    }
    if before < 12 {
        orders.set_all("Orders Discount Applied", &Value::Money(0));
    }
}

/// Layout 4 added when an order was entered and changed. Old orders
/// got the first of January of their campaign year for both.
fn dates_from_campaign_year(orders: &mut Table) {
    let (Some(year), Some(entered), Some(modified)) = (
        orders.column("Orders Campaign Year"),
        orders.column("Orders Entered Date"),
        orders.column("Orders Modified Date"),
    ) else {
        return;
    };
    for row in &mut orders.rows {
        let date = row[year]
            .as_int()
            .and_then(first_of_january)
            .map_or(Value::Null, Value::Date);
        row[entered] = date.clone();
        row[modified] = date;
    }
}

/// The first of January of a year, as Visual Basic counts dates: days
/// since 1899-12-30. The original wrote `CDate('01/01/' & year)`, which
/// reads a year of one or two digits the way Windows does by default:
/// 0 to 29 are 2000 to 2029 and 30 to 99 are 1930 to 1999. `None`
/// outside the years Visual Basic allowed.
fn first_of_january(year: i64) -> Option<f64> {
    let year = match year {
        0..=29 => year + 2000,
        30..=99 => year + 1900,
        100..=9999 => year,
        _ => return None,
    };
    let previous = year - 1;
    let days_before_year = previous * 365 + previous / 4 - previous / 100 + previous / 400;
    // 693,594 days lie between 0001-01-01 and 1899-12-30.
    #[allow(clippy::cast_precision_loss)]
    Some((days_before_year - 693_593) as f64)
}

/// Layout 6 added the regular price. Old rows got their unit price.
fn regular_price_from_unit_price(orders: &mut Table) {
    let (Some(unit), Some(regular)) = (
        orders.column("Orders Unit Price"),
        orders.column("Orders Reg Price"),
    ) else {
        return;
    };
    for row in &mut orders.rows {
        row[regular] = row[unit].clone();
    }
}

#[cfg(test)]
mod tests {
    use super::first_of_january;
    use crate::value::iso_date;

    #[test]
    fn the_first_of_january_is_the_right_day() {
        for (year, text) in [
            (1900, "1900-01-01T00:00:00"),
            (2000, "2000-01-01T00:00:00"),
            (2004, "2004-01-01T00:00:00"),
            (2007, "2007-01-01T00:00:00"),
            (0, "2000-01-01T00:00:00"),
            (29, "2029-01-01T00:00:00"),
            (30, "1930-01-01T00:00:00"),
            (99, "1999-01-01T00:00:00"),
        ] {
            let days = first_of_january(year).and_then(iso_date);
            assert_eq!(days.as_deref(), Some(text));
        }
        assert_eq!(first_of_january(-1), None);
        assert_eq!(first_of_january(10_000), None);
    }
}
