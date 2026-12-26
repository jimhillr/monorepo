//! Payments and what a customer owes.
//!
//! A payment is stored as a negative amount, so an order's total plus its
//! payments is what is still owed: nothing, a balance due (above zero) or
//! a credit (below zero). Ported from `AV4_Payments.bas` (v5.8.30).

use rusqlite::{Connection, params};

use crate::campaign::Campaign;
use crate::db::Result;
use crate::money::Money;

/// Thirty dashes, as on an order.
const DASHES: &str = "------------------------------";

/// One order of one customer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OrderKey {
    /// The customer's number.
    pub customer: i64,
    /// The order's campaign.
    pub campaign: Campaign,
    /// The order's number within that customer and campaign.
    pub order: i64,
}

/// A payment to record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Payment {
    /// The amount as typed into the Payments grid. What is stored is
    /// [`stored_amount`] of it.
    pub amount: Money,
    /// "Auto Enter Payment Negative Sign" is ticked on the Customers
    /// screen.
    pub auto_negative: bool,
    /// When, as ISO 8601 text.
    pub date: String,
    /// How: "Cash", "Check" and so on.
    pub kind: String,
    /// The check's number, if it was a check.
    pub check_number: String,
    /// The order has been delivered.
    pub delivered: bool,
    /// The money has been banked.
    pub banked: bool,
}

/// The next payment sequence for a customer in a campaign: one past the
/// highest in use.
///
/// # Errors
///
/// Fails when the database cannot be read.
pub fn next_sequence(db: &Connection, customer: i64, campaign: Campaign) -> Result<i64> {
    let highest: Option<i64> = db.query_row(
        "SELECT MAX(sequence) FROM payments
         WHERE customer_number = ?1 AND campaign_year = ?2 AND campaign_number = ?3",
        params![customer, campaign.year, campaign.number],
        |row| row.get(0),
    )?;
    Ok(highest.unwrap_or(0) + 1)
}

/// What the Payments grid stores for a typed amount. With "Auto Enter
/// Payment Negative Sign" ticked it is the amount made negative whatever
/// sign was typed (`Abs(amount) * -1`), so 20 and -20 are both stored as
/// -20. With it unticked the amount is stored as typed, which is how a
/// refund, a positive amount, is entered.
#[must_use]
pub fn stored_amount(typed: Money, auto_negative: bool) -> Money {
    if auto_negative && typed > Money::ZERO {
        -typed
    } else {
        typed
    }
}

/// Records a payment against an order and returns its sequence.
///
/// # Errors
///
/// Fails when the database cannot be written.
pub fn record(db: &Connection, key: OrderKey, payment: &Payment) -> Result<i64> {
    let sequence = next_sequence(db, key.customer, key.campaign)?;
    db.execute(
        "INSERT INTO payments (
            customer_number, campaign_year, campaign_number, order_number, sequence,
            amount, date, type, check_number, delivered, banked
         ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
        params![
            key.customer,
            key.campaign.year,
            key.campaign.number,
            key.order,
            sequence,
            stored_amount(payment.amount, payment.auto_negative).raw(),
            payment.date,
            payment.kind,
            payment.check_number,
            payment.delivered,
            payment.banked,
        ],
    )?;
    Ok(sequence)
}

/// The sums a balance is made of. Payments are negative.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sums {
    /// This order's grand total.
    pub order_total: Money,
    /// Payments against this order.
    pub order_payments: Money,
    /// Grand totals of the customer's orders in earlier campaigns.
    pub previous_orders: Money,
    /// Payments in earlier campaigns.
    pub previous_payments: Money,
}

impl Sums {
    /// What is still owed on this order.
    #[must_use]
    pub fn balance(self) -> Money {
        self.order_total + self.order_payments
    }

    /// What was still owed from earlier campaigns.
    #[must_use]
    pub fn previous_balance(self) -> Money {
        self.previous_orders + self.previous_payments
    }

    /// Everything owed, this order and earlier campaigns together.
    #[must_use]
    pub fn combined_balance(self) -> Money {
        self.balance() + self.previous_balance()
    }
}

/// Reads an order's sums from the database. "Earlier" means any campaign
/// of an earlier year, or a lower-numbered campaign of the same year.
///
/// # Errors
///
/// Fails when the database cannot be read.
pub fn sums(db: &Connection, key: OrderKey) -> Result<Sums> {
    let total = |sql: &str, with_order: bool| -> Result<Money> {
        let raw: Option<i64> = if with_order {
            db.query_row(
                sql,
                params![
                    key.customer,
                    key.campaign.year,
                    key.campaign.number,
                    key.order
                ],
                |row| row.get(0),
            )?
        } else {
            db.query_row(
                sql,
                params![key.customer, key.campaign.year, key.campaign.number],
                |row| row.get(0),
            )?
        };
        Ok(Money::from_raw(raw.unwrap_or(0)))
    };
    Ok(Sums {
        order_total: total(
            "SELECT SUM(unit_total) FROM orders
             WHERE internal_flag = 'TOTAL' COLLATE NOCASE AND customer_number = ?1
               AND campaign_year = ?2 AND campaign_number = ?3 AND order_number = ?4",
            true,
        )?,
        order_payments: total(
            "SELECT SUM(amount) FROM payments
             WHERE customer_number = ?1
               AND campaign_year = ?2 AND campaign_number = ?3 AND order_number = ?4",
            true,
        )?,
        previous_orders: total(
            "SELECT SUM(unit_total) FROM orders
             WHERE internal_flag = 'TOTAL' COLLATE NOCASE AND customer_number = ?1
               AND (campaign_year < ?2 OR (campaign_year = ?2 AND campaign_number < ?3))",
            false,
        )?,
        previous_payments: total(
            "SELECT SUM(amount) FROM payments
             WHERE customer_number = ?1
               AND (campaign_year < ?2 OR (campaign_year = ?2 AND campaign_number < ?3))",
            false,
        )?,
    })
}

/// The figures in the Customers screen's balance boxes: everything the
/// customer ordered and paid in one campaign, all its orders together,
/// and what earlier campaigns left. Payments are negative.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CampaignSums {
    /// Grand totals of every order of the campaign.
    pub orders_total: Money,
    /// Every payment of the campaign.
    pub payments_total: Money,
    /// Grand totals of the customer's orders in earlier campaigns.
    pub previous_orders: Money,
    /// Payments in earlier campaigns.
    pub previous_payments: Money,
    /// How many orders the campaign has.
    pub order_count: i64,
}

impl CampaignSums {
    /// "Previous Balance": what earlier campaigns left owing.
    #[must_use]
    pub fn previous_balance(self) -> Money {
        self.previous_orders + self.previous_payments
    }

    /// "Net Due": this campaign's orders and payments and the previous
    /// balance together.
    #[must_use]
    pub fn net_due(self) -> Money {
        self.orders_total + self.previous_balance() + self.payments_total
    }

    /// The words beside the orders' total: "Order Total" for none or one
    /// order, "2 Orders Total" from two up.
    #[must_use]
    pub fn total_caption(self) -> String {
        if self.order_count < 2 {
            "Order Total".to_owned()
        } else {
            format!("{} Orders Total", self.order_count)
        }
    }
}

/// Reads a customer's balance boxes for a campaign (`mLoadBalanceInfo`
/// in `Av4_Customer.Frm`).
///
/// # Errors
///
/// Fails when the database cannot be read.
pub fn campaign_sums(db: &Connection, customer: i64, campaign: Campaign) -> Result<CampaignSums> {
    let total = |sql: &str| -> Result<i64> {
        let raw: Option<i64> = db.query_row(
            sql,
            params![customer, campaign.year, campaign.number],
            |row| row.get(0),
        )?;
        Ok(raw.unwrap_or(0))
    };
    Ok(CampaignSums {
        orders_total: Money::from_raw(total(
            "SELECT SUM(unit_total) FROM orders
             WHERE internal_flag = 'TOTAL' COLLATE NOCASE AND customer_number = ?1
               AND campaign_year = ?2 AND campaign_number = ?3",
        )?),
        payments_total: Money::from_raw(total(
            "SELECT SUM(amount) FROM payments
             WHERE customer_number = ?1 AND campaign_year = ?2 AND campaign_number = ?3",
        )?),
        previous_orders: Money::from_raw(total(
            "SELECT SUM(unit_total) FROM orders
             WHERE internal_flag = 'TOTAL' COLLATE NOCASE AND customer_number = ?1
               AND (campaign_year < ?2 OR (campaign_year = ?2 AND campaign_number < ?3))",
        )?),
        previous_payments: Money::from_raw(total(
            "SELECT SUM(amount) FROM payments
             WHERE customer_number = ?1
               AND (campaign_year < ?2 OR (campaign_year = ?2 AND campaign_number < ?3))",
        )?),
        order_count: total(
            "SELECT COUNT(*) FROM orders
             WHERE internal_flag = 'TOTAL' COLLATE NOCASE AND customer_number = ?1
               AND campaign_year = ?2 AND campaign_number = ?3",
        )?,
    })
}

/// What a balance is called on the invoice.
#[must_use]
pub fn balance_label(balance: Money) -> &'static str {
    if balance.is_zero() {
        "**  Paid In Full"
    } else if balance < Money::ZERO {
        "**  Credit Due"
    } else {
        "**  Balance Due "
    }
}

/// The lines printed under an order's grand total: the payment, what is
/// left, and, when Options says to show balances and there is one, the
/// balance from earlier campaigns and the two together. Each line is its
/// label and its amount.
#[must_use]
pub fn balance_lines(sums: Sums, show_balance: bool) -> Vec<(String, Money)> {
    let mut lines = vec![
        ("**  Payment".to_owned(), sums.order_payments),
        (balance_label(sums.balance()).to_owned(), sums.balance()),
    ];
    if show_balance && (!sums.previous_balance().is_zero() || !sums.combined_balance().is_zero()) {
        lines.push((DASHES.to_owned(), Money::ZERO));
        lines.push((
            "**  Previous Campaign Balance".to_owned(),
            sums.previous_balance(),
        ));
        lines.push((
            "**  Combined Campaign Balance".to_owned(),
            sums.combined_balance(),
        ));
    }
    lines
}
