//! Checks the copy against the original: every order's grand total
//! and every customer's balance must come out the same.
//!
//! The totals are read from the saved rows on both sides. Nothing is
//! worked out again: orders saved by older releases followed older
//! rules, and their saved totals are what the customer was charged.

use std::collections::{BTreeMap, BTreeSet};

use av4_core::Money;
use rusqlite::Connection;

use crate::error::Error;
use crate::legacy::Legacy;
use crate::table::Table;
use crate::value::Value;

/// An order: customer, campaign year, campaign, order number.
type Order = [i64; 4];

/// What the totals are, in ten-thousandths.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Totals {
    /// Each order's grand total.
    orders: BTreeMap<Order, i64>,
    /// Each customer's balance: grand totals plus payments.
    balances: BTreeMap<i64, i64>,
}

impl Totals {
    /// The totals in the original's database, as it was read. Amounts
    /// are taken to the cent, as the original's upgrade rounded them.
    #[must_use]
    pub fn of_original(legacy: &Legacy, layout: i64) -> Self {
        let mut totals = Self::default();
        let empty = Table::default();
        let orders = legacy.table("Orders").unwrap_or(&empty);
        let whole =
            |table: &Table, row: &[Value], name: &str| table.value(row, name).as_int().unwrap_or(0);
        let cents = |value: &Value| {
            Money::from_raw(value.as_money().unwrap_or(0))
                .round_cents()
                .raw()
        };
        let mut seen = BTreeSet::new();
        for row in &orders.rows {
            let order = [
                whole(orders, row, "Orders Customer Number"),
                whole(orders, row, "Orders Campaign Year"),
                whole(orders, row, "Orders Campaign Number"),
                whole(orders, row, "Orders Order Number"),
            ];
            // A second row with the same key was never carried over.
            if !seen.insert((order, whole(orders, row, "Orders Sequence Number"))) {
                continue;
            }
            let flag = orders.value(row, "Orders Internal Flag").text();
            if flag.eq_ignore_ascii_case("TOTAL") {
                totals.add_total(order, cents(orders.value(row, "Orders Unit Total")));
            } else if layout < 13 && flag.eq_ignore_ascii_case("PAYMENT") {
                let paid = cents(orders.value(row, "Orders Payment Amount"));
                *totals.balances.entry(order[0]).or_default() += paid;
            }
        }
        if layout >= 13 {
            let payments = legacy.table("Payments").unwrap_or(&empty);
            for row in &payments.rows {
                let customer = whole(payments, row, "Payments Customer Number");
                let paid = cents(payments.value(row, "Payments Amount"));
                *totals.balances.entry(customer).or_default() += paid;
            }
        }
        totals
    }

    /// The totals in the new database.
    ///
    /// # Errors
    ///
    /// Fails when the database cannot be read.
    pub fn of_copy(db: &Connection) -> Result<Self, Error> {
        let mut totals = Self::default();
        let mut orders = db.prepare(
            "SELECT customer_number, campaign_year, campaign_number, order_number, unit_total
             FROM orders WHERE UPPER(internal_flag) = 'TOTAL'",
        )?;
        let mut rows = orders.query([])?;
        while let Some(row) = rows.next()? {
            let order = [row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?];
            totals.add_total(order, row.get(4)?);
        }
        let mut payments = db.prepare("SELECT customer_number, amount FROM payments")?;
        let mut rows = payments.query([])?;
        while let Some(row) = rows.next()? {
            *totals.balances.entry(row.get(0)?).or_default() += row.get::<_, i64>(1)?;
        }
        Ok(totals)
    }

    /// Adds a grand total to its order and to the customer's balance.
    fn add_total(&mut self, order: Order, amount: i64) {
        *self.orders.entry(order).or_default() += amount;
        *self.balances.entry(order[0]).or_default() += amount;
    }

    /// How many orders have a grand total.
    #[must_use]
    pub fn orders(&self) -> usize {
        self.orders.len()
    }

    /// How many customers have a balance.
    #[must_use]
    pub fn customers(&self) -> usize {
        self.balances.len()
    }

    /// Compares the copy with the original.
    ///
    /// # Errors
    ///
    /// Fails with [`Error::TotalsDiffer`] and how many differ.
    pub fn same_as(&self, original: &Self) -> Result<(), Error> {
        let orders = differences(&self.orders, &original.orders);
        let customers = differences(&self.balances, &original.balances);
        if orders == 0 && customers == 0 {
            Ok(())
        } else {
            Err(Error::TotalsDiffer { orders, customers })
        }
    }
}

/// How many keys have a different amount on the two sides, or are on
/// one side only.
fn differences<Key: Ord>(copy: &BTreeMap<Key, i64>, original: &BTreeMap<Key, i64>) -> usize {
    let changed = original
        .iter()
        .filter(|(key, amount)| copy.get(*key) != Some(*amount))
        .count();
    let extra = copy
        .keys()
        .filter(|key| !original.contains_key(*key))
        .count();
    changed + extra
}

#[cfg(test)]
mod tests {
    use super::Totals;
    use crate::error::Error;

    fn totals(orders: &[(i64, i64)], balances: &[(i64, i64)]) -> Totals {
        Totals {
            orders: orders
                .iter()
                .map(|(order, amount)| ([1, 2006, 5, *order], *amount))
                .collect(),
            balances: balances.iter().copied().collect(),
        }
    }

    #[test]
    fn avf_007_a_copy_that_does_not_add_up_is_caught_and_counted() {
        let original = totals(&[(1, 100), (2, 200)], &[(1, 300), (2, 50)]);
        assert!(
            totals(&[(1, 100), (2, 200)], &[(1, 300), (2, 50)])
                .same_as(&original)
                .is_ok()
        );
        // One total changed, one order missing, one extra customer.
        let copy = totals(&[(1, 101)], &[(1, 300), (2, 50), (3, 0)]);
        let error = copy.same_as(&original);
        assert!(matches!(
            error,
            Err(Error::TotalsDiffer {
                orders: 2,
                customers: 1
            })
        ));
    }
}
