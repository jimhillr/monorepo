//! A business helper's discount rows.
//!
//! A helper is a customer who brings in other customers' orders and
//! earns a percent of them, set per earnings type. When the helper's
//! record says to show that on their invoice, each order of theirs is
//! saved with one "**  Helper Discount - " row per earnings type, and
//! the rows come off its grand total.
//!
//! This is the "Helper Discount" block of the old `gSaveOrderRS`
//! (`AV4_Orders.bas`, v5.8.30). It read the database after the order's
//! own items had been written, so it lives here, beside
//! [`save`](crate::order::save), and not in
//! [`build`](crate::order::build), which has no database.

use rusqlite::{Connection, OptionalExtension, params};

use crate::campaign::Campaign;
use crate::db::Result;
use crate::money::{Money, currency_product, div_half_even, narrow};
use crate::order::input::Item;
use crate::order::labels::{self, LABEL_WIDTH};
use crate::order::rows::{BuiltOrder, Row, RowKind};
use crate::text::left;

/// What a helper earns on one earnings type in one campaign, as it is
/// written on their order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HelperDiscount {
    /// The earnings type's name, trimmed and cut at 30 characters.
    pub earnings_description: String,
    /// The amount on the row: what was earned, to the cent, with the
    /// sign turned so that it comes off the order.
    pub amount: Money,
}

/// The helper settings on a customer's record.
struct Settings {
    /// "Show as Discount on Helper Invoice" on a customer who is a
    /// helper.
    on_invoice: bool,
    /// The percent is taken on line totals less their discounts.
    on_discounted_totals: bool,
}

fn settings(db: &Connection, customer: i64) -> Result<Settings> {
    let found = db
        .query_row(
            "SELECT business_helper_flag, business_helper_invoice_detail,
                    business_helper_use_discounted_total
             FROM customers WHERE number = ?1",
            [customer],
            |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                ))
            },
        )
        .optional()?;
    Ok(found.map_or(
        Settings {
            on_invoice: false,
            on_discounted_totals: false,
        },
        |(helper, invoice_detail, discounted)| Settings {
            on_invoice: helper == "Y" && invoice_detail == "Y",
            on_discounted_totals: discounted == "Y",
        },
    ))
}

/// The discount rows a helper's order in a campaign would be saved with
/// now: one per earnings type, in the order of the types' names. Empty
/// when the customer is not a helper, or does not get the discount on
/// the invoice.
///
/// For each earnings type it adds up, over every saved item of the
/// campaign whose business helper is this customer, the item's line
/// total times the helper's percent for the type, on the line total
/// less its discount when the customer is set that way. A type whose
/// sum is 0 is left out. The sum is rounded to the cent once, a half
/// cent going to the even cent.
///
/// The old statement grouped by the type's name and code; its database
/// handed groups back in that order and matched text whatever its case,
/// and so does this.
///
/// # Errors
///
/// Fails when the database cannot be read.
pub fn helper_discounts(
    db: &Connection,
    customer: i64,
    campaign: Campaign,
) -> Result<Vec<HelperDiscount>> {
    let settings = settings(db, customer)?;
    if !settings.on_invoice {
        return Ok(Vec::new());
    }
    let mut statement = db.prepare(
        "SELECT e.description, o.earnings_flag, o.unit_total, o.discount_applied,
                h.earnings_percent
         FROM orders o
         JOIN helper_percents h
           ON o.business_helper_number = h.customer_number
          AND o.earnings_flag = h.earnings_type_code COLLATE NOCASE
         JOIN earnings e ON h.earnings_type_code = e.type_code COLLATE NOCASE
         WHERE o.campaign_year = ?1 AND o.campaign_number = ?2
           AND o.business_helper_number = ?3 AND o.internal_flag = 'DETAIL'
         ORDER BY e.description COLLATE NOCASE, o.earnings_flag COLLATE NOCASE",
    )?;
    let mut rows = statement.query(params![campaign.year, campaign.number, customer])?;

    // One sum per (name, code), in ten-thousandths of a percent-dollar:
    // `[Orders Unit Total] * [HelperPercents Earnings Percent]` is a
    // Currency times a Currency.
    let mut groups: Vec<(String, String, i128)> = Vec::new();
    while let Some(row) = rows.next()? {
        let description: String = row.get(0)?;
        let code: String = row.get(1)?;
        let mut basis = Money::from_raw(row.get(2)?);
        if settings.on_discounted_totals {
            basis += Money::from_raw(row.get(3)?);
        }
        let earned = currency_product(basis, Money::from_raw(row.get(4)?));
        match groups.last_mut() {
            Some((last_description, last_code, sum))
                if same_text(last_description, &description) && same_text(last_code, &code) =>
            {
                *sum += earned;
            }
            _ => groups.push((description, code, earned)),
        }
    }

    Ok(groups
        .into_iter()
        .filter(|(_, _, sum)| *sum != 0)
        .map(|(description, _, sum)| HelperDiscount {
            earnings_description: left(description.trim_matches(' '), LABEL_WIDTH),
            // `Round(sum / 100 * -1, 2)`.
            amount: -Money::from_raw(narrow(div_half_even(sum, 10_000) * 100)),
        })
        .collect())
}

/// Whether the old database would have called two texts equal.
fn same_text(a: &str, b: &str) -> bool {
    a.to_lowercase() == b.to_lowercase()
}

/// The rest of an order once its items are saved: every row after the
/// items, with the helper's discount rows put in after the surcharges
/// and before the switches row, the rows after them moved down, and the
/// discounts taken off the grand total.
///
/// Call it with the order's item rows already written, as the old
/// program did: a helper assigned to themself earns on the order being
/// saved.
pub(crate) fn rows_after_items(
    db: &Connection,
    customer: i64,
    campaign: Campaign,
    order: &BuiltOrder,
) -> Result<Vec<Row>> {
    let discounts = helper_discounts(db, customer, campaign)?;
    let mut rows = Vec::new();
    let mut moved_down = 0;
    let mut taken_off = Money::ZERO;
    for row in order.rows.iter().filter(|row| row.kind != RowKind::Detail) {
        if row.kind == RowKind::Options {
            for discount in &discounts {
                let mut added = Row::summary(
                    row.sequence + moved_down,
                    RowKind::HelperDiscount,
                    labels::HELPER_DISCOUNT.to_owned(),
                    discount.amount,
                );
                // The type's name went in the shade column.
                added.item = Some(Item {
                    shade: discount.earnings_description.clone(),
                    tax1: false,
                    tax2: false,
                    ..Item::default()
                });
                rows.push(added);
                moved_down += 1;
                taken_off += discount.amount;
            }
        }
        let mut row = row.clone();
        row.sequence += moved_down;
        if row.kind == RowKind::Total {
            row.unit_total += taken_off;
        }
        rows.push(row);
    }
    Ok(rows)
}
