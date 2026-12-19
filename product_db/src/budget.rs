//! The product's daily budget of rows written (decision 0021 item 4).
//!
//! D1's free 100,000 rows written a day are counted over the whole
//! account, so one spammed product could stop every other product's
//! writes until midnight UTC. Every write batch here starts with a charge
//! to today's row in the product's usage table. The table's `CHECK`
//! refuses a charge that takes `rows_written` past `budget`, and D1 runs a
//! batch as one transaction, so a refused charge keeps nothing.

use crate::error::Error;
use crate::query::Params;
use crate::schema::Table;
use crate::statement::Statement;
use crate::value::Value;

/// Rows a product may write a day: `d1_product_rows_written_per_day` in
/// `standards/radar/limits.toml`, which a test keeps this in step with.
/// Only Jim raises it.
pub const ROWS_WRITTEN_PER_DAY: u64 = 10_000;

/// The usage table's name, which a product's own tables can't take.
pub const USAGE_TABLE: &str = "product_db_usage";

/// The usage table, in every [`crate::migration`].
pub const MIGRATION: &str = "CREATE TABLE IF NOT EXISTS product_db_usage (\n  \
    day INTEGER PRIMARY KEY,\n  \
    rows_written INTEGER NOT NULL,\n  \
    budget INTEGER NOT NULL,\n  \
    CHECK (rows_written <= budget)\n\
    );\n";

/// What D1 and SQLite say when the `CHECK` refuses a charge.
const REFUSED: &str = "CHECK constraint failed";

const MS_PER_DAY: u64 = 86_400_000;

/// The UTC day number of `unix_ms`, when D1's daily limits reset.
#[must_use]
pub fn day(unix_ms: u64) -> u64 {
    unix_ms / MS_PER_DAY
}

/// Rows D1 counts for writing one row of `table`: the row and one per
/// index (D1 counts an index write as a row written).
#[must_use]
pub fn rows_per_write(table: &Table) -> u64 {
    1 + table.indexes.len() as u64
}

/// Charges `rows` to today's usage; the first statement of every write
/// batch.
///
/// # Errors
///
/// Never; the statement is fixed.
pub fn charge(day: u64, rows: u64, budget: u64) -> Result<Statement, Error> {
    Statement::build(|p: &mut Params| {
        let day = p.push(int(day));
        let rows = p.push(int(rows));
        let budget = p.push(int(budget));
        Ok(format!(
            "INSERT INTO {USAGE_TABLE} (day, rows_written, budget) VALUES ({day}, {rows}, {budget}) \
             ON CONFLICT (day) DO UPDATE SET \
             rows_written = rows_written + excluded.rows_written, budget = excluded.budget"
        ))
    })
}

/// Adds rows a batch wrote beyond its charge (an update or delete that
/// touched several rows), up to the budget, so the next write sees them.
///
/// # Errors
///
/// Never; the statement is fixed.
pub fn top_up(day: u64, rows: u64) -> Result<Statement, Error> {
    Statement::build(|p: &mut Params| {
        let rows = p.push(int(rows));
        let day = p.push(int(day));
        Ok(format!(
            "UPDATE {USAGE_TABLE} SET rows_written = MIN(budget, rows_written + {rows}) \
             WHERE day = {day}"
        ))
    })
}

/// Today's rows written, as `n`.
///
/// # Errors
///
/// Never; the statement is fixed.
pub fn used(day: u64) -> Result<Statement, Error> {
    Statement::build(|p: &mut Params| {
        let day = p.push(int(day));
        Ok(format!(
            "SELECT rows_written AS n FROM {USAGE_TABLE} WHERE day = {day}"
        ))
    })
}

/// [`Error::OverBudget`] when the database refused the charge, else the
/// database's error.
#[must_use]
pub fn refused(budget: u64, message: &str) -> Error {
    if message.contains(REFUSED) {
        Error::OverBudget { budget }
    } else {
        Error::Database {
            message: message.to_owned(),
        }
    }
}

fn int(n: u64) -> Value {
    Value::Int(i64::try_from(n).unwrap_or(i64::MAX))
}
