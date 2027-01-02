//! The payments part of the Customers screen: the button that pays a
//! campaign in full, the list of earlier balances, the check of a
//! payment's order number, and what a new row of the grid starts with.
//!
//! Ported from `cmdPaymentInFull_Click`, `cmdPreviousBalance_Click` and
//! the Payments grid of `Av4_Customer.Frm`, and `GetNextOrderNumber` and
//! `ValidateOrderNumber` of `AV4_Payments.bas` (v5.8.30).

use std::collections::BTreeMap;

use rusqlite::{Connection, OptionalExtension, params};

use crate::campaign::Campaign;
use crate::db::Result;
use crate::money::Money;
use crate::payments::next_sequence;

/// The kind a payment gets when it settles a whole order.
pub const PAID_IN_FULL: &str = "PAID IN FULL";

/// What the grid says when an order number is not one of the customer's
/// orders. The change is not kept.
pub const INVALID_ORDER_NUMBER: &str = "Invalid Order Number";

/// A row of the Payments grid.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    /// The order it pays. A new row has none until one is chosen.
    pub order: Option<i64>,
    /// Its number within the customer's campaign.
    pub sequence: i64,
    /// The amount. A payment is negative.
    pub amount: Money,
    /// When, as ISO 8601 text.
    pub date: String,
    /// How: "Cash", "Check" and so on.
    pub kind: String,
    /// The check's number, if it was a check.
    pub check_number: String,
}

impl Row {
    /// Fills the row in when an order is chosen from the grid's list: the
    /// order's whole total, as [`PAID_IN_FULL`]. The total goes in as it
    /// is; `payments::stored_amount` gives it its sign when it is kept.
    pub fn choose_order(&mut self, order: i64, total: Money) {
        self.order = Some(order);
        self.amount = total;
        PAID_IN_FULL.clone_into(&mut self.kind);
    }
}

/// A new row of the grid: nothing paid, dated today, with the next number
/// in the campaign shown.
///
/// # Errors
///
/// Fails when the database cannot be read.
pub fn new_row(db: &Connection, customer: i64, campaign: Campaign, today: &str) -> Result<Row> {
    Ok(Row {
        order: None,
        sequence: next_sequence(db, customer, campaign)?,
        amount: Money::ZERO,
        date: today.to_owned(),
        kind: String::new(),
        check_number: String::new(),
    })
}

/// Whether the customer has an order of that number in the campaign.
/// When not, the grid says [`INVALID_ORDER_NUMBER`].
///
/// # Errors
///
/// Fails when the database cannot be read.
pub fn order_exists(
    db: &Connection,
    customer: i64,
    campaign: Campaign,
    order: i64,
) -> Result<bool> {
    let found = db
        .query_row(
            "SELECT 1 FROM orders WHERE customer_number = ?1 AND campaign_year = ?2
               AND campaign_number = ?3 AND order_number = ?4 LIMIT 1",
            params![customer, campaign.year, campaign.number, order],
            |_| Ok(()),
        )
        .optional()?;
    Ok(found.is_some())
}

/// What "Pay In Full" did.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PaidInFull {
    /// The orders that got a payment.
    pub paid: Vec<i64>,
    /// The orders that got none, because the number the payment would have
    /// had is taken by another payment for the same order.
    pub number_taken: Vec<i64>,
}

/// "Pay In Full": for each of the customer's orders in the campaign, one
/// payment of the order's total times -1, whatever was paid already.
///
/// The payments are numbered 1, 2, 3 from nothing, not from the numbers in
/// use. In the original an order that already had a payment of that number
/// stopped with the program's error box, and Ignore left that payment out
/// and went on; here it is left out and named in
/// [`PaidInFull::number_taken`]. This is also what keeps a second press of
/// the button from paying everything twice.
///
/// # Errors
///
/// Fails when the database cannot be written. Then no payment is kept.
pub fn pay_in_full(
    db: &mut Connection,
    customer: i64,
    campaign: Campaign,
    today: &str,
) -> Result<PaidInFull> {
    let transaction = db.transaction()?;
    let orders: Vec<(i64, i64)> = transaction
        .prepare(
            "SELECT order_number,
                    SUM(CASE WHEN internal_flag = 'TOTAL' COLLATE NOCASE
                             THEN unit_total ELSE 0 END)
             FROM orders
             WHERE customer_number = ?1 AND campaign_year = ?2 AND campaign_number = ?3
               AND order_number > 0
             GROUP BY order_number ORDER BY order_number",
        )?
        .query_map(params![customer, campaign.year, campaign.number], |row| {
            Ok((row.get(0)?, row.get(1)?))
        })?
        .collect::<rusqlite::Result<_>>()?;
    let mut done = PaidInFull::default();
    for (sequence, (order, total)) in (1_i64..).zip(orders) {
        let added = transaction.execute(
            "INSERT INTO payments (
                customer_number, campaign_year, campaign_number, order_number, sequence,
                amount, date, type, check_number
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, '')
             ON CONFLICT DO NOTHING",
            params![
                customer,
                campaign.year,
                campaign.number,
                order,
                sequence,
                (-Money::from_raw(total)).raw(),
                today,
                PAID_IN_FULL,
            ],
        )?;
        if added == 0 {
            done.number_taken.push(order);
        } else {
            done.paid.push(order);
        }
    }
    transaction.commit()?;
    Ok(done)
}

/// The box "Previous Balance(s)" shows: a line for every campaign before
/// this one that left a balance or a credit, oldest first, from the year
/// of the customer's first order on.
///
/// # Errors
///
/// Fails when the database cannot be read.
pub fn previous_balances(db: &Connection, customer: i64, campaign: Campaign) -> Result<String> {
    let mut left = BTreeMap::<(i64, i64), Money>::new();
    for sql in [
        "SELECT campaign_year, campaign_number, SUM(unit_total) FROM orders
         WHERE internal_flag = 'TOTAL' COLLATE NOCASE AND customer_number = ?1
           AND (campaign_year < ?2 OR (campaign_year = ?2 AND campaign_number < ?3))
         GROUP BY campaign_year, campaign_number",
        "SELECT campaign_year, campaign_number, SUM(amount) FROM payments
         WHERE customer_number = ?1
           AND (campaign_year < ?2 OR (campaign_year = ?2 AND campaign_number < ?3))
         GROUP BY campaign_year, campaign_number",
    ] {
        let mut statement = db.prepare(sql)?;
        let mut rows = statement.query(params![customer, campaign.year, campaign.number])?;
        while let Some(row) = rows.next()? {
            *left.entry((row.get(0)?, row.get(1)?)).or_default() += Money::from_raw(row.get(2)?);
        }
    }
    if left.values().copied().sum::<Money>().is_zero() {
        return Ok("No Previous Balances".to_owned());
    }
    let first_year: Option<i64> = db.query_row(
        "SELECT MIN(campaign_year) FROM orders WHERE customer_number = ?1",
        [customer],
        |row| row.get(0),
    )?;
    let Some(first_year) = first_year.filter(|year| *year != 0) else {
        return Ok("No Previous Orders".to_owned());
    };
    Ok(left
        .into_iter()
        .filter(|((year, number), balance)| {
            *year >= first_year && (1..=30).contains(number) && !balance.is_zero()
        })
        .map(|((year, number), balance)| {
            format!("Year:{year} / C#:{number} / {}\r\n", balance.dollars())
        })
        .collect())
}
