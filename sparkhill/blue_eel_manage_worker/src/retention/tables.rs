//! The tables for retention and guardian emails (sparkhill decision 0006
//! item 8, rights phase 4), in Blue Eel's own D1 database through
//! `product_db`. `migrations/0014_blue_eel_retention.sql` is
//! [`migration`], and a test keeps the two equal. Every column is named in
//! `../docs/privacy/learner-notice.toml`, and a test keeps that true too.

use product_db::{Column, Kind, Table};

/// When each adult last used Blue Eel's guardian routes, and the email
/// their sign-in verified, so the daily sweep can warn a guardian at 21
/// months and delete their learners at 24 (decision 0006 item 8). One row
/// an adult, deleted with their account.
pub static SEEN: Table = Table {
    name: "blue_eel_adult_seen",
    columns: &[
        Column::new("sub", Kind::Text),
        // The email Auth0 verified, from the token; empty when it carried
        // none. Only Blue Eel's guardian emails use it.
        Column::new("email", Kind::Text),
        Column::new("seen_at", Kind::Integer),
        // When the 21-month warning was queued; 0 until then, and again
        // once they come back.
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
        // The guardian it goes to; their email is read when it is sent.
        Column::new("to_sub", Kind::Text),
        // One of `mail::Notice`'s names.
        Column::new("notice", Kind::Text),
        Column::new("learner_id", Kind::Text),
        // The learner's nickname when it was queued, so a mail about a
        // deleted learner can still name them to their other guardian.
        Column::new("nickname", Kind::Text),
        // The expert's or educator's email the notice is about, or empty.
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

/// Every table this module writes.
pub static ALL: [&Table; 4] = [&SEEN, &OUTBOX, &MAIL_DAYS, &REMINDED];

/// Every adult who answered the adult question before this migration
/// starts as seen when they confirmed, with no email until they next
/// sign in.
const BACKFILL: &str = "INSERT OR IGNORE INTO blue_eel_adult_seen (sub, email, seen_at, warned_at)
SELECT sub, '', confirmed_at, 0 FROM blue_eel_adults;
";

/// The migration that makes the retention tables (`0014`).
///
/// # Errors
///
/// A table `product_db` refuses.
pub fn migration() -> Result<String, product_db::Error> {
    let mut sql = product_db::migration(&ALL)?;
    sql.push_str(BACKFILL);
    Ok(sql)
}
