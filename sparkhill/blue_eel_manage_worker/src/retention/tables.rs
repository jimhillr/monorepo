//! The tables for retention and guardian emails (sparkhill decision 0006
//! item 8, rights phase 4), in Blue Eel's own D1 database through
//! `product_db`. `migrations/` makes them, and a test in
//! `../closing/tests.rs` keeps the two equal. Every column is named in
//! `../docs/privacy/learner-notice.toml`, and a test keeps that true too.

use product_db::{Column, Kind, Table};

/// When each adult last signed in to Blue Eel, and the email their
/// sign-in verified, with what [`super::unopened`] needs to delete a family
/// account nobody opens for three years (decision 0006 item 8). One row an
/// adult, deleted with their account.
pub static SEEN: Table = Table {
    name: "blue_eel_adult_seen",
    columns: &[
        Column::owner("sub", Kind::Text),
        // The email Auth0 verified, from the token; empty when it carried
        // none. Guardian emails go to the address the account service looks
        // up, and to this one only while it can't say
        // (`sparkhill/issues/blue-eel-emails-2-stop.md`).
        Column::new("email", Kind::Text),
        Column::new("seen_at", Kind::Integer),
        // When anybody last opened the account, an educator starting a
        // learner's session included; no earlier than migration 0036.
        Column::new("opened_at", Kind::Integer),
        // When the email before a delete was sent, or 0. Opening the
        // account puts it back to 0.
        Column::new("warned_at", Kind::Integer),
    ],
    key: &["sub"],
    indexes: &[],
};

/// Guardian emails waiting to be sent. The hourly cron sends them and
/// deletes each row; one nobody could send is dropped after 7 days.
pub static OUTBOX: Table = Table {
    name: "blue_eel_mail_outbox",
    columns: &[
        Column::new("mail_id", Kind::Text),
        // The guardian it goes to; their email is looked up when it is sent.
        Column::new("to_sub", Kind::Text),
        // One of `mail::Notice`'s names.
        Column::new("notice", Kind::Text),
        Column::new("learner_id", Kind::Text),
        // The learner's nickname when it was queued, so a mail about a
        // deleted learner can still name them to their other guardian.
        Column::new("nickname", Kind::Text),
        // What the notice calls the expert or educator it is about: a
        // guardian's label, or their email when there is none. May be empty.
        Column::new("about", Kind::Text),
        // The date the notice names (a share's end, the delete date), or 0.
        Column::new("until_at", Kind::Integer),
        Column::new("made_at", Kind::Integer),
    ],
    key: &["mail_id"],
    indexes: &[],
};

/// How many guardian emails went out each UTC day, to stay inside the
/// daily cap (`mail::DAILY_CAP`, standards/docs/email.md EML-107). Kept
/// 60 days.
pub static MAIL_DAYS: Table = Table {
    name: "blue_eel_mail_days",
    columns: &[
        Column::new("day", Kind::Integer),
        Column::new("sent", Kind::Integer),
    ],
    key: &["day"],
    indexes: &[],
};

/// The share-ending reminder queued for each grant, by the end date it
/// named, so a grant is reminded once per term. Deleted once the grant
/// ends.
pub static REMINDED: Table = Table {
    name: "blue_eel_grant_reminders",
    columns: &[
        Column::new("grant_id", Kind::Text),
        Column::new("expires_at", Kind::Integer),
    ],
    key: &["grant_id"],
    indexes: &[],
};

/// Every table that is this module's own.
pub static ALL: [&Table; 4] = [&SEEN, &OUTBOX, &MAIL_DAYS, &REMINDED];

/// `auth_sdk_authz`'s hash-chained access history
/// (`0001_blue_eel_access.sql`), which only its own code adds to. The sweep
/// ends the oldest rows.
pub static ACCESS_HISTORY: Table = Table {
    name: "blue_eel_access_history",
    columns: &[
        Column::new("id", Kind::Integer),
        Column::new("at", Kind::Integer),
        Column::new("actor_sub", Kind::Text),
        Column::new("sub", Kind::Text),
        Column::optional("level_before", Kind::Text),
        Column::optional("level_after", Kind::Text),
        Column::new("reason", Kind::Text),
        Column::new("prev_hash", Kind::Text),
        Column::new("hash", Kind::Text),
    ],
    key: &["id"],
    indexes: &[],
};

/// `auth_sdk_authz`'s hash-chained flags history
/// (`0015_blue_eel_flags.sql`), as [`ACCESS_HISTORY`].
pub static FLAG_HISTORY: Table = Table {
    name: "blue_eel_flag_history",
    columns: &[
        Column::new("id", Kind::Integer),
        Column::new("at", Kind::Integer),
        Column::new("actor_sub", Kind::Text),
        Column::new("sub", Kind::Text),
        Column::new("flag", Kind::Text),
        Column::optional("before", Kind::Text),
        Column::optional("after", Kind::Text),
        Column::new("why", Kind::Text),
        Column::new("prev_hash", Kind::Text),
        Column::new("hash", Kind::Text),
    ],
    key: &["id"],
    indexes: &[],
};

/// Where each hash-chained log starts, once its oldest rows are gone: the
/// number and hash of the last one that went. It names nobody.
pub static HISTORY_STARTS: Table = Table {
    name: "blue_eel_history_starts",
    columns: &[
        // `auth_sdk_authz::access::ACCESS_LOG` or `FLAGS_LOG`.
        Column::new("log", Kind::Text),
        Column::new("id", Kind::Integer),
        Column::new("hash", Kind::Text),
    ],
    key: &["log"],
    indexes: &[],
};
