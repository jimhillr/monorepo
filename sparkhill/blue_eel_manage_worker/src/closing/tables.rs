//! The tables an adult's account closes over: every one with an owner
//! column, and the access rows `auth_sdk`'s own code keeps, which have
//! none and are parked instead. `migrations/0023_blue_eel_account_undo.sql`
//! is [`migration`], and a test keeps the two equal.

use product_db::{Column, Index, Kind, Table};

use crate::asks::tables::ASKS;
use crate::feedback::tables::{FEEDBACK, REPLIES};
use crate::guardians::tables::{ADULTS, GUARDIANS};
use crate::programs::tables::PROGRAMS;
use crate::questions::tables::{ANSWERS, REPLIES as ANSWER_REPLIES};
use crate::retention::tables::SEEN;
use crate::schools::tables::SCHOOL_EDUCATORS;
use crate::tracings::tables::TRACINGS;

/// Every table whose rows belong to one adult: hidden when they delete
/// their account, brought back when they keep it.
pub static OWNED: [&Table; 11] = [
    &ADULTS,
    &GUARDIANS,
    &PROGRAMS,
    &SCHOOL_EDUCATORS,
    &SEEN,
    &ASKS,
    &FEEDBACK,
    &REPLIES,
    &TRACINGS,
    &ANSWERS,
    &ANSWER_REPLIES,
];

/// The access rows of a deleted account while it can still be kept: that
/// they were appointed or had asked, and the flags the admin chose for
/// them. Taken out of `auth_sdk`'s tables, so the admin's pages don't show
/// somebody who left.
pub static PARKED: Table = Table {
    name: "blue_eel_parked_access",
    columns: &[
        Column::new("id", Kind::Text),
        Column::new("sub", Kind::Text),
        // One [`super::Parked`], as JSON.
        Column::new("row", Kind::Text),
    ],
    key: &["id"],
    indexes: &[Index {
        name: "blue_eel_parked_access_by_sub",
        columns: &["sub"],
    }],
};

/// `auth_sdk_authz`'s appointments (`0001_blue_eel_access.sql`).
pub static APPOINTMENTS: Table = Table {
    name: "blue_eel_appointments",
    columns: &[
        Column::new("sub", Kind::Text),
        Column::new("relation", Kind::Text),
        Column::new("email", Kind::Text),
        Column::new("appointed_by", Kind::Text),
        Column::new("appointed_at", Kind::Integer),
    ],
    key: &["sub"],
    indexes: &[],
};

/// `auth_sdk_authz`'s requests for access (`0001_blue_eel_access.sql`).
pub static ACCESS_REQUESTS: Table = Table {
    name: "blue_eel_access_requests",
    columns: &[
        Column::new("sub", Kind::Text),
        Column::new("email", Kind::Text),
        Column::new("requested_at", Kind::Integer),
    ],
    key: &["sub"],
    indexes: &[],
};

/// `auth_sdk_authz`'s flag choices for one person
/// (`0015_blue_eel_flags.sql`).
pub static FLAG_USERS: Table = Table {
    name: "blue_eel_flag_users",
    columns: &[
        Column::new("sub", Kind::Text),
        Column::new("flag", Kind::Text),
        Column::new("choice", Kind::Text),
        Column::optional("expires_at", Kind::Integer),
        Column::new("set_by", Kind::Text),
        Column::new("set_at", Kind::Integer),
        Column::new("why", Kind::Text),
    ],
    key: &["sub", "flag"],
    indexes: &[],
};

/// The indexes that lead with an owner, on tables older than soft delete,
/// and the history's, which 0004 never made: 0003 had an index of that
/// name on a table that is gone since 0011.
const INDEXES: &str = "\
CREATE INDEX IF NOT EXISTS blue_eel_learner_history_by_learner ON blue_eel_learner_history (learner_id);
CREATE INDEX IF NOT EXISTS blue_eel_feedback_by_author ON blue_eel_feedback (author_sub);
CREATE INDEX IF NOT EXISTS blue_eel_feedback_replies_by_author ON blue_eel_feedback_replies (author_sub);
CREATE INDEX IF NOT EXISTS blue_eel_tracings_by_uploader ON blue_eel_tracings (uploaded_by);
CREATE INDEX IF NOT EXISTS blue_eel_question_answers_by_author ON blue_eel_question_answers (author_sub);
CREATE INDEX IF NOT EXISTS blue_eel_question_replies_by_author ON blue_eel_question_replies (author_sub);
";

/// The migration that lets an adult undo a delete (`0023`).
///
/// # Errors
///
/// A table `product_db` refuses.
pub fn migration() -> Result<String, product_db::Error> {
    // Each table's own part, and the deletion records once.
    let records = product_db::deletion::MIGRATION;
    let mut sql = String::from(records);
    for table in OWNED {
        sql.push_str(&product_db::add_soft_delete(table)?.replace(records, ""));
    }
    sql.push_str(INDEXES);
    sql.push_str(&product_db::migration(&[&PARKED])?);
    Ok(sql)
}
