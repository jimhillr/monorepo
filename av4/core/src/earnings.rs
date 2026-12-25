//! Earnings: what the representative made on what was sold.
//!
//! Every item on an order carries an earnings type (a letter or digit,
//! such as R for "Regular Items"). Each type has its own table of up to
//! fifteen sales levels, with the percent earned at each. One sales total
//! for the chosen campaign picks the level in every type's table, and a
//! type's earnings are that percent of the type's own sales.
//!
//! Ported from `Ms_Earnings` in `Av4_ActiveReports.frm` (report 11,
//! Earnings) and the `rptEarnings` layout.

use rusqlite::{Connection, OptionalExtension, params};

use crate::db::Result;
use crate::money::Money;

/// How many sales levels an earnings type has room for.
pub const LEVELS: usize = 15;

/// What the report calls a type that items carry but the earnings table
/// does not have.
pub const MISSING_DESCRIPTION: &str = "Missing Description";

/// One earnings type from Options.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EarningsType {
    /// The type's letter or digit.
    pub code: String,
    /// The type's sales count toward the sales total that picks levels.
    pub in_sales_total: bool,
    /// What the type is called, such as "Regular Items".
    pub description: String,
    /// Each level's sales amount and the percent earned up to it, in the
    /// table's order. Unused levels are zero.
    pub levels: [(Money, Money); LEVELS],
}

impl EarningsType {
    /// The percent earned when the sales total is `sales_total`: that of
    /// the first level the total is less than or equal to, or nothing
    /// when the total is over every level.
    #[must_use]
    pub fn percent_at(&self, sales_total: Money) -> Money {
        self.levels
            .iter()
            .find(|(level, _)| sales_total <= *level)
            .map_or(Money::ZERO, |(_, percent)| *percent)
    }
}

/// Reads one earnings type. `None` when Options has no such type.
///
/// # Errors
///
/// Fails when the database cannot be read.
pub fn earnings_type(db: &Connection, code: &str) -> Result<Option<EarningsType>> {
    let columns: String = (1..=LEVELS)
        .map(|n| format!(", level_{n}, percent_{n}"))
        .collect();
    let found = db
        .query_row(
            &format!(
                "SELECT type_code, include_in_sales_total, description{columns}
                 FROM earnings WHERE type_code = ?1 COLLATE NOCASE"
            ),
            [code],
            |row| {
                let mut levels = [(Money::ZERO, Money::ZERO); LEVELS];
                for (index, level) in levels.iter_mut().enumerate() {
                    *level = (
                        Money::from_raw(row.get(3 + index * 2)?),
                        Money::from_raw(row.get(4 + index * 2)?),
                    );
                }
                Ok(EarningsType {
                    code: row.get(0)?,
                    in_sales_total: row.get::<_, String>(1)?.eq_ignore_ascii_case("Y"),
                    description: row.get(2)?,
                    levels,
                })
            },
        )
        .optional()?;
    Ok(found)
}

/// Whose orders the earnings are for: the report's "Business Helper"
/// list.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Helpers {
    /// "All Customers".
    #[default]
    All,
    /// "Customers Without A Helper Assigned".
    WithoutHelper,
    /// "Customers With a Helper Assigned".
    WithHelper,
    /// The customers of one business helper, by the helper's customer
    /// number.
    Helper(i64),
}

/// What the Earnings report was asked for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Selection {
    /// The campaign year, or `None` for "All".
    pub year: Option<u16>,
    /// The campaign in the year, or `None` for "All".
    pub campaign: Option<u16>,
    /// "Include Returns" is ticked: lines with a negative total count.
    /// Unticked, only lines over nothing do.
    pub include_returns: bool,
    /// Whose orders to count.
    pub helpers: Helpers,
}

impl Selection {
    /// The report's second heading: "Campaign 5 - Year 2007", or
    /// "Campaign All - Year All".
    #[must_use]
    pub fn title(&self) -> String {
        let or_all = |chosen: Option<u16>| chosen.map_or("All".to_owned(), |n| n.to_string());
        format!(
            "Campaign {} - Year {}",
            or_all(self.campaign),
            or_all(self.year)
        )
    }

    /// The `WHERE` conditions both sums share, after the row kind.
    fn conditions(&self) -> String {
        let mut sql = String::from(" AND backorder_flag <> 'P' COLLATE NOCASE");
        if let Some(year) = self.year {
            sql.push_str(&format!(" AND campaign_year = {year}"));
        }
        if let Some(campaign) = self.campaign {
            sql.push_str(&format!(" AND campaign_number = {campaign}"));
        }
        if !self.include_returns {
            sql.push_str(" AND unit_total > 0");
        }
        match self.helpers {
            Helpers::All => {}
            Helpers::WithoutHelper => sql.push_str(" AND business_helper_number = 0"),
            Helpers::WithHelper => sql.push_str(" AND business_helper_number > 0"),
            Helpers::Helper(number) => {
                sql.push_str(&format!(" AND business_helper_number = {number}"));
            }
        }
        sql
    }
}

/// One line of the Earnings report: an earnings type.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    /// The type's letter or digit, as the items carry it.
    pub type_code: String,
    /// The type's name, or "Missing Description" when Options has no
    /// such type.
    pub description: String,
    /// The item totals of this type ("Total").
    pub sales: Money,
    /// The percent the sales total reached in this type's table
    /// ("Percentage").
    pub percent: Money,
    /// The percent of the sales, to the cent ("Earnings").
    pub earnings: Money,
}

/// The Earnings report's figures.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Earnings {
    /// The item totals of every type marked "include in sales total".
    /// This one amount picks the level in each type's table.
    pub sales_total: Money,
    /// A line for each earnings type that items were sold in, in type
    /// order.
    pub lines: Vec<Line>,
}

impl Earnings {
    /// The last line's "Total": every line's sales, whether or not its
    /// type counts toward [`Earnings::sales_total`].
    #[must_use]
    pub fn total_sales(&self) -> Money {
        self.lines.iter().map(|line| line.sales).sum()
    }

    /// The last line's "Earnings": every line's earnings.
    #[must_use]
    pub fn total_earnings(&self) -> Money {
        self.lines.iter().map(|line| line.earnings).sum()
    }

    /// The sentence under the last line saying which total picked the
    /// percents.
    #[must_use]
    pub fn range_message(&self) -> String {
        format!(
            "The Unit Total of all orders is  {}.  This amount was used to retrieve \
             the correct percentage for each Earnings Type.",
            self.sales_total.dollars()
        )
    }
}

/// Works out earnings for the chosen campaign, year and customers.
///
/// Only item rows count, and never one whose back order flag is P.
/// A type that items carry but Options does not have is listed with
/// "Missing Description" and earns nothing.
///
/// Earnings are rounded as the original rounded them: see `earned` below.
///
/// # Errors
///
/// Fails when the database cannot be read.
pub fn earnings(db: &Connection, selection: &Selection) -> Result<Earnings> {
    let conditions = selection.conditions();
    let sales_total = Money::from_raw(db.query_row(
        &format!(
            "SELECT COALESCE(SUM(unit_total), 0) FROM orders
             WHERE internal_flag = 'DETAIL' COLLATE NOCASE{conditions}
               AND earnings_flag COLLATE NOCASE IN (
                   SELECT type_code FROM earnings
                   WHERE include_in_sales_total = 'Y' COLLATE NOCASE)"
        ),
        [],
        |row| row.get(0),
    )?);

    let mut by_type = db.prepare(&format!(
        "SELECT MIN(earnings_flag), SUM(unit_total) FROM orders
         WHERE internal_flag = 'DETAIL' COLLATE NOCASE{conditions}
         GROUP BY earnings_flag COLLATE NOCASE
         ORDER BY earnings_flag COLLATE NOCASE"
    ))?;
    let sold = by_type.query_map(params![], |row| {
        Ok((row.get::<_, String>(0)?, Money::from_raw(row.get(1)?)))
    })?;

    let mut lines = Vec::new();
    for entry in sold {
        let (type_code, sales) = entry?;
        let (description, percent) = match earnings_type(db, &type_code)? {
            Some(known) => {
                let percent = known.percent_at(sales_total);
                (known.description, percent)
            }
            None => (MISSING_DESCRIPTION.to_owned(), Money::ZERO),
        };
        lines.push(Line {
            type_code,
            description,
            sales,
            percent,
            earnings: earned(sales, percent),
        });
    }
    Ok(Earnings { sales_total, lines })
}

/// `Round((percent / 100) * sales, 2)`, as the original wrote it. The
/// division makes the percent a binary `Double`, so the whole sum is done
/// in binary and `Round` is given the binary result: 35% of 123.30 is
/// 43.155 on paper and comes out a hair under, so it goes to 43.15 where
/// the even cent would be 43.16.
#[expect(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    reason = "the old program lost the same digits; amounts here are far below 2^53"
)]
fn earned(sales: Money, percent: Money) -> Money {
    let double = |amount: Money| amount.raw() as f64 / 10_000.0;
    let earnings = (double(percent) / 100.0) * double(sales);
    Money::from_cents((earnings * 100.0).round_ties_even() as i64)
}
