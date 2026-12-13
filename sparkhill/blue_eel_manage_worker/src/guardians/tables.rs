//! The tables for guardians and the learners they own (sparkhill decision
//! 0006, phase 1), in Blue Eel's own D1 database through `product_db`.
//! `migrations/0004_blue_eel_guardians.sql` is [`migration`], and a test
//! keeps the two equal. Every column is named in
//! `../docs/privacy/learner-notice.toml`, and a test keeps that true too.

use product_db::{Column, Index, Kind, Table};

/// Each adult who answered the adult question (decision 0006 item 2):
/// which adult roles they confirmed, or that the answer blocked them. The
/// year they gave is never kept.
pub static ADULTS: Table = Table {
    name: "blue_eel_adults",
    columns: &[
        Column::new("sub", Kind::Text),
        // 1 when they confirmed they are a parent or legal guardian.
        Column::new("guardian", Kind::Integer),
        // 1 when they confirmed they teach.
        Column::new("educator", Kind::Integer),
        // 1 when their answer was under 18: no adult role, ever.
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
    ],
    key: &["learner_id"],
    indexes: &[],
};

/// Who looks after each learner: up to two guardians with equal rights.
pub static GUARDIANS: Table = Table {
    name: "blue_eel_guardians",
    columns: &[
        Column::new("learner_id", Kind::Text),
        Column::new("guardian_sub", Kind::Text),
        Column::new("since", Kind::Integer),
    ],
    key: &["learner_id", "guardian_sub"],
    indexes: &[Index {
        name: "blue_eel_guardians_by_sub",
        columns: &["guardian_sub"],
    }],
};

/// Devices a guardian paired to a learner (decision 0006 item 4). Only
/// the SHA-256 of the device's learner key is kept, so a decision 0005
/// key keeps its hash when a guardian claims the device.
pub static DEVICES: Table = Table {
    name: "blue_eel_learner_devices",
    columns: &[
        Column::new("key_hash", Kind::Text),
        Column::new("learner_id", Kind::Text),
        // The name the guardian gave it, like "Kitchen tablet".
        Column::new("name", Kind::Text),
        Column::new("paired_by", Kind::Text),
        Column::new("paired_at", Kind::Integer),
        // Days since the Unix epoch, written at most once a day.
        Column::new("last_seen_day", Kind::Integer),
    ],
    key: &["key_hash"],
    indexes: &[Index {
        name: "blue_eel_learner_devices_by_learner",
        columns: &["learner_id"],
    }],
};

/// One-time codes: pairing a device (10 minutes) or inviting a second
/// guardian (14 days). Only the code's SHA-256 is kept.
pub static CODES: Table = Table {
    name: "blue_eel_learner_codes",
    columns: &[
        Column::new("code_hash", Kind::Text),
        // `pair` or `invite`.
        Column::new("kind", Kind::Text),
        Column::new("learner_id", Kind::Text),
        Column::new("made_by", Kind::Text),
        // The device name a pairing code gives the device; empty for invites.
        Column::new("device_name", Kind::Text),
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
        // An Auth0 `sub`, or `device:` and the first 8 digits of its key hash.
        Column::new("actor", Kind::Text),
        Column::new("event", Kind::Text),
        // The notice version, a consent method or a device's short hash;
        // never personal data.
        Column::new("detail", Kind::Text),
    ],
    key: &["id"],
    indexes: &[Index {
        name: "blue_eel_learner_history_by_learner",
        columns: &["learner_id"],
    }],
};

/// Every table this module writes.
pub static ALL: [&Table; 6] = [&ADULTS, &LEARNERS, &GUARDIANS, &DEVICES, &CODES, &HISTORY];

/// The triggers that keep [`HISTORY`] append-only. Phase 4's retention
/// cron may delete rows older than three years (94,608,000 seconds).
const APPEND_ONLY: &str = "CREATE TRIGGER IF NOT EXISTS blue_eel_learner_history_no_update
BEFORE UPDATE ON blue_eel_learner_history
BEGIN SELECT RAISE(ABORT, 'learner history is append-only'); END;
CREATE TRIGGER IF NOT EXISTS blue_eel_learner_history_no_delete
BEFORE DELETE ON blue_eel_learner_history
WHEN OLD.at > CAST(strftime('%s', 'now') AS INTEGER) - 94608000
BEGIN SELECT RAISE(ABORT, 'learner history is kept for three years'); END;
";

/// The migration that makes the guardian tables, with the history's
/// triggers.
///
/// # Errors
///
/// A table `product_db` refuses.
pub fn migration() -> Result<String, product_db::Error> {
    let mut sql = product_db::migration(&ALL)?;
    sql.push_str(APPEND_ONLY);
    Ok(sql)
}
