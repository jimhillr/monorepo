//! Guardian emails (sparkhill decision 0006 items 5 and 8, rights phase
//! 4): a request to share waiting for a guardian, each share that starts,
//! is renewed or ends, a learner deleted by their other guardian, a share
//! ending in 14 days, and an account nobody opened, before it is deleted
//! ([`super::unopened`]).
//!
//! Each notice is a row in the outbox, written in the same batch as the
//! change it tells about, so a change that wasn't kept sends nothing. The
//! hourly cron sends what waits through Cloudflare Email Service from
//! [`FROM`] (plan question 2: Jim picked Cloudflare Email Service for
//! sign-in email on 2026-12-15) and deletes each row; the guardian's
//! email is looked up only then ([`crate::lookup`]), and
//! [`super::tables::SEEN`]'s is used only while nobody can say. While
//! `GUARDIAN_MAIL` is off nothing is sent, and what waits is dropped
//! after 7 days. The email before a delete counts only once it was accepted
//! for sending.

use product_db::{Delete, Insert, Op, Order, Select, Write};
use serde::Deserialize;
use std::collections::HashMap;

use super::tables::{MAIL_DAYS, OUTBOX, SEEN};
use super::{DAY, date, unopened};
use crate::feedback::check::id as row_id;
use crate::feedback::store::FeedbackDb as Db;
use crate::guardians::tables::LEARNERS;
use crate::guardians::{at, guardians_of, seconds};
use crate::lookup::{Lookup, Unknown, Why};

/// Who guardian emails come from (standards/docs/email.md EML-101 and
/// EML-102): the `send_email` binding in `wrangler.toml` allows only
/// this address.
pub const FROM: &str = "blue-eel@jimhillr.com";

/// The name shown beside [`FROM`].
pub const FROM_NAME: &str = "Blue Eel";

/// The most guardian emails a UTC day (EML-107): 60 a day is at most
/// 1,860 a month, inside the 3,000 Workers Paid includes with room for
/// sign-in email.
pub const DAILY_CAP: i64 = 60;

/// The most sent in one hourly run.
pub const PER_RUN: i64 = 20;

/// How long an email nobody could send waits before it is dropped.
pub const KEEP_UNSENT: u64 = 7 * DAY;

/// Where a guardian goes in every email.
const SITE: &str = "https://blue-eel.jimhillr.com";

/// What each notice is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Notice {
    /// A request to share a learner waits for a guardian's approval.
    Requested,
    /// A share started: the expert or educator uploaded the signed form.
    Shared,
    /// A guardian renewed a share.
    Renewed,
    /// A share ended: a guardian or the expert or educator stopped it.
    Ended,
    /// The other guardian deleted the learner.
    LearnerDeleted,
    /// A share ends in 14 days.
    Ending,
    /// Nobody opened the account for almost three years: it is deleted
    /// unless they sign in.
    Unopened,
}

impl Notice {
    pub const ALL: [Self; 7] = [
        Self::Requested,
        Self::Shared,
        Self::Renewed,
        Self::Ended,
        Self::LearnerDeleted,
        Self::Ending,
        Self::Unopened,
    ];

    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Requested => "requested",
            Self::Shared => "shared",
            Self::Renewed => "renewed",
            Self::Ended => "ended",
            Self::LearnerDeleted => "learner_deleted",
            Self::Ending => "ending",
            Self::Unopened => "unopened",
        }
    }

    #[must_use]
    pub fn parse(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|n| n.name() == name)
    }
}

/// What a notice is about, besides who it goes to.
#[derive(Debug, Clone, Copy)]
pub struct About<'a> {
    pub notice: Notice,
    pub learner: &'a str,
    /// What the guardians call the expert or educator, or empty
    /// ([`crate::grants::called`]).
    pub who: &'a str,
    /// The date the notice names, or 0.
    pub until: u64,
}

/// One email, ready to send.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mail {
    pub to: String,
    pub subject: String,
    pub text: String,
}

#[derive(Debug, Deserialize)]
struct GuardianRow {
    guardian_sub: String,
}

#[derive(Debug, Deserialize)]
struct NicknameRow {
    nickname: String,
}

#[derive(Debug, Deserialize)]
struct EmailRow {
    email: String,
    seen_at: i64,
    opened_at: i64,
}

#[derive(Debug, Deserialize)]
struct WaitingRow {
    #[allow(dead_code)] // Only whether there is one matters.
    mail_id: String,
}

#[derive(Debug, Deserialize)]
struct SentRow {
    sent: i64,
}

/// One waiting email as kept.
#[derive(Debug, Clone, Deserialize)]
pub struct OutboxRow {
    pub mail_id: String,
    pub to_sub: String,
    pub notice: String,
    pub learner_id: String,
    pub nickname: String,
    pub about: String,
    pub until_at: i64,
    pub made_at: i64,
}

/// The outbox row for one guardian.
#[must_use]
pub fn queue_to(to: &str, nickname: &str, about: About<'_>, now: u64) -> Write {
    Insert::row(&OUTBOX)
        .value(
            "mail_id",
            row_id(&[
                "mail",
                to,
                about.notice.name(),
                about.learner,
                about.who,
                &about.until.to_string(),
                &now.to_string(),
            ]),
        )
        .value("to_sub", to)
        .value("notice", about.notice.name())
        .value("learner_id", about.learner)
        .value("nickname", nickname)
        .value("about", about.who)
        .value("until_at", at(about.until))
        .value("made_at", at(now))
        .into()
}

/// Whether the email before a delete already waits to be sent to `sub`.
///
/// # Errors
///
/// The database's error.
pub async fn warning_waits<D: Db>(db: &D, sub: &str) -> Result<bool, product_db::Error> {
    let rows: Vec<WaitingRow> = db
        .all(
            &Select::all(&OUTBOX)
                .columns(&["mail_id"])
                .filter("to_sub", Op::Eq, sub)
                .filter("notice", Op::Eq, Notice::Unopened.name())
                .limit(1),
        )
        .await?;
    Ok(!rows.is_empty())
}

/// The outbox rows telling each guardian of `about.learner` but `except`.
/// Read before the change's batch, so a learner about to be deleted is
/// still found.
///
/// # Errors
///
/// The database's error.
pub async fn queue_for_guardians<D: Db>(
    db: &D,
    except: &str,
    about: About<'_>,
    now: u64,
) -> Result<Vec<Write>, product_db::Error> {
    let guardians: Vec<GuardianRow> = db
        .all(
            &guardians_of(about.learner)
                .columns(&["guardian_sub"])
                .limit(3),
        )
        .await?;
    let nickname: Vec<NicknameRow> = db
        .all(
            &Select::all(&LEARNERS)
                .columns(&["nickname"])
                .filter("learner_id", Op::Eq, about.learner)
                .limit(1),
        )
        .await?;
    let Some(nickname) = nickname.into_iter().next() else {
        return Ok(Vec::new());
    };
    Ok(guardians
        .iter()
        .filter(|g| g.guardian_sub != except)
        .map(|g| queue_to(&g.guardian_sub, &nickname.nickname, about, now))
        .collect())
}

/// The email for one outbox row, to `email`.
#[must_use]
pub fn compose(row: &OutboxRow, email: &str) -> Option<Mail> {
    let notice = Notice::parse(&row.notice)?;
    let nick = row.nickname.as_str();
    let who = if row.about.is_empty() {
        "an expert or educator"
    } else {
        row.about.as_str()
    };
    let until = date(seconds(row.until_at));
    let (subject, body) = match notice {
        Notice::Requested => (
            format!("Blue Eel: a request to share {nick} waits for you"),
            format!(
                "A request to share {nick}'s practice with {who} waits for a guardian's \
                 approval. Approve or decline it in Blue Eel's guardian mode. If nobody \
                 answers, it ends by itself after 14 days."
            ),
        ),
        Notice::Shared => (
            format!("Blue Eel: {nick} is now shared with {who}"),
            format!(
                "{nick}'s practice is now shared with {who} until {until}. Any guardian \
                 can stop sharing at any time on {nick}'s Data page in guardian mode."
            ),
        ),
        Notice::Renewed => (
            format!("Blue Eel: sharing {nick} with {who} was renewed"),
            format!(
                "{nick}'s other guardian renewed sharing their practice with {who} until \
                 {until}. You can stop it at any time on {nick}'s Data page in guardian mode."
            ),
        ),
        Notice::Ended => (
            format!("Blue Eel: sharing {nick} with {who} ended"),
            format!(
                "Sharing {nick}'s practice with {who} has ended, and {who} can no \
                 longer see it."
            ),
        ),
        Notice::LearnerDeleted => (
            format!("Blue Eel: {nick} was deleted"),
            format!(
                "{nick}'s other guardian deleted {nick} from Blue Eel. Everything Blue \
                 Eel kept about them is gone, and any sharing has stopped."
            ),
        ),
        Notice::Ending => (
            format!("Blue Eel: sharing {nick} with {who} ends on {until}"),
            format!(
                "Sharing {nick}'s practice with {who} ends on {until}. To keep it going, \
                 renew it on {nick}'s Data page in guardian mode. If you do nothing, it \
                 simply ends."
            ),
        ),
        Notice::Unopened => (
            format!("Blue Eel: sign in by {until} to keep your account"),
            format!(
                "Nobody has opened your Blue Eel account for almost three years. If nobody \
                 does by {until}, Blue Eel deletes it, with every learner only you look \
                 after, for good. To keep everything, sign in to Blue Eel once by then. Your \
                 jimhillr account, which you sign in with, isn't deleted."
            ),
        ),
    };
    let text = format!(
        "{body}\n\nBlue Eel: {SITE}\nWhat Blue Eel keeps and for how long: {SITE}/privacy\n\n\
         Replies to this email aren't read. You get it because you look after a \
         learner in Blue Eel.\n"
    );
    Some(Mail {
        to: email.to_owned(),
        subject,
        text,
    })
}

/// Sends one email: Cloudflare Email Service in the Worker, a list in the
/// tests.
#[allow(async_fn_in_trait)] // Only this crate implements it, on one thread.
pub trait Sender {
    /// Whether it was accepted for sending.
    async fn send(&self, mail: &Mail) -> bool;
}

/// What one hourly run did.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Drained {
    pub sent: usize,
    /// Rows with no email to send to, or a notice this code doesn't know.
    pub dropped: usize,
    pub failed: usize,
    /// Rows whose guardian's email nobody could look up yet.
    pub waiting: usize,
}

/// Where a guardian's notice goes: the email `found` for them now, or while
/// nobody can say, the one kept when they were last `seen`. `Ok(None)` is an
/// account with no email.
fn address<'a>(
    found: &'a Result<Option<String>, Unknown>,
    seen: Option<&'a EmailRow>,
) -> Result<Option<&'a str>, Unknown> {
    match found {
        Ok(email) => Ok(email.as_deref()),
        Err(unknown) => seen
            .map(|seen| seen.email.as_str())
            .filter(|kept| !kept.is_empty())
            .map(Some)
            .ok_or(*unknown),
    }
}

/// Sends what waits in the outbox, oldest first, within today's cap,
/// deleting each row sent or unsendable. A send that fails stays for the
/// next run. The email before a delete is dropped if they opened the account
/// while it waited, and names a day at least [`unopened::WARNED_FOR`] away
/// however late it goes; once sent, it is recorded.
///
/// `lookup` says where each goes. While it can't, the email kept from their
/// last sign-in is used, and a guardian with none waits for the next run.
///
/// # Errors
///
/// The database's error.
pub async fn drain<D: Db, S: Sender, L: Lookup>(
    db: &D,
    sender: &S,
    lookup: &L,
    now: u64,
) -> Result<Drained, product_db::Error> {
    let today = at(now / DAY);
    let sent_today = db
        .all::<SentRow>(
            &Select::all(&MAIL_DAYS)
                .columns(&["sent"])
                .filter("day", Op::Eq, today)
                .limit(1),
        )
        .await?
        .first()
        .map_or(0, |r| r.sent);
    let room = (DAILY_CAP - sent_today).clamp(0, PER_RUN);
    let mut done = Drained::default();
    if room == 0 {
        return Ok(done);
    }
    let rows: Vec<OutboxRow> = db
        .all(
            &Select::all(&OUTBOX)
                .order_by("made_at", Order::Asc)
                .limit(u32::try_from(room).unwrap_or(0)),
        )
        .await?;
    let mut writes: Vec<Write> = Vec::new();
    // Each guardian is looked up once a run: lookups are few.
    let mut found: HashMap<String, Result<Option<String>, Unknown>> = HashMap::new();
    for mut row in rows {
        let warning = row.notice == Notice::Unopened.name();
        let seen = db
            .all::<EmailRow>(
                &Select::all(&SEEN)
                    .columns(&["email", "seen_at", "opened_at"])
                    .filter("sub", Op::Eq, row.to_sub.as_str())
                    .limit(1),
            )
            .await?
            .into_iter()
            .next();
        let delete = Delete::rows(&OUTBOX)
            .filter("mail_id", Op::Eq, row.mail_id.as_str())
            .into();
        let unopened = seen.as_ref().is_some_and(|seen| {
            seconds(seen.seen_at.max(seen.opened_at)) + unopened::WARN_AFTER < now
        });
        if warning && !unopened {
            done.dropped += 1;
            writes.push(delete);
            continue;
        }
        if warning {
            row.until_at = row.until_at.max(at(now + unopened::WARNED_FOR));
        }
        if !found.contains_key(&row.to_sub) {
            let answer = lookup.email_of(&row.to_sub, Why::Notice).await;
            found.insert(row.to_sub.clone(), answer);
        }
        let Ok(to) = address(&found[&row.to_sub], seen.as_ref()) else {
            done.waiting += 1;
            continue;
        };
        let mail = to.and_then(|email| compose(&row, email));
        match mail {
            None => {
                done.dropped += 1;
                writes.push(delete);
            }
            Some(mail) if sender.send(&mail).await => {
                done.sent += 1;
                writes.push(delete);
                if let Some(seen) = seen.filter(|_| warning) {
                    writes.push(unopened::warned(
                        &row.to_sub,
                        seen.seen_at,
                        seen.opened_at,
                        now,
                    ));
                }
            }
            Some(_) => done.failed += 1,
        }
    }
    if done.sent > 0 {
        writes.push(
            Insert::row(&MAIL_DAYS)
                .value("day", today)
                .value(
                    "sent",
                    sent_today + i64::try_from(done.sent).unwrap_or(i64::MAX),
                )
                .or_update(&["sent"])
                .into(),
        );
    }
    if !writes.is_empty() {
        db.write(&writes).await?;
    }
    Ok(done)
}
