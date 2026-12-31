//! When a product's admin last opened its people's feedback, so the
//! product can say how much is new since: one time for the product, never
//! who opened it. `feedback_manage` keeps it each time the page is opened.
//! A product that shows no count needs neither the table nor the mark.

use product_db::{Column, Insert, Kind, Op, Select, Table};
use serde::Deserialize;

use crate::FEEDBACK;

/// The one row [`SEEN`] holds.
const FEEDBACK_LIST: &str = "feedback";

/// When each list was last opened.
pub static SEEN: Table = Table {
    name: "feedback_seen",
    columns: &[
        Column::new("list", Kind::Text),
        // Unix milliseconds, like `feedback.created_at`.
        Column::new("opened_at", Kind::Integer),
    ],
    key: &["list"],
    indexes: &[],
};

/// The SQL a product commits as a D1 migration for [`SEEN`].
///
/// # Errors
/// Never for this table; the type is `product_db`'s.
pub fn migration() -> Result<String, product_db::Error> {
    product_db::migration(&[&SEEN])
}

/// The feedback list was opened at `now_ms`. Take the time before reading
/// the list, so what comes in meanwhile still counts as new.
#[must_use]
pub fn opened(now_ms: i64) -> Insert {
    Insert::row(&SEEN)
        .value("list", FEEDBACK_LIST)
        .value("opened_at", now_ms)
        .or_update(&["opened_at"])
}

/// When the feedback list was last opened, as an [`OpenedAt`]; no row when
/// it never was.
#[must_use]
pub fn last_opened() -> Select {
    Select::all(&SEEN)
        .columns(&["opened_at"])
        .filter("list", Op::Eq, FEEDBACK_LIST)
        .limit(1)
}

/// A row [`last_opened`] finds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub struct OpenedAt {
    pub opened_at: i64,
}

/// The feedback sent since the list was last opened: all of it when it
/// never was. Add `.count()` for how much.
#[must_use]
pub fn since(last: Option<OpenedAt>) -> Select {
    let all = Select::all(&FEEDBACK);
    match last {
        Some(last) => all.filter("created_at", Op::Ge, last.opened_at),
        None => all,
    }
}

#[cfg(test)]
mod tests;
