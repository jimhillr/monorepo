//! The tracing tables in Blue Eel's own D1 database, declared for
//! `product_db` (decision 0021). `migrations/` makes them, and a test in
//! `../closing/tests.rs` keeps the two equal.

use product_db::{Column, Index, Kind, Table};

/// One uploaded tracing (plan section 6): an adult's own, with no name.
pub static TRACINGS: Table = Table {
    name: "blue_eel_tracings",
    columns: &[
        // The SHA-256 of `file`: the same tracing uploaded twice is one row.
        Column::new("id", Kind::Text),
        // The lettering version's key, `v2`.
        Column::new("version", Kind::Text),
        Column::new("aligned", Kind::Integer),
        // The letter or word traced.
        Column::new("expression", Kind::Text),
        Column::new("technique", Kind::Text),
        // `right` or `wrong`, and why a wrong one is.
        Column::new("label", Kind::Text),
        Column::optional("reason", Kind::Text),
        // The checked tracing, one JSON line as `tracing/tracings/` keeps it.
        Column::new("file", Kind::Text),
        Column::owner("uploaded_by", Kind::Text),
        Column::new("at", Kind::Integer),
        // `new`; `taken_up` is unused since Jim kept tracings out of the
        // repo (2026-12-15).
        Column::new("state", Kind::Text),
    ],
    key: &["id"],
    indexes: &[
        Index {
            name: "blue_eel_tracings_by_time",
            columns: &["at"],
        },
        Index {
            name: "blue_eel_tracings_by_uploader",
            columns: &["uploaded_by"],
        },
    ],
};

/// Every change to the tracings, append-only: triggers in the migration
/// refuse an update or delete.
pub static HISTORY: Table = Table {
    name: "blue_eel_tracings_history",
    columns: &[
        Column::new("id", Kind::Text),
        Column::new("at", Kind::Integer),
        Column::new("actor_sub", Kind::Text),
        Column::new("tracing_id", Kind::Text),
        // `uploaded`.
        Column::new("change", Kind::Text),
    ],
    key: &["id"],
    indexes: &[Index {
        name: "blue_eel_tracings_history_by_tracing",
        columns: &["tracing_id"],
    }],
};
