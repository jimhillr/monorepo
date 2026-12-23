//! The tables for schools (sparkhill decision 0002 item 6, decision 0006
//! item 10; rights phase 6), in Blue Eel's own D1 database through
//! `product_db`. `migrations/0017_blue_eel_schools.sql` is [`migration`],
//! and a test keeps the two equal. Every column is named in
//! `../docs/privacy/learner-notice.toml`, and a test keeps that true too.

use product_db::{Column, Index, Kind, Table};

/// A school an educator acts for: its name and the school terms
/// (`../docs/privacy/school-notice.toml`) the educator agreed to for it.
pub static SCHOOLS: Table = Table {
    name: "blue_eel_schools",
    columns: &[
        Column::new("school_id", Kind::Text),
        Column::new("name", Kind::Text),
        // The educator's Auth0 `sub`.
        Column::new("made_by", Kind::Text),
        Column::new("made_at", Kind::Integer),
        // The school notice version agreed to, and when.
        Column::new("terms", Kind::Integer),
        Column::new("agreed_at", Kind::Integer),
    ],
    key: &["school_id"],
    indexes: &[],
};

/// Who may act for each school (`school#educator` in
/// `../authz/schema.zed`): the educator who added it and any teacher who
/// joined with an invitation from one of them ([`super::educators`]), each
/// agreeing its terms.
pub static SCHOOL_EDUCATORS: Table = Table {
    name: "blue_eel_school_educators",
    columns: &[
        Column::new("school_id", Kind::Text),
        Column::new("educator_sub", Kind::Text),
        Column::new("since", Kind::Integer),
    ],
    key: &["school_id", "educator_sub"],
    indexes: &[Index {
        name: "blue_eel_school_educators_by_sub",
        columns: &["educator_sub"],
    }],
};

/// A class at a school, and the day it ends: its learners who no guardian
/// claimed are deleted by the 31 August after.
pub static CLASSES: Table = Table {
    name: "blue_eel_classes",
    columns: &[
        Column::new("class_id", Kind::Text),
        Column::new("school_id", Kind::Text),
        Column::new("name", Kind::Text),
        Column::new("ends_at", Kind::Integer),
        // The day the school's link to its learners ends: the 31 August
        // after `ends_at`.
        Column::new("delete_at", Kind::Integer),
        Column::new("made_by", Kind::Text),
        Column::new("made_at", Kind::Integer),
    ],
    key: &["class_id"],
    indexes: &[Index {
        name: "blue_eel_classes_by_school",
        columns: &["school_id"],
    }],
};

/// Which learners a school's class has (`learner#school` and
/// `learner#educator`), and whether a guardian claimed them.
pub static SCHOOL_LEARNERS: Table = Table {
    name: "blue_eel_school_learners",
    columns: &[
        Column::new("learner_id", Kind::Text),
        Column::new("class_id", Kind::Text),
        Column::new("school_id", Kind::Text),
        // The educator who added them.
        Column::new("educator_sub", Kind::Text),
        Column::new("since", Kind::Integer),
        // 1 once a guardian claimed them with a code: they stay when the
        // class's link ends.
        Column::new("claimed", Kind::Integer),
    ],
    key: &["learner_id"],
    indexes: &[Index {
        name: "blue_eel_school_learners_by_class",
        columns: &["class_id"],
    }],
};

/// Every table this module writes.
pub static ALL: [&Table; 4] = [&SCHOOLS, &SCHOOL_EDUCATORS, &CLASSES, &SCHOOL_LEARNERS];

/// The migration that makes the school tables (`0017`).
///
/// # Errors
///
/// A table `product_db` refuses.
pub fn migration() -> Result<String, product_db::Error> {
    product_db::migration(&ALL)
}
