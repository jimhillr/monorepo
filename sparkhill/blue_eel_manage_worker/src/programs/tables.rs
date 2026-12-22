//! The tables for programs (sparkhill decision 0002 items 6 and 7), in
//! Blue Eel's own D1 database through `product_db`.
//! `migrations/0012_blue_eel_programs.sql` is [`migration`], and a test
//! keeps the two equal. Every column is named in
//! `../docs/privacy/learner-notice.toml`, and a test keeps that true too.

use product_db::{Column, Index, Kind, Table};

/// One program an adult made: which letters and words, and which
/// technique. It names no learner.
pub static PROGRAMS: Table = Table {
    name: "blue_eel_programs",
    columns: &[
        Column::new("program_id", Kind::Text),
        // The educator's or guardian's Auth0 `sub`.
        Column::new("owner_sub", Kind::Text),
        Column::new("name", Kind::Text),
        // The letters and words, comma separated, in order.
        Column::new("practice", Kind::Text),
        // `Tracing`, `Pattern`, `Freeform`, or empty.
        Column::new("technique", Kind::Text),
        Column::new("made_at", Kind::Integer),
        Column::new("changed_at", Kind::Integer),
    ],
    key: &["program_id"],
    indexes: &[Index {
        name: "blue_eel_programs_by_owner",
        columns: &["owner_sub"],
    }],
};

/// Which program a learner practices: one row a learner, deleted with
/// them, with the program, or when an adult takes it off.
pub static LEARNER_PROGRAMS: Table = Table {
    name: "blue_eel_learner_programs",
    columns: &[
        Column::new("learner_id", Kind::Text),
        Column::new("program_id", Kind::Text),
        // The guardian, or the educator whose grant let them.
        Column::new("set_by", Kind::Text),
        Column::new("set_at", Kind::Integer),
    ],
    key: &["learner_id"],
    indexes: &[Index {
        name: "blue_eel_learner_programs_by_program",
        columns: &["program_id"],
    }],
};

/// Every table this module writes.
pub static ALL: [&Table; 2] = [&PROGRAMS, &LEARNER_PROGRAMS];

/// The migration that makes the program tables (`0012`).
///
/// # Errors
///
/// A table `product_db` refuses.
pub fn migration() -> Result<String, product_db::Error> {
    product_db::migration(&ALL)
}
