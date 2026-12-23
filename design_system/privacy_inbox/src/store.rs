//! How requests are kept in the Worker's D1 database (`DB`,
//! `migrations/0001_requests.sql`): the limits that keep spam from
//! filling it, the SQL, the rows pane reads and how long each is kept.
//!
//! Cloudflare encrypts D1 at rest, which is enough here (secrets decision
//! 0005): nobody but this Worker and its deploy can read the database, and
//! pane reaches the rows only through this Worker's RPC methods.

use serde::{Deserialize, Serialize};

use crate::dates::iso_date;
use crate::mail::NoReply;
use crate::{ANSWER_DAYS, DAY};

/// The largest message kept, raw. A bigger one is refused at the door
/// with a reason the sender's mail server shows them, so nothing large
/// (ID scans, attachments we never want) is ever stored. D1 rows can be
/// up to 2 MB.
pub const MAX_RAW_BYTES: usize = 1024 * 1024;

/// The most messages kept from one envelope sender in 24 hours.
pub const PER_SENDER_DAY: u64 = 5;

/// The most messages kept from everyone in 24 hours, so a flood can't
/// fill the database or pane.
pub const ALL_DAY: u64 = 100;

/// The most automatic answers in 24 hours. Answers go through Email
/// Routing's `reply()`, free on every plan; the cap keeps a flood from
/// making us a mail cannon.
pub const REPLIES_DAY: u64 = 50;

/// How long an answered request is kept, so we can show what was asked
/// and that we answered (accountability), then erased by the daily sweep.
pub const KEEP_ANSWERED_DAYS: u64 = 2 * 365;

/// Why a message is refused at the door, with the text its sender's mail
/// server shows them (a permanent SMTP error).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refuse {
    TooBig,
    SenderBusy,
    AllBusy,
    WrongAddress,
}

impl Refuse {
    #[must_use]
    pub fn reason(self) -> &'static str {
        match self {
            Self::TooBig => {
                "Message too large: privacy@jimhillr.com keeps messages up to 1 MB. Please send text only, without attachments."
            }
            Self::SenderBusy => {
                "We already have 5 messages from you today. We will answer them; please write again tomorrow."
            }
            Self::AllBusy => {
                "privacy@jimhillr.com has more mail than usual today. Please try again tomorrow."
            }
            Self::WrongAddress => "No such address here.",
        }
    }
}

/// Whether to keep a message, from its size and today's counts.
///
/// # Errors
///
/// The [`Refuse`] reason when it isn't kept.
pub fn admit(raw_size: u64, from_sender_today: u64, all_today: u64) -> Result<(), Refuse> {
    if raw_size > MAX_RAW_BYTES as u64 {
        return Err(Refuse::TooBig);
    }
    if from_sender_today >= PER_SENDER_DAY {
        return Err(Refuse::SenderBusy);
    }
    if all_today >= ALL_DAY {
        return Err(Refuse::AllBusy);
    }
    Ok(())
}

/// Whether the counts allow one more automatic answer, given why the
/// headers already said no.
#[must_use]
pub fn reply_allowed(
    headers_say: Option<NoReply>,
    sender_answered_today: u64,
    answers_today: u64,
) -> Option<NoReply> {
    headers_say.or(if sender_answered_today > 0 {
        Some(NoReply::AlreadyAnswered)
    } else if answers_today >= REPLIES_DAY {
        Some(NoReply::DailyCap)
    } else {
        None
    })
}

/// FNV-1a, 64 bits.
fn fnv(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in bytes {
        h ^= u64::from(*b);
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    h
}

/// A request's ID: when it came (milliseconds) and a hash of the raw
/// message, so two messages in the same millisecond still differ. It is
/// quoted to the sender as their reference.
#[must_use]
pub fn request_id(received_ms: u64, raw: &[u8]) -> String {
    format!("{received_ms:011x}-{:08x}", fnv(raw) >> 32)
}

/// Whether `id` looks like a [`request_id`], before it reaches SQL.
#[must_use]
pub fn valid_id(id: &str) -> bool {
    let mut parts = id.split('-');
    let (Some(a), Some(b), None) = (parts.next(), parts.next(), parts.next()) else {
        return false;
    };
    (1..=16).contains(&a.len())
        && b.len() == 8
        && a.bytes().chain(b.bytes()).all(|c| c.is_ascii_hexdigit())
}

/// Counts for [`admit`] and [`reply_allowed`]: `?1` sender, `?2` since.
pub const COUNT_SQL: &str = "SELECT \
     (SELECT count(*) FROM requests WHERE envelope_from = ?1 AND received_at >= ?2) AS from_sender, \
     (SELECT count(*) FROM requests WHERE received_at >= ?2) AS all_today, \
     (SELECT count(*) FROM requests WHERE envelope_from = ?1 AND received_at >= ?2 AND reply = 'sent') AS sender_answered, \
     (SELECT count(*) FROM requests WHERE received_at >= ?2 AND reply = 'sent') AS answers_today";

/// What [`COUNT_SQL`] answers.
#[derive(Debug, Clone, Copy, Default, Deserialize)]
pub struct Counts {
    pub from_sender: u64,
    pub all_today: u64,
    pub sender_answered: u64,
    pub answers_today: u64,
}

/// Keeps one request. Binds, in order: id, `received_at`, `due_at`,
/// `envelope_from`, `from_addr`, `from_name`, subject, `message_id`, text,
/// raw (a blob), `raw_size`, reply.
pub const INSERT_SQL: &str = "INSERT INTO requests \
     (id, received_at, due_at, envelope_from, from_addr, from_name, subject, message_id, text, raw, raw_size, reply) \
     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)";

/// Records how the automatic answer went: `?1` reply, `?2` id.
pub const SET_REPLY_SQL: &str = "UPDATE requests SET reply = ?1 WHERE id = ?2";

/// The open requests pane lists, oldest due first.
pub const OPEN_SQL: &str = "SELECT id, received_at, due_at, envelope_from, from_addr, from_name, subject, \
     substr(text, 1, 2000) AS text, raw_size, reply \
     FROM requests WHERE closed_at IS NULL ORDER BY due_at, id LIMIT 200";

/// Marks a request answered and when it is erased: `?1` now, `?2` erase
/// after, `?3` id. Only an open one.
pub const ANSWERED_SQL: &str = "UPDATE requests SET closed_at = ?1, closed_as = 'answered', erase_after = ?2 \
     WHERE id = ?3 AND closed_at IS NULL";

/// Erases a request at once, raw message and all: spam, or a request
/// Jim closes as not one. `?1` id.
pub const ERASE_SQL: &str = "DELETE FROM requests WHERE id = ?1";

/// The daily sweep: erases answered requests past their keep date. `?1`
/// now.
pub const SWEEP_SQL: &str =
    "DELETE FROM requests WHERE erase_after IS NOT NULL AND erase_after <= ?1";

/// When a request is due.
#[must_use]
pub fn due_at(received_at: u64) -> u64 {
    received_at + ANSWER_DAYS * DAY
}

/// When an answered request is erased.
#[must_use]
pub fn erase_after(closed_at: u64) -> u64 {
    closed_at + KEEP_ANSWERED_DAYS * DAY
}

/// One row of [`OPEN_SQL`].
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct OpenRow {
    pub id: String,
    pub received_at: u64,
    pub due_at: u64,
    pub envelope_from: String,
    pub from_addr: String,
    pub from_name: String,
    pub subject: String,
    pub text: String,
    pub raw_size: u64,
    pub reply: String,
}

/// One open request as pane shows it: a human task with a due date.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OpenRequest {
    pub id: String,
    /// `YYYY-MM-DD`, UTC.
    pub received: String,
    /// `YYYY-MM-DD`, UTC: 30 days after it came.
    pub due: String,
    /// Whole days until due; negative once late.
    pub days_left: i64,
    /// Who to answer: the envelope sender.
    pub reply_to: String,
    /// The `From` header, `Name <address>` or the address.
    pub from: String,
    pub subject: String,
    /// The start of the text, at most 2,000 characters.
    pub text: String,
    pub raw_size: u64,
    /// What the automatic answer did, in words.
    pub auto_answer: String,
}

/// What pane shows for a row, `now` in Unix seconds.
#[must_use]
pub fn open_request(row: OpenRow, now: u64) -> OpenRequest {
    let left = i128::from(row.due_at) - i128::from(now);
    let days_left = i64::try_from(left.div_euclid(i128::from(DAY))).unwrap_or(0);
    let from = match (row.from_name.is_empty(), row.from_addr.is_empty()) {
        (_, true) => row.envelope_from.clone(),
        (true, false) => row.from_addr.clone(),
        (false, false) => format!("{} <{}>", row.from_name, row.from_addr),
    };
    let auto_answer = match row.reply.as_str() {
        "sent" => "sent at once".to_string(),
        "pending" => "not sent yet".to_string(),
        other => NoReply::parse(other).map_or_else(|| other.to_string(), |n| n.says().to_string()),
    };
    OpenRequest {
        id: row.id,
        received: iso_date(row.received_at),
        due: iso_date(row.due_at),
        days_left,
        reply_to: row.envelope_from,
        from,
        subject: row.subject,
        text: row.text,
        raw_size: row.raw_size,
        auto_answer,
    }
}

/// How Jim closes a request in pane.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Close {
    /// Answered: kept [`KEEP_ANSWERED_DAYS`], then erased.
    Answered,
    /// Spam or not a request: erased now.
    Spam,
}

impl Close {
    #[must_use]
    pub fn parse(how: &str) -> Option<Self> {
        match how {
            "answered" => Some(Self::Answered),
            "spam" => Some(Self::Spam),
            _ => None,
        }
    }
}
