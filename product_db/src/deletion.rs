//! Soft delete, **Keep my account** and the daily sweep
//! ([risk decision 0004](../../risk/docs/decisions/0004-self-serve-data-deletion.md),
//! PRIV-301 to PRIV-303).
//!
//! A table with an owner column ([`crate::Column::owner`]) gets a
//! `deleted_at` column from [`crate::migration`]. When a person deletes,
//! [`soft_delete`] sets it on every row they own and writes a deletion
//! record, in one batch: from then on every [`crate::Select`] leaves
//! their rows out. [`undo`] brings everything back. [`erase`] deletes the
//! rows for good once the record is due (90 days on, or at once after
//! **Erase now instead**), and keeps only the record: a random ID, a
//! one-way hash of the owner so a restore can delete them again, and the
//! dates.
//!
//! Times are unix milliseconds, as in [`crate::budget::day`].

use crate::batch::Write;
use crate::error::Error;
use crate::query::{Delete, Insert, Op, Order, Select, Update};
use crate::requests::{self, Shape};
use crate::schema::{Column, DELETED_AT, Index, Kind, Table};
use crate::value::Value;

/// Days a person has to change their mind (PRIV-302).
pub const UNDO_DAYS: u64 = 90;

const MS_PER_DAY: u64 = 86_400_000;

/// The deletion records. Only the library writes them.
pub(crate) static DELETIONS: Table = Table {
    name: "product_db_deletions",
    columns: &[
        // Random, made by the caller; never the account ID.
        Column::new("id", Kind::Text),
        // The account ID while the delete can be undone; NULL once erased.
        Column::optional("owner", Kind::Text),
        // SHA-256 of the account ID, kept so a restore can erase it again.
        Column::new("owner_hash", Kind::Text),
        Column::new("requested_at", Kind::Integer),
        Column::new("erase_at", Kind::Integer),
        Column::optional("erased_at", Kind::Integer),
    ],
    key: &["id"],
    indexes: &[
        Index {
            name: "product_db_deletions_by_owner",
            columns: &["owner"],
        },
        Index {
            name: "product_db_deletions_due",
            columns: &["erase_at"],
        },
    ],
};

/// The deletion records, in every [`crate::migration`] with an owned
/// table. One record per owner at a time: erased records have no owner.
pub const MIGRATION: &str = "CREATE TABLE IF NOT EXISTS product_db_deletions (\n  \
    id TEXT NOT NULL,\n  \
    owner TEXT,\n  \
    owner_hash TEXT NOT NULL,\n  \
    requested_at INTEGER NOT NULL,\n  \
    erase_at INTEGER NOT NULL,\n  \
    erased_at INTEGER,\n  \
    PRIMARY KEY (id)\n\
    );\n\
    CREATE UNIQUE INDEX IF NOT EXISTS product_db_deletions_by_owner ON product_db_deletions (owner);\n\
    CREATE INDEX IF NOT EXISTS product_db_deletions_due ON product_db_deletions (erase_at);\n";

/// When a soft-deleted owner is erased.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Erase {
    /// [`UNDO_DAYS`] after the request, unless they undo first.
    AfterUndoWindow,
    /// At the next sweep: **Erase now instead**, and children's profiles
    /// (PRIV-305).
    Now,
}

/// A delete waiting for the sweep, as [`pending`] reads it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pending {
    pub id: String,
    pub requested_at: u64,
    pub erase_at: u64,
}

/// What one sweep did.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Swept {
    /// Owners erased.
    pub erased: u32,
    /// It stopped early to leave the product half its daily budget; the
    /// rest wait for tomorrow's sweep.
    pub stopped_for_budget: bool,
}

/// Hides everything `owner` has in `tables` and records the request, as
/// one write. Call [`pending`] first: a second request for an owner who
/// already has one is refused by the database (use [`erase_now`]).
/// `id` is a fresh random ID; it is the only name the record keeps.
///
/// `owner`'s open requests are deleted outright, so [`undo`] never puts one
/// back ([standards decision 0056](../../standards/docs/decisions/0056-account-ids-not-emails.md)).
/// A request table whose rows go when they close can be listed too, though
/// it has no owner column.
///
/// # Errors
///
/// [`Error::BadTable`] for a table with no owner column, or a write that
/// can't be built.
pub fn soft_delete(
    tables: &[&'static Table],
    owner: &str,
    id: &str,
    now_ms: u64,
    erase: Erase,
) -> Result<Vec<Write>, Error> {
    let erase_at = match erase {
        Erase::AfterUndoWindow => now_ms.saturating_add(UNDO_DAYS * MS_PER_DAY),
        Erase::Now => now_ms,
    };
    let mut writes: Vec<Write> = vec![
        Insert::row(&DELETIONS)
            .value("id", id)
            .value("owner", owner)
            .value("owner_hash", owner_hash(owner))
            .value("requested_at", int(now_ms))
            .value("erase_at", int(erase_at))
            .into(),
    ];
    for &table in tables {
        if holds_requests(table) {
            writes.extend(requests::cancel(&[table], owner)?);
        }
        if only_open(table) {
            continue;
        }
        writes.push(
            Update::library(table)
                .set(DELETED_AT, int(now_ms))
                .filter(owner_of(table)?, Op::Eq, owner)
                .filter(DELETED_AT, Op::IsNull, Value::Null)
                .into(),
        );
    }
    Ok(writes)
}

/// **Keep my account**: brings back everything `owner` has in `tables`
/// and drops the request. Does nothing once they are erased.
///
/// # Errors
///
/// [`Error::BadTable`] for a table with no owner column.
pub fn undo(tables: &[&'static Table], owner: &str) -> Result<Vec<Write>, Error> {
    let mut writes: Vec<Write> = vec![
        Delete::rows(&DELETIONS)
            .filter("owner", Op::Eq, owner)
            .filter("erased_at", Op::IsNull, Value::Null)
            .into(),
    ];
    for &table in tables.iter().filter(|t| !only_open(t)) {
        writes.push(
            Update::library(table)
                .set(DELETED_AT, Value::Null)
                .filter(owner_of(table)?, Op::Eq, owner)
                .into(),
        );
    }
    Ok(writes)
}

/// **Erase now instead**: makes `owner`'s waiting request due at the next
/// sweep.
#[must_use]
pub fn erase_now(owner: &str, now_ms: u64) -> Vec<Write> {
    vec![
        Update::rows(&DELETIONS)
            .set("erase_at", int(now_ms))
            .filter("owner", Op::Eq, owner)
            .filter("erased_at", Op::IsNull, Value::Null)
            .into(),
    ]
}

/// `owner`'s waiting request, if any: columns `id`, `requested_at` and
/// `erase_at`. When it has a row, sign-in shows only **Keep my account**.
#[must_use]
pub fn pending(owner: &str) -> Select {
    Select::all(&DELETIONS)
        .columns(&["id", "requested_at", "erase_at"])
        .filter("owner", Op::Eq, owner)
        .filter("erased_at", Op::IsNull, Value::Null)
        .limit(1)
}

/// Up to `limit` requests due at `now_ms`, oldest first: columns `id` and
/// `owner`.
#[must_use]
pub fn due(now_ms: u64, limit: u32) -> Select {
    Select::all(&DELETIONS)
        .columns(&["id", "owner"])
        .filter("erased_at", Op::IsNull, Value::Null)
        .filter("erase_at", Op::Le, int(now_ms))
        .order_by("erase_at", Order::Asc)
        .limit(limit)
}

/// Erases every row `owner` has in `tables`, deleted or not, and strips
/// the account ID from record `id`, as one write.
///
/// # Errors
///
/// [`Error::BadTable`] for a table with no owner column.
pub fn erase(
    tables: &[&'static Table],
    id: &str,
    owner: &str,
    now_ms: u64,
) -> Result<Vec<Write>, Error> {
    let mut writes = Vec::with_capacity(tables.len() + 1);
    for &table in tables {
        if only_open(table) {
            writes.extend(requests::cancel(&[table], owner)?);
            continue;
        }
        writes.push(
            Delete::rows(table)
                .filter(owner_of(table)?, Op::Eq, owner)
                .into(),
        );
    }
    writes.push(
        Update::rows(&DELETIONS)
            .set("owner", Value::Null)
            .set("erased_at", int(now_ms))
            .filter("id", Op::Eq, id)
            .into(),
    );
    Ok(writes)
}

/// Whether the sweep may erase another owner: it uses at most half the
/// product's daily budget of rows written, so the product's own writes
/// never stop for it.
#[must_use]
pub fn sweep_may_continue(written_today: u64, budget: u64) -> bool {
    written_today < budget / 2
}

/// The SHA-256 of an account ID, in lowercase hex: what a deletion record
/// keeps once the owner is erased, so a restore can find their rows in a
/// backup and erase them again (PRIV-402) without keeping the ID itself.
#[must_use]
pub fn owner_hash(owner: &str) -> String {
    use sha2::{Digest, Sha256};
    use std::fmt::Write as _;
    Sha256::digest(owner.as_bytes())
        .iter()
        .fold(String::with_capacity(64), |mut hex, byte| {
            let _ = write!(hex, "{byte:02x}");
            hex
        })
}

/// Whether `table` holds requests, which name who asked.
fn holds_requests(table: &Table) -> bool {
    Shape::of(table).is_some_and(|shape| !shape.invitation)
}

/// Whether every row of `table` is an open request, which a delete ends for
/// good: closed ones are gone, and there is no owner to hide them by.
fn only_open(table: &Table) -> bool {
    holds_requests(table) && table.owner().is_none()
}

fn owner_of(table: &Table) -> Result<&'static str, Error> {
    table.owner().ok_or_else(|| Error::BadTable {
        table: table.name.to_owned(),
        message: "has no owner column, so it can't be soft deleted".to_owned(),
    })
}

fn int(n: u64) -> Value {
    Value::Int(i64::try_from(n).unwrap_or(i64::MAX))
}
