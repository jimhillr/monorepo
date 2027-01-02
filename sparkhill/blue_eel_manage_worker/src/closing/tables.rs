//! The tables an adult's account closes over: every one with an owner
//! column, and the access rows `auth_sdk`'s own code keeps, which have
//! none and are parked instead. `migrations/` makes them (`0023` made most
//! of them undoable), and a test keeps the two equal.

use product_db::{Column, Index, Kind, Table};

use crate::asks::tables::ASKS;
use crate::feedback::tables::{FEEDBACK, REPLIES};
use crate::guardians::tables::{ADULTS, GUARDIANS};
use crate::programs::tables::PROGRAMS;
use crate::questions::tables::{ANSWERS, REPLIES as ANSWER_REPLIES};
use crate::retention::tables::SEEN;
use crate::tracings::tables::TRACINGS;

/// Every table whose rows belong to one adult: hidden when they delete
/// their account, brought back when they keep it.
pub static OWNED: [&Table; 10] = [
    &ADULTS,
    &GUARDIANS,
    &PROGRAMS,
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

/// `auth_sdk_authz`'s appointments (`0001_blue_eel_access.sql`,
/// `0038_blue_eel_labels.sql`).
pub static APPOINTMENTS: Table = Table {
    name: "blue_eel_appointments",
    columns: &[
        Column::new("sub", Kind::Text),
        Column::new("relation", Kind::Text),
        // Never read, and an empty string in every new row.
        Column::new("email", Kind::Text),
        Column::new("appointed_by", Kind::Text),
        Column::new("appointed_at", Kind::Integer),
        Column::optional("label", Kind::Text),
    ],
    key: &["sub"],
    indexes: &[],
};

/// `auth_sdk_authz`'s requests for access (`0001_blue_eel_access.sql`,
/// `0038_blue_eel_labels.sql`).
pub static ACCESS_REQUESTS: Table = Table {
    name: "blue_eel_access_requests",
    columns: &[
        Column::new("sub", Kind::Text),
        Column::new("email", Kind::Text),
        Column::new("requested_at", Kind::Integer),
        Column::optional("name", Kind::Text),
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
