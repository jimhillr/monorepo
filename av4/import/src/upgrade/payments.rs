//! Moves payments out of the order rows, where layouts before 13 kept
//! them, into the Payments table (`Convert_Payments2` and
//! `Gs_Set_Defaults_Payments` in `Av4_Load.bas`).

use std::collections::BTreeSet;

use crate::legacy::Legacy;
use crate::table::Table;
use crate::value::Value;

/// The order rows that held payments and balances before layout 13.
const OLD_ROWS: [&str; 4] = ["BALANCE", "BALANCENET", "PAYMENT", "PAYMENTNET"];

/// Replaces the Payments table with one payment per PAYMENT order row,
/// in the order the rows are in the file, then removes the payment and
/// balance rows from Orders. Returns how many payments were given the
/// next free number (see [`number`]).
pub fn from_order_rows(legacy: &mut Legacy) -> usize {
    let orders = std::mem::take(legacy.table_mut("Orders"));
    let payments = legacy.table_mut("Payments");
    payments.rows.clear();
    let renumbered = fill(payments, &orders);
    let mut orders = orders;
    if let Some(flag) = orders.column("Orders Internal Flag") {
        orders.rows.retain(|row| {
            !OLD_ROWS
                .iter()
                .any(|old| row[flag].text().eq_ignore_ascii_case(old))
        });
    }
    *legacy.table_mut("Orders") = orders;
    renumbered
}

/// Adds a payment for each PAYMENT row of Orders.
fn fill(payments: &mut Table, orders: &Table) -> usize {
    let width = payments.columns.len();
    let mut used = BTreeSet::new();
    let mut previous: [i64; 3] = [0; 3];
    let mut sequence = 0;
    let mut renumbered = 0;
    for row in &orders.rows {
        if !orders
            .value(row, "Orders Internal Flag")
            .text()
            .eq_ignore_ascii_case("PAYMENT")
        {
            continue;
        }
        let whole = |name: &str| orders.value(row, name).as_int().unwrap_or(0);
        let customer = whole("Orders Customer Number");
        let campaign = [
            customer,
            whole("Orders Campaign Year"),
            whole("Orders Campaign Number"),
        ];
        let order = whole("Orders Order Number");
        // The original's quirk: "the row before" starts out as this
        // row whenever the customer number it remembers is 0.
        if previous[0] == 0 {
            previous = campaign;
        }
        if previous != campaign {
            previous = campaign;
            sequence = 0;
        }
        sequence += 1;
        let (free, moved) = number(&mut used, campaign, order, sequence);
        renumbered += usize::from(moved);
        let deposited = if whole("Orders Payment Banked") == 1 {
            "Y"
        } else {
            "N"
        };
        let values = [
            ("Payments Customer Number", Value::Int(customer)),
            ("Payments Campaign Year", Value::Int(campaign[1])),
            ("Payments Campaign Number", Value::Int(campaign[2])),
            ("Payments Order Number", Value::Int(order)),
            ("Payments Sequence", Value::Int(free)),
            (
                "Payments Amount",
                orders.value(row, "Orders Payment Amount").clone(),
            ),
            (
                "Payments Date",
                orders.value(row, "Orders Payment Date").clone(),
            ),
            ("Payments Deposited", Value::Text(deposited.to_owned())),
            (
                "Payments Type",
                orders.value(row, "Orders Payment Type").clone(),
            ),
            (
                "Payments Check Number",
                orders.value(row, "Orders Payment Check Number").clone(),
            ),
        ];
        let mut payment = vec![Value::Null; width];
        for (name, value) in values {
            if let Some(index) = payments.column(name) {
                payment[index] = value;
            }
        }
        payments.rows.push(payment);
    }
    renumbered
}

/// The number a payment gets. The original counted payments within a
/// customer's campaign and started again whenever the customer or
/// campaign changed from the row before. When a customer's payment
/// rows for one campaign are not next to each other in the file, that
/// count gives a number twice, which the Payments table cannot hold.
/// Such a payment takes the next number that is free, so no payment is
/// lost. The second value says whether that happened.
fn number(
    used: &mut BTreeSet<([i64; 3], i64, i64)>,
    campaign: [i64; 3],
    order: i64,
    counted: i64,
) -> (i64, bool) {
    let mut sequence = counted;
    while !used.insert((campaign, order, sequence)) {
        sequence += 1;
    }
    (sequence, sequence != counted)
}
