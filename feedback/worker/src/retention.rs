//! How long feedback is kept (PRIV-307): [`KEEP_DAYS`], then a daily sweep
//! deletes it. The rules are plain Rust, so `cargo test` checks them; with
//! the `worker` feature, `sweep_feedback` runs them from a product's
//! scheduled handler.

use product_db::{Delete, Op, Order, Select};
use serde::Deserialize;

use crate::FEEDBACK;

/// Days feedback is kept, every product's "about 2 years" (Jim,
/// 2026-12-24: "We need plenty of time to incorporate it").
pub const KEEP_DAYS: u32 = 2 * 365;

/// The most feedback one step reads and deletes, so a step spends little
/// of the database's day.
pub const PAGE: u32 = 200;

/// The database's rows written in a UTC day past which the sweep stops
/// until its next run: half of `product_db`'s daily budget, so deleting
/// old feedback never stops the product's own writes.
pub const ROWS_PER_DAY: u64 = product_db::budget::ROWS_WRITTEN_PER_DAY / 2;

const DAY_MS: i64 = 86_400_000;

/// A shorter time a product's privacy page once promised, which stands for
/// what was sent while it did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OlderPromise {
    /// Days it said feedback is kept.
    pub days: u32,
    /// Feedback sent before this was sent under it, in Unix milliseconds.
    pub until_ms: i64,
}

/// When feedback was sent, in Unix milliseconds, from [`expired`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub struct SentAt {
    pub created_at: i64,
}

/// The time (Unix milliseconds) before which all feedback is too old at
/// `now_ms`: [`KEEP_DAYS`] back, or the older promise's days back for what
/// was sent under it.
#[must_use]
pub fn kept_since(now_ms: i64, older: Option<OlderPromise>) -> i64 {
    let since = now_ms - i64::from(KEEP_DAYS) * DAY_MS;
    older.map_or(since, |older| {
        let promised = now_ms - i64::from(older.days) * DAY_MS;
        since.max(promised.min(older.until_ms))
    })
}

/// The oldest feedback that is too old at `now_ms` ([`kept_since`]), at
/// most [`PAGE`] of it, oldest first.
#[must_use]
pub fn expired(now_ms: i64, older: Option<OlderPromise>) -> Select {
    Select::all(&FEEDBACK)
        .columns(&["created_at"])
        .filter("created_at", Op::Lt, kept_since(now_ms, older))
        .order_by("created_at", Order::Asc)
        .limit(PAGE)
}

/// Deletes all feedback sent up to and including `last`, the newest that
/// [`expired`] found.
#[must_use]
pub fn delete_through(last: SentAt) -> Delete {
    Delete::rows(&FEEDBACK).filter("created_at", Op::Le, last.created_at)
}

#[cfg(test)]
mod tests;
