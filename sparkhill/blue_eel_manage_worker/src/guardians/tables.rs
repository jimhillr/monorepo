//! The tables for guardians and the learners they own (sparkhill decision
//! 0006, phase 1), in Blue Eel's own D1 database through `product_db`.
//! `migrations/` makes them, and a test in
//! `../closing/tests.rs` keeps that true. Every column is
//! named in
//! `../docs/privacy/learner-notice.toml`, and a test keeps that true too.

use product_db::{Column, Index, Kind, Table};

/// Each adult who answered the adult question (decision 0006 item 2):
/// which adult roles they confirmed. The year they gave is never kept, and
/// someone too young gets no row at all.
pub static ADULTS: Table = Table {
    name: "blue_eel_adults",
    columns: &[
        Column::owner("sub", Kind::Text),
        // 1 when they confirmed they are a parent or legal guardian.
        Column::new("guardian", Kind::Integer),
        // 1 when they confirmed they teach.
        Column::new("educator", Kind::Integer),
        // Always 0 since 2026-12-30: someone under 18 is turned away and
        // gets no row (../../issues/blue-eel-drop-the-blocked-column.md).
        Column::new("blocked", Kind::Integer),
        // The learner notice version they were shown.
        Column::new("notice", Kind::Integer),
        Column::new("confirmed_at", Kind::Integer),
        // The verified parental consent method they completed (decision
        // 0006 item 3), empty until a method `consent.toml` lists exists.
        Column::new("consent_method", Kind::Text),
        Column::new("consent_at", Kind::Integer),
    ],
    key: &["sub"],
    indexes: &[],
};

/// A learner: a profile a guardian owns, never an account (decision 0006
/// item 1). `learner_id` is random; it is not a device key's hash.
pub static LEARNERS: Table = Table {
    name: "blue_eel_learners",
    columns: &[
        Column::new("learner_id", Kind::Text),
        Column::new("nickname", Kind::Text),
        // One of Blue Eel's avatar names (`check::AVATARS`).
        Column::new("avatar", Kind::Text),
        // 0 device only, 1 family, 2 share (decision 0006 item 3).
        Column::new("consent_level", Kind::Integer),
        Column::new("created_by", Kind::Text),
        Column::new("created_at", Kind::Integer),
        // 1 while a guardian paused them (decision 0006 item 7, migration
        // 0008): no session starts; kept data stays.
        Column::new("paused", Kind::Integer),
    ],
    key: &["learner_id"],
    indexes: &[],
};

/// Who looks after each learner: up to two guardians with equal rights.
pub static GUARDIANS: Table = Table {
    name: "blue_eel_guardians",
    columns: &[
        Column::new("learner_id", Kind::Text),
        Column::owner("guardian_sub", Kind::Text),
        Column::new("since", Kind::Integer),
    ],
    key: &["learner_id", "guardian_sub"],
    indexes: &[Index {
        name: "blue_eel_guardians_by_sub",
        columns: &["guardian_sub"],
    }],
};

/// One-time codes inviting a second guardian (14 days). Only the code's
/// SHA-256 is kept. (Until 2026-12-13 they also paired devices;
/// migration 0005 dropped that, decision 0006 item 4.)
pub static CODES: Table = Table {
    name: "blue_eel_learner_codes",
    columns: &[
        Column::new("code_hash", Kind::Text),
        // `invite`, `claim` (a school learner's) or `educator` (another
        // teacher at a school; `learner_id` then holds the school's ID).
        Column::new("kind", Kind::Text),
        Column::new("learner_id", Kind::Text),
        Column::new("made_by", Kind::Text),
        Column::new("expires_at", Kind::Integer),
    ],
    key: &["code_hash"],
    indexes: &[Index {
        name: "blue_eel_learner_codes_by_learner",
        columns: &["learner_id"],
    }],
};

/// Every change about a learner, append-only (decision 0006 item 9):
/// triggers refuse an update, and a delete of anything younger than
/// three years. It holds IDs, `sub`s and event names, never an email, a
/// nickname or practice.
pub static HISTORY: Table = Table {
    name: "blue_eel_learner_history",
    columns: &[
        Column::new("id", Kind::Text),
        Column::new("at", Kind::Integer),
        // Empty for an adult's own events (the adult question).
        Column::new("learner_id", Kind::Text),
        // An Auth0 `sub`.
        Column::new("actor", Kind::Text),
        Column::new("event", Kind::Text),
        // The notice version, a consent method, another `sub`, a wrong
        // invite code's try number or a signed consent form's record
        // (`crate::grants::forms::Record`); never an email, a nickname or
        // practice.
        Column::new("detail", Kind::Text),
    ],
    key: &["id"],
    indexes: &[Index {
        name: "blue_eel_learner_history_by_learner",
        columns: &["learner_id"],
    }],
};

/// Every table this module writes.
pub static ALL: [&Table; 5] = [&ADULTS, &LEARNERS, &GUARDIANS, &CODES, &HISTORY];
