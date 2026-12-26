//! Nothing is kept for ever (sparkhill decision 0006 item 8, rights phase
//! 4; plan `../docs/plans/2026-12-guardian-learner-expert-rights.md`).
//!
//! One Cron Trigger in `wrangler.toml`, [`CRON`], runs this Worker's
//! `scheduled` handler hourly, on its own origin (operate decision 0003:
//! a product's own scheduled work runs on its own origin; `chores
//! schedules` lists it). One trigger does both jobs.
//!
//! - Daily, in the run at [`SWEEP_HOUR`] UTC: [`sweep`] deletes unanswered requests and
//!   unused links past their 14 days, ended grants with their signed
//!   forms, expired invite codes, history past three years, and the
//!   learners of a guardian who hasn't signed in for 24 months, once a
//!   warning really went out [`WARNED_FOR`] before; it queues that
//!   21-month warning and the reminder 14 days before a share ends,
//!   and ends each school class whose 31 August has come
//!   ([`crate::schools::sweep`], rights phase 6).
//! - Every run: [`mail::drain`] sends the guardian emails
//!   that wait, while `GUARDIAN_MAIL` is on.
//!
//! Every step deletes a bounded batch through `product_db`, so the
//! daily row budget holds; a step that meets the budget stops the sweep,
//! and the next day carries on. Every delete here follows from the clock,
//! so after a D1 restore the next sweep deletes the same rows again; the
//! inactive deletes also write `account_deleted`, which
//! `restore/replay-deletes.sql` replays.
//!
//! Drawings (the newest 3 per letter or word, at most 12 months) are kept
//! only on the learner's device at consent levels 0 and 1, and Blue Eel
//! keeps none there yet; at level 2 the newest 3 kept for a grant go with
//! the grant.

pub mod mail;
pub mod tables;
#[cfg(test)]
mod tests;

use product_db::{Delete, Insert, Op, Order, Select, Update, Write};
use serde::Deserialize;

use crate::feedback::store::FeedbackDb as Db;
use crate::grants::tables::{FORMS, GRANTS, REQUESTS};
use crate::guardians::tables::{CODES, HISTORY};
use crate::guardians::{adult_of, at, history, seconds};
use mail::{About, Notice, queue_for_guardians};
use tables::{MAIL_DAYS, OUTBOX, REMINDED, SEEN};

/// The one Cron Trigger: hourly, seven minutes past.
pub const CRON: &str = "7 * * * *";

/// The UTC hour whose run also sweeps: 03:07 UTC, a quiet hour for US
/// families.
pub const SWEEP_HOUR: u64 = 3;

pub const DAY: u64 = 86_400;

/// Whether the run at `now` is the day's sweep.
#[must_use]
pub fn sweeps_at(now: u64) -> bool {
    (now % DAY) / 3_600 == SWEEP_HOUR
}

/// A guardian who hasn't signed in this long is warned by email.
pub const WARN_AFTER: u64 = 639 * DAY; // 21 months
/// ... and the learners only they look after are deleted at this, if the
/// warning was sent [`WARNED_FOR`] before.
pub const DELETE_AFTER: u64 = 730 * DAY; // 24 months
/// The least time between the warning's send and the delete: the longest
/// three months. A guardian nobody could warn keeps their account.
pub const WARNED_FOR: u64 = 92 * DAY;
/// History is the record of consent for three years; the delete trigger
/// on `blue_eel_learner_history` refuses anything younger. A day's margin
/// keeps the sweep clear of it.
pub const HISTORY_FOR: u64 = 1_095 * DAY + DAY;
/// The reminder before a share ends.
pub const REMIND_BEFORE: u64 = 14 * DAY;
/// How long the daily send counts are kept.
const MAIL_DAYS_FOR: u64 = 60;

/// The most of each kind one sweep handles. Each history row is one D1
/// statement, so these keep a run far inside Workers Paid's 1,000 queries
/// per invocation; anything left waits for the next day.
const REQUESTS_PER_RUN: u32 = 50;
const GRANTS_PER_RUN: u32 = 25;
const ACCOUNTS_PER_RUN: u32 = 5;
const WARNINGS_PER_RUN: u32 = 20;
const REMINDERS_PER_RUN: u32 = 20;

/// The history events the sweep writes. Each detail is a grant's or a
/// request's ID, or a reason; never a person.
pub mod event {
    /// A request or link nobody answered within its 14 days.
    pub const REQUEST_DROPPED: &str = "grant_request_dropped";
    /// A grant reached its end date.
    pub const GRANT_EXPIRED: &str = "grant_expired";
    /// The detail of `account_deleted` when the sweep deleted it.
    pub const INACTIVE: &str = "inactive 24 months";
}

/// What one sweep did.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Swept {
    pub requests: usize,
    pub grants: usize,
    pub accounts: usize,
    pub warned: usize,
    pub reminded: usize,
    /// School learners no guardian claimed, deleted on the 31 August
    /// after their class ended (rights phase 6, `crate::schools::sweep`).
    pub school_learners: usize,
    /// A step met the day's row budget or the database failed, so the rest
    /// waits for the next sweep.
    pub stopped: bool,
}

/// A request's or a grant's ID, learner and end date.
#[derive(Debug, Deserialize)]
struct Expiring {
    #[serde(alias = "request_id", alias = "grant_id")]
    id: String,
    learner_id: String,
    expires_at: i64,
}

#[derive(Debug, Deserialize)]
struct GrantEnd {
    grant_id: String,
    learner_id: String,
    email: String,
    expires_at: i64,
}

#[derive(Debug, Deserialize)]
struct SeenRow {
    sub: String,
}

#[derive(Debug, Deserialize)]
struct Unwarned {
    sub: String,
    email: String,
    seen_at: i64,
}

#[derive(Debug, Deserialize)]
struct SeenFull {
    email: String,
    seen_at: i64,
    warned_at: i64,
}

#[derive(Debug, Deserialize)]
struct ReminderRow {
    expires_at: i64,
}

/// `unix` seconds as a UTC date, `2026-12-22`.
#[must_use]
pub fn date(unix: u64) -> String {
    // Howard Hinnant's days-to-civil.
    let z = i64::try_from(unix / DAY).unwrap_or(0) + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02}")
}

/// After each guardian call: [`signed_in`], for an adult who answered the
/// adult question and wasn't blocked by it.
pub async fn seen<D: Db>(db: &D, sub: &str, email: Option<&str>, now: u64) {
    if let Ok(Some(adult)) = adult_of(db, sub).await
        && adult.blocked == 0
    {
        signed_in(db, sub, email, now).await;
    }
}

/// Records that the adult `sub` signed in, with the email Auth0 verified,
/// at most once a day unless the email changed or they had been warned.
/// `/api/me`, which Blue Eel asks after every sign-in, calls it too, so a
/// sign-in counts whichever page it opens. Best effort: a failure here
/// never fails the call.
pub async fn signed_in<D: Db>(db: &D, sub: &str, email: Option<&str>, now: u64) {
    let Ok(rows) = db
        .all::<SeenFull>(
            &Select::all(&SEEN)
                .columns(&["email", "seen_at", "warned_at"])
                .filter("sub", Op::Eq, sub)
                .limit(1),
        )
        .await
    else {
        return;
    };
    let email = email.map(|e| e.trim().to_lowercase());
    let fresh = rows.first().is_some_and(|r| {
        seconds(r.seen_at) + DAY > now
            && r.warned_at == 0
            && email.as_ref().is_none_or(|e| *e == r.email)
    });
    if fresh {
        return;
    }
    let kept = rows
        .into_iter()
        .next()
        .map_or_else(String::new, |r| r.email);
    let _ = db
        .write(&[Insert::row(&SEEN)
            .value("sub", sub)
            .value("email", email.unwrap_or(kept))
            .value("seen_at", at(now))
            .value("warned_at", 0_i64)
            .or_update(&["email", "seen_at", "warned_at"])
            .into()])
        .await;
}

/// The rows an account keeps only for retention and email, for the
/// account delete batch.
#[must_use]
pub fn delete_for_account(sub: &str) -> Vec<Write> {
    vec![
        Delete::rows(&SEEN).filter("sub", Op::Eq, sub).into(),
        Delete::rows(&OUTBOX).filter("to_sub", Op::Eq, sub).into(),
    ]
}

/// Emails still waiting about `learner`, for the learner delete batch:
/// they name the learner.
#[must_use]
pub fn delete_for_learner(learner: &str) -> Vec<Write> {
    vec![
        Delete::rows(&OUTBOX)
            .filter("learner_id", Op::Eq, learner)
            .into(),
    ]
}

/// The daily sweep, each step in its own batch.
pub async fn sweep<D: Db>(db: &D, now: u64) -> Swept {
    let mut swept = Swept::default();
    let steps: [Step; 8] = [
        Step::Requests,
        Step::Grants,
        Step::Clock,
        Step::Accounts,
        Step::Warnings,
        Step::Reminders,
        Step::Schools,
        Step::Tidy,
    ];
    for step in steps {
        if let Err(e) = run_step(db, step, now, &mut swept).await {
            #[cfg(target_arch = "wasm32")]
            worker::console_log!("retention stopped at {step:?}: {e}");
            #[cfg(not(target_arch = "wasm32"))]
            let _ = e;
            swept.stopped = true;
            break;
        }
    }
    swept
}

#[derive(Debug, Clone, Copy)]
enum Step {
    Requests,
    Grants,
    Clock,
    Accounts,
    Warnings,
    Reminders,
    Schools,
    Tidy,
}

async fn run_step<D: Db>(
    db: &D,
    step: Step,
    now: u64,
    swept: &mut Swept,
) -> Result<(), product_db::Error> {
    match step {
        Step::Requests => swept.requests = requests(db, now).await?,
        Step::Grants => swept.grants = grants(db, now).await?,
        Step::Clock => clock(db, now).await?,
        Step::Accounts => swept.accounts = accounts(db, now).await?,
        Step::Warnings => swept.warned = warnings(db, now).await?,
        Step::Reminders => swept.reminded = reminders(db, now).await?,
        Step::Schools => swept.school_learners = crate::schools::sweep(db, now).await?,
        Step::Tidy => tidy(db, now).await?,
    }
    Ok(())
}

/// The newest end date to delete up to: every row selected (oldest
/// first, `limit` of them), but none that tie with a row past the limit,
/// so each row deleted gets its history row.
fn cutoff(rows: &[Expiring], limit: u32) -> Option<i64> {
    let last = rows.last()?.expires_at;
    if rows.len() < limit as usize {
        return Some(last);
    }
    let cut = last - 1;
    // Every row selected ties: take them all, though the ties past the
    // limit then go without a history row, rather than never deleting.
    Some(if rows.iter().any(|r| r.expires_at <= cut) {
        cut
    } else {
        last
    })
}

/// Requests, links and waits for a signed form that nobody answered in
/// their 14 days.
async fn requests<D: Db>(db: &D, now: u64) -> Result<usize, product_db::Error> {
    let rows: Vec<Expiring> = db
        .all(
            &Select::all(&REQUESTS)
                .columns(&["request_id", "learner_id", "expires_at"])
                .filter("expires_at", Op::Le, at(now))
                .order_by("expires_at", Order::Asc)
                .limit(REQUESTS_PER_RUN),
        )
        .await?;
    let Some(cut) = cutoff(&rows, REQUESTS_PER_RUN) else {
        return Ok(0);
    };
    let ending: Vec<&Expiring> = rows.iter().filter(|r| r.expires_at <= cut).collect();
    let mut writes: Vec<Write> = ending
        .iter()
        .map(|r| history(&r.learner_id, "", event::REQUEST_DROPPED, &r.id, now))
        .collect();
    writes.push(
        Delete::rows(&REQUESTS)
            .filter("expires_at", Op::Le, cut)
            .into(),
    );
    db.write(&writes).await?;
    Ok(ending.len())
}

/// Grants past their end date, with their signed forms, the practice
/// they kept (`crate::grants::practice`) and their reminders. Their access already stopped at the end date: every read
/// checks it.
async fn grants<D: Db>(db: &D, now: u64) -> Result<usize, product_db::Error> {
    let rows: Vec<Expiring> = db
        .all(
            &Select::all(&GRANTS)
                .columns(&["grant_id", "learner_id", "expires_at"])
                .filter("expires_at", Op::Le, at(now))
                .order_by("expires_at", Order::Asc)
                .limit(GRANTS_PER_RUN),
        )
        .await?;
    let Some(cut) = cutoff(&rows, GRANTS_PER_RUN) else {
        return Ok(0);
    };
    let ending: Vec<&Expiring> = rows.iter().filter(|r| r.expires_at <= cut).collect();
    let mut writes: Vec<Write> = Vec::new();
    for r in &ending {
        writes.push(
            Delete::rows(&FORMS)
                .filter("form_id", Op::Eq, r.id.as_str())
                .into(),
        );
        writes.extend(crate::grants::practice::delete_grant(&r.id));
        writes.push(history(&r.learner_id, "", event::GRANT_EXPIRED, &r.id, now));
    }
    writes.push(
        Delete::rows(&GRANTS)
            .filter("expires_at", Op::Le, cut)
            .into(),
    );
    writes.push(
        Delete::rows(&REMINDED)
            .filter("expires_at", Op::Le, cut)
            .into(),
    );
    db.write(&writes).await?;
    Ok(ending.len())
}

/// What one statement each deletes by the clock: invite codes past their
/// end and history past three years.
async fn clock<D: Db>(db: &D, now: u64) -> Result<(), product_db::Error> {
    db.write(&[
        Delete::rows(&CODES)
            .filter("expires_at", Op::Le, at(now))
            .into(),
        Delete::rows(&HISTORY)
            .filter("at", Op::Lt, at(now.saturating_sub(HISTORY_FOR)))
            .into(),
    ])
    .await
}

/// Guardians not seen for 24 months and warned at least [`WARNED_FOR`]
/// ago: their account goes as if they deleted it themselves, so the
/// learners only they look after go, and a learner with another guardian
/// stays with them. Nobody is deleted without that warning.
async fn accounts<D: Db>(db: &D, now: u64) -> Result<usize, product_db::Error> {
    let rows: Vec<SeenRow> = db
        .all(
            &Select::all(&SEEN)
                .columns(&["sub"])
                .filter("seen_at", Op::Lt, at(now.saturating_sub(DELETE_AFTER)))
                .filter("warned_at", Op::Gt, 0_i64)
                .filter("warned_at", Op::Le, at(now.saturating_sub(WARNED_FOR)))
                .order_by("seen_at", Order::Asc)
                .limit(ACCOUNTS_PER_RUN),
        )
        .await?;
    let mut done = 0;
    for row in rows {
        let guardian = adult_of(db, &row.sub)
            .await?
            .is_some_and(|a| a.guardian != 0 && a.blocked == 0);
        let writes = if guardian {
            crate::guardians::rights::account_rows(db, &row.sub, event::INACTIVE, now)
                .await
                .map_err(|_| product_db::Error::Database {
                    message: "an inactive account could not be read".into(),
                })?
        } else {
            // Not a guardian (an expert, an educator, or someone the adult
            // question blocked): only the row that tracked them goes.
            delete_for_account(&row.sub)
        };
        db.write(&writes).await?;
        done += usize::from(guardian);
    }
    Ok(done)
}

/// Guardians not seen for 21 months, not yet warned: one email each waits
/// in the outbox. [`mail::drain`] records the warning when it is sent, so
/// one that was dropped unsent is queued again here. A guardian with no
/// email on file can't be warned, so nothing is queued.
async fn warnings<D: Db>(db: &D, now: u64) -> Result<usize, product_db::Error> {
    let rows: Vec<Unwarned> = db
        .all(
            &Select::all(&SEEN)
                .columns(&["sub", "email", "seen_at"])
                .filter("seen_at", Op::Lt, at(now.saturating_sub(WARN_AFTER)))
                .filter("warned_at", Op::Eq, 0_i64)
                .order_by("seen_at", Order::Asc)
                .limit(WARNINGS_PER_RUN),
        )
        .await?;
    let mut writes: Vec<Write> = Vec::new();
    let mut queued = 0;
    for row in &rows {
        let guardian = adult_of(db, &row.sub)
            .await?
            .is_some_and(|a| a.guardian != 0 && a.blocked == 0);
        if !guardian {
            // Nothing of theirs is deleted but this row, so there is
            // nothing to warn about: marked, it goes at 24 months.
            writes.push(
                Update::rows(&SEEN)
                    .set("warned_at", at(now))
                    .filter("sub", Op::Eq, row.sub.as_str())
                    .into(),
            );
        } else if !row.email.is_empty() && !mail::warning_waits(db, &row.sub).await? {
            let about = About {
                notice: Notice::Inactive,
                learner: "",
                email: "",
                until: seconds(row.seen_at) + DELETE_AFTER,
            };
            writes.push(mail::queue_to(&row.sub, "", about, now));
            queued += 1;
        }
    }
    if !writes.is_empty() {
        db.write(&writes).await?;
    }
    Ok(queued)
}

/// Shares ending within 14 days: each guardian is reminded once per end
/// date.
async fn reminders<D: Db>(db: &D, now: u64) -> Result<usize, product_db::Error> {
    let rows: Vec<GrantEnd> = db
        .all(
            &Select::all(&GRANTS)
                .columns(&["grant_id", "learner_id", "email", "expires_at"])
                .filter("expires_at", Op::Gt, at(now))
                .filter("expires_at", Op::Le, at(now + REMIND_BEFORE))
                .order_by("expires_at", Order::Asc)
                .limit(REMINDERS_PER_RUN * 2),
        )
        .await?;
    let mut done = 0;
    for row in rows {
        if done >= REMINDERS_PER_RUN as usize {
            break;
        }
        let reminded: Vec<ReminderRow> = db
            .all(
                &Select::all(&REMINDED)
                    .columns(&["expires_at"])
                    .filter("grant_id", Op::Eq, row.grant_id.as_str())
                    .limit(1),
            )
            .await?;
        if reminded.iter().any(|r| r.expires_at == row.expires_at) {
            continue;
        }
        let about = About {
            notice: Notice::Ending,
            learner: &row.learner_id,
            email: &row.email,
            until: seconds(row.expires_at),
        };
        let mut writes = queue_for_guardians(db, "", about, now).await?;
        writes.push(
            Insert::row(&REMINDED)
                .value("grant_id", row.grant_id.as_str())
                .value("expires_at", row.expires_at)
                .or_update(&["expires_at"])
                .into(),
        );
        db.write(&writes).await?;
        done += 1;
    }
    Ok(done)
}

/// Emails nobody could send in 7 days, and old daily send counts.
async fn tidy<D: Db>(db: &D, now: u64) -> Result<(), product_db::Error> {
    db.write(&[
        Delete::rows(&OUTBOX)
            .filter("made_at", Op::Lt, at(now.saturating_sub(mail::KEEP_UNSENT)))
            .into(),
        Delete::rows(&MAIL_DAYS)
            .filter("day", Op::Lt, at((now / DAY).saturating_sub(MAIL_DAYS_FOR)))
            .into(),
    ])
    .await
}
