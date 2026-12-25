//! Campaign totals: what a year's campaigns sold, cost and left over,
//! and the amount due to the company that the representative types in
//! for each campaign.
//!
//! Ported from the Totals Due grid of `Av4_Totals.frm` and from
//! `Ms_CampaignTotals` in `Av4_ActiveReports.frm` (report 2, Campaign
//! Totals) with the `rptCampaignTotals` layout.

use rusqlite::{Connection, OptionalExtension, params};

use crate::campaign::Campaign;
use crate::db::Result;
use crate::money::Money;
use crate::text;

/// One line of figures on the Campaign Totals report, in the report's
/// column order.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Figures {
    /// "Order Count": the orders saved in the campaign.
    pub order_count: i64,
    /// "Sub Total": the items, before anything else.
    pub sub_total: Money,
    /// "Order Discounts": whole-order discounts, as negative amounts.
    pub order_discounts: Money,
    /// "Line Item Discounts": discounts on single lines, as negative
    /// amounts.
    pub line_item_discounts: Money,
    /// "Processing Charge".
    pub processing_charge: Money,
    /// "Special Charge": the charge or credit typed on an order, and the
    /// flat amount or flat percent surcharge.
    pub special_charge: Money,
    /// "Tax 1".
    pub tax_1: Money,
    /// "Tax 2".
    pub tax_2: Money,
    /// "Order Total": the orders' grand totals.
    pub order_total: Money,
    /// "Expenses": the campaign's expenses marked "Include Expense on
    /// Campaign Totals Report".
    pub expenses: Money,
    /// "Total Due": the amount due to the company, as typed on the
    /// Totals screen.
    pub due: Money,
}

impl Figures {
    /// "Profit": the order total less expenses and the amount due.
    #[must_use]
    pub fn profit(&self) -> Money {
        self.order_total - self.expenses - self.due
    }
}

/// One campaign's line on the report.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CampaignTotals {
    /// The campaign in the year, 1 to 30.
    pub number: u16,
    /// The campaign's figures.
    pub figures: Figures,
}

/// The report's heading: "Campaign Totals - 2007".
#[must_use]
pub fn report_title(year: u16) -> String {
    format!("Campaign Totals - {year}")
}

/// A year's campaigns in order, each with what its orders add up to.
///
/// A campaign is listed when it has a row in the totals table, which
/// every campaign of a year gets when the year is first used
/// ([`crate::db::ensure_year`]); a year never used lists nothing. Orders
/// marked as supplies are left out.
///
/// # Errors
///
/// Fails when the database cannot be read.
pub fn campaign_totals(db: &Connection, year: u16) -> Result<Vec<CampaignTotals>> {
    let mut statement = db.prepare(
        "SELECT t.campaign_number, t.due,
                COALESCE(o.order_count, 0), COALESCE(o.sub_total, 0),
                COALESCE(o.order_discounts, 0), COALESCE(o.line_item_discounts, 0),
                COALESCE(o.processing_charge, 0), COALESCE(o.special_charge, 0),
                COALESCE(o.tax_1, 0), COALESCE(o.tax_2, 0), COALESCE(o.order_total, 0),
                COALESCE(e.expenses, 0)
         FROM totals t
         LEFT JOIN (
             SELECT campaign_number,
                 SUM(kind = 'TOTAL') AS order_count,
                 SUM(CASE WHEN kind = 'SUBTOTAL' THEN unit_total END) AS sub_total,
                 SUM(CASE WHEN kind = 'DISCOUNT' THEN unit_total END) AS order_discounts,
                 SUM(CASE WHEN kind = 'LDISCOUNT2' THEN unit_total END) AS line_item_discounts,
                 SUM(CASE WHEN kind = 'CHARGE' THEN unit_total END) AS processing_charge,
                 SUM(CASE WHEN kind IN ('SPECIALCHG', 'FLATCHG') THEN unit_total END)
                     AS special_charge,
                 SUM(CASE WHEN kind = 'TAX' THEN unit_total END) AS tax_1,
                 SUM(CASE WHEN kind = 'TAX2' THEN unit_total END) AS tax_2,
                 SUM(CASE WHEN kind = 'TOTAL' THEN unit_total END) AS order_total
             FROM (
                 SELECT campaign_number, UPPER(internal_flag) AS kind, unit_total
                 FROM orders WHERE campaign_year = ?1 AND supplies = 0
             )
             GROUP BY campaign_number
         ) o ON o.campaign_number = t.campaign_number
         LEFT JOIN (
             SELECT campaign_number, SUM(amount) AS expenses
             FROM expenses WHERE campaign_year = ?1 AND include_flag <> 0
             GROUP BY campaign_number
         ) e ON e.campaign_number = t.campaign_number
         WHERE t.campaign_year = ?1
         ORDER BY t.campaign_number",
    )?;
    let money = |row: &rusqlite::Row<'_>, index| row.get(index).map(Money::from_raw);
    let rows = statement.query_map([year], |row| {
        Ok(CampaignTotals {
            number: row.get(0)?,
            figures: Figures {
                due: money(row, 1)?,
                order_count: row.get(2)?,
                sub_total: money(row, 3)?,
                order_discounts: money(row, 4)?,
                line_item_discounts: money(row, 5)?,
                processing_charge: money(row, 6)?,
                special_charge: money(row, 7)?,
                tax_1: money(row, 8)?,
                tax_2: money(row, 9)?,
                order_total: money(row, 10)?,
                expenses: money(row, 11)?,
            },
        })
    })?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

/// The report's last line: every column added down the year. Its profit
/// is its own order total less its expenses and amount due.
#[must_use]
pub fn year_total(rows: &[CampaignTotals]) -> Figures {
    rows.iter().fold(Figures::default(), |sum, row| {
        let add = row.figures;
        Figures {
            order_count: sum.order_count + add.order_count,
            sub_total: sum.sub_total + add.sub_total,
            order_discounts: sum.order_discounts + add.order_discounts,
            line_item_discounts: sum.line_item_discounts + add.line_item_discounts,
            processing_charge: sum.processing_charge + add.processing_charge,
            special_charge: sum.special_charge + add.special_charge,
            tax_1: sum.tax_1 + add.tax_1,
            tax_2: sum.tax_2 + add.tax_2,
            order_total: sum.order_total + add.order_total,
            expenses: sum.expenses + add.expenses,
            due: sum.due + add.due,
        }
    })
}

/// The amount due to the company for a campaign. Nothing when the
/// campaign's year has never been used.
///
/// # Errors
///
/// Fails when the database cannot be read.
pub fn amount_due(db: &Connection, campaign: Campaign) -> Result<Money> {
    let due: Option<i64> = db
        .query_row(
            "SELECT due FROM totals WHERE campaign_year = ?1 AND campaign_number = ?2",
            [campaign.year, campaign.number],
            |row| row.get(0),
        )
        .optional()?;
    Ok(Money::from_raw(due.unwrap_or(0)))
}

/// Saves the amount due to the company for a campaign. Returns `false`,
/// saving nothing, when the campaign has no totals row: the Totals
/// screen only edits the rows a year already has.
///
/// # Errors
///
/// Fails when the database cannot be written.
pub fn set_amount_due(db: &Connection, campaign: Campaign, due: Money) -> Result<bool> {
    let changed = db.execute(
        "UPDATE totals SET due = ?1 WHERE campaign_year = ?2 AND campaign_number = ?3",
        params![due.raw(), campaign.year, campaign.number],
    )?;
    Ok(changed > 0)
}

/// The Totals screen's grid: each campaign of the year and its amount
/// due, in campaign order.
///
/// # Errors
///
/// Fails when the database cannot be read.
pub fn amounts_due(db: &Connection, year: u16) -> Result<Vec<(u16, Money)>> {
    let mut statement = db.prepare(
        "SELECT campaign_number, due FROM totals
         WHERE campaign_year = ?1 ORDER BY campaign_number",
    )?;
    let rows = statement.query_map([year], |row| {
        Ok((row.get(0)?, Money::from_raw(row.get(1)?)))
    })?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

/// Reads what was typed into the grid's Amount Due cell. `None` when it
/// is not a number; the original beeped and kept the amount it had.
/// A dollar sign and thousands commas are allowed, as in "$1,234.50".
#[must_use]
pub fn typed_amount_due(typed: &str) -> Option<Money> {
    let plain: String = typed
        .trim()
        .chars()
        .filter(|c| *c != ',' && *c != '$')
        .collect();
    let digits = plain.strip_prefix(['-', '+']).unwrap_or(&plain);
    let is_number = digits.chars().any(|c| c.is_ascii_digit())
        && digits.chars().all(|c| c.is_ascii_digit() || c == '.')
        && digits.matches('.').count() <= 1;
    if is_number {
        text::typed_money(&plain)
    } else {
        None
    }
}
