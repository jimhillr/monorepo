//! The tables for programs (sparkhill decision 0002 items 6 and 7), in
//! Blue Eel's own D1 database through `product_db`.
//! `migrations/` makes them, and a test in
//! `../closing/tests.rs` keeps that true. Every column is named in
//! `../docs/privacy/learner-notice.toml`, and a test keeps that true too.

use product_db::{Column, Index, Kind, Table};

/// One program an adult made: which letters and words, and which
/// technique. It names no learner.
pub static PROGRAMS: Table = Table {
    name: "blue_eel_programs",
    columns: &[
        Column::new("program_id", Kind::Text),
        // The educator's or guardian's Auth0 `sub`.
        Column::owner("owner_sub", Kind::Text),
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

/// The program a learner's guardians set for them: one row a learner,
/// deleted with them, with the program, or when a guardian takes it off.
pub static LEARNER_PROGRAMS: Table = Table {
    name: "blue_eel_learner_programs",
    columns: &[
        Column::new("learner_id", Kind::Text),
        Column::new("program_id", Kind::Text),
        // The guardian who set it.
        Column::new("set_by", Kind::Text),
        Column::new("set_at", Kind::Integer),
    ],
    key: &["learner_id"],
    indexes: &[Index {
        name: "blue_eel_learner_programs_by_program",
        columns: &["program_id"],
    }],
};

/// The program an educator set for a learner shared with them: one row a
/// share, so each educator of a learner keeps their own. It goes with the
/// share (`crate::grants::practice::delete_where`), with the program, or
/// when the educator takes it off.
pub static GRANT_PROGRAMS: Table = Table {
    name: "blue_eel_grant_programs",
    columns: &[
        Column::new("grant_id", Kind::Text),
        Column::new("learner_id", Kind::Text),
        // The educator who set it.
        Column::new("grantee_sub", Kind::Text),
        // The guardian who approved the share.
        Column::new("guardian_sub", Kind::Text),
        Column::new("program_id", Kind::Text),
        Column::new("set_at", Kind::Integer),
    ],
    key: &["grant_id"],
    indexes: &[
        Index {
            name: "blue_eel_grant_programs_by_program",
            columns: &["program_id"],
        },
        Index {
            name: "blue_eel_grant_programs_by_learner",
            columns: &["learner_id"],
        },
    ],
};

/// Every table this module writes.
pub static ALL: [&Table; 3] = [&PROGRAMS, &LEARNER_PROGRAMS, &GRANT_PROGRAMS];
