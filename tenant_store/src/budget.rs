//! Each tenant's daily budget of rows written (decision 0021 item 4).
//!
//! Every write batch starts with a charge to the tenant's row in
//! `tenant_usage` for today (UTC). The table's `CHECK` refuses a charge
//! that takes `rows_written` past `budget`, and D1 runs a batch as one
//! transaction, so a refused charge keeps nothing of the batch. One
//! product can then use at most its share of D1's free 100,000 rows a day.

use crate::Tenant;
use crate::error::Error;
use crate::query::Params;
use crate::schema::Table;
use crate::scope::{Scope, Statement};
use crate::value::Value;

/// Rows a tenant may write a day: `d1_products_rows_written_per_day` in
/// `standards/radar/limits.toml`, which a test keeps this in step with.
/// Only Jim raises it.
pub const ROWS_WRITTEN_PER_DAY: u64 = 10_000;

/// Bytes a tenant may keep: `d1_products_storage_bytes` in
/// `standards/radar/limits.toml`. Not enforced here (D1 reports only the
/// whole database's size); past it, the product moves to its own database
/// (decision 0021 item 5).
pub const STORAGE_BYTES: u64 = 100 * 1024 * 1024;

/// The usage table, in every [`crate::migration`].
pub const MIGRATION: &str = "CREATE TABLE IF NOT EXISTS tenant_usage (\n  \
    tenant TEXT NOT NULL,\n  \
    day INTEGER NOT NULL,\n  \
    rows_written INTEGER NOT NULL,\n  \
    budget INTEGER NOT NULL,\n  \
    PRIMARY KEY (tenant, day),\n  \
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
/// Never for a valid tenant; a failed scope check otherwise.
pub fn charge(scope: &Scope, day: u64, rows: u64, budget: u64) -> Result<Statement, Error> {
    scope.build(|p: &mut Params| {
        let day = p.push(int(day));
        let rows = p.push(int(rows));
        let budget = p.push(int(budget));
        Ok(format!(
            "INSERT INTO tenant_usage (tenant, day, rows_written, budget) \
             VALUES (?1, {day}, {rows}, {budget}) \
             ON CONFLICT (tenant, day) DO UPDATE SET \
             rows_written = rows_written + excluded.rows_written, budget = excluded.budget"
        ))
    })
}

/// Adds rows a batch wrote beyond its charge (an update or delete that
/// touched several rows), up to the budget, so the next write sees them.
///
/// # Errors
///
/// Never for a valid tenant; a failed scope check otherwise.
pub fn top_up(scope: &Scope, day: u64, rows: u64) -> Result<Statement, Error> {
    scope.build(|p: &mut Params| {
        let rows = p.push(int(rows));
        let day = p.push(int(day));
        Ok(format!(
            "UPDATE tenant_usage SET rows_written = MIN(budget, rows_written + {rows}) \
             WHERE tenant = ?1 AND day = {day}"
        ))
    })
}

/// Today's rows written, as `n`.
///
/// # Errors
///
/// Never for a valid tenant; a failed scope check otherwise.
pub fn used(scope: &Scope, day: u64) -> Result<Statement, Error> {
    scope.build(|p: &mut Params| {
        let day = p.push(int(day));
        Ok(format!(
            "SELECT rows_written AS n FROM tenant_usage WHERE tenant = ?1 AND day = {day}"
        ))
    })
}

/// [`Error::OverBudget`] when the database refused the charge, else the
/// database's error.
#[must_use]
pub fn refused(tenant: &Tenant, budget: u64, message: &str) -> Error {
    if message.contains(REFUSED) {
        Error::OverBudget {
            tenant: tenant.to_string(),
            budget,
        }
    } else {
        Error::Database {
            message: message.to_owned(),
        }
    }
}

fn int(n: u64) -> Value {
    Value::Int(i64::try_from(n).unwrap_or(i64::MAX))
}
