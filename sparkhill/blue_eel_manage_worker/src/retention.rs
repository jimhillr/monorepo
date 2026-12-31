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
//!   forms, expired invite codes and history past three years, the
//!   experts' logs among it, and queues the reminder 14 days before a
//!   share ends. Then it emails the
//!   guardian of a family account nobody opened for almost three years, and
//!   deletes it at three ([`unopened`]; Jim, 2026-12-30).
//! - Every run: [`mail::drain`] sends the guardian emails
//!   that wait, while `GUARDIAN_MAIL` is on.
//!
//! Every step deletes a bounded batch through `product_db`, so the
//! daily row budget holds; a step that meets the budget stops the sweep,
//! and the next day carries on. Every delete here follows from the clock,
//! so after a D1 restore the next sweep deletes the same rows again; an
//! account it deleted is in the history, which `restore/replay-deletes.sql`
//! replays.
//!
//! Drawings (the newest 3 per letter or word, at most 12 months) are kept
//! only on the learner's device at consent levels 0 and 1, and Blue Eel
//! keeps none there yet; at level 2 the newest 3 kept for a grant go with
//! the grant.

pub mod mail;
pub mod tables;
#[cfg(test)]
mod tests;
pub mod unopened;
#[cfg(test)]
mod unopened_tests;

use auth_sdk_authz::access::{ACCESS_LOG, FLAGS_LOG};
use product_db::{Delete, Insert, Op, Order, Select, Write};
use serde::Deserialize;

use crate::feedback::store::FeedbackDb as Db;
use crate::grants::called;
use crate::grants::tables::{FORMS, GRANTS, REQUESTS};
use crate::guardians::tables::{CODES, HISTORY};
use crate::guardians::{adult_of, at, history, seconds};
use crate::{feedback, tracings};
use mail::{About, Notice, queue_for_guardians};
use tables::{ACCESS_HISTORY, FLAG_HISTORY, HISTORY_STARTS, MAIL_DAYS, OUTBOX, REMINDED, SEEN};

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

/// History is the record of consent for three years; the delete trigger
/// on `blue_eel_learner_history` refuses anything younger, and so do the
/// experts' logs' (migration 0033). A day's margin keeps the sweep clear of
/// them.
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
const REMINDERS_PER_RUN: u32 = 20;

/// The history events the sweep writes. Each detail is a grant's or a
/// request's ID, or a reason; never a person.
pub mod event {
    /// A request or link nobody answered within its 14 days.
    pub const REQUEST_DROPPED: &str = "grant_request_dropped";
    /// A grant reached its end date.
    pub const GRANT_EXPIRED: &str = "grant_expired";
}

/// What one sweep did.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Swept {
    pub requests: usize,
    pub grants: usize,
    pub reminded: usize,
    /// Guardians to be emailed that their account will be deleted.
    pub warned: usize,
    /// Accounts nobody opened for three years.
    pub unopened: unopened::Deleted,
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
    label: Option<String>,
    email: String,
    expires_at: i64,
}

#[derive(Debug, Deserialize)]
struct SeenFull {
    email: String,
    seen_at: i64,
    warned_at: i64,
}

/// A row of a hash-chained log.
#[derive(Debug, Deserialize)]
struct Link {
    id: i64,
    hash: String,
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
        let _ = signed_in(db, sub, email, now).await;
    }
}

/// Records that the adult `sub` signed in, with the email Auth0 verified,
/// once each UTC day, so a count of the adults seen in 30 days is exact
/// ([`crate::usage::adults`]), and again if the email changed or they had
/// been warned that their account will be deleted ([`unopened`]).
/// `/api/me`, which Blue Eel asks after every sign-in, calls it too, so a
/// sign-in counts whichever page it opens.
///
/// # Errors
///
/// When somebody who was warned signed in and it couldn't be kept: they came
/// to keep their account, so they must not be told all is well. For anyone
/// else the next sign-in is soon enough, and it is no error.
pub async fn signed_in<D: Db>(
    db: &D,
    sub: &str,
    email: Option<&str>,
    now: u64,
) -> Result<(), product_db::Error> {
    let rows = db
        .all::<SeenFull>(
            &Select::all(&SEEN)
                .columns(&["email", "seen_at", "warned_at"])
                .filter("sub", Op::Eq, sub)
                .limit(1),
        )
        .await?;
    let email = email.map(|e| e.trim().to_lowercase());
    let fresh = rows.first().is_some_and(|r| {
        seconds(r.seen_at) / DAY == now / DAY
            && r.warned_at == 0
            && email.as_ref().is_none_or(|e| *e == r.email)
    });
    if fresh {
        return Ok(());
    }
    let warned = rows.first().is_some_and(|r| r.warned_at != 0);
    let kept = rows
        .into_iter()
        .next()
        .map_or_else(String::new, |r| r.email);
    let written = db
        .write(&[Insert::row(&SEEN)
            .value("sub", sub)
            .value("email", email.unwrap_or(kept))
            .value("seen_at", at(now))
            .value("opened_at", at(now))
            .value("warned_at", 0_i64)
            .or_update(&["email", "seen_at", "opened_at", "warned_at"])
            .into()])
        .await;
    if warned { written } else { Ok(()) }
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

/// The daily sweep, each step in its own batch. `sample` is the database
/// pinned to sample rows, for what a deleted account left as a persona.
pub async fn sweep<D: Db, S: Db>(db: &D, sample: &S, now: u64) -> Swept {
    let mut swept = Swept::default();
    let steps: [Step; 8] = [
        Step::Requests,
        Step::Grants,
        Step::Clock,
        Step::Logs,
        Step::Reminders,
        Step::Tidy,
        // Last: they take the most queries, and nothing waits for them.
        Step::Warnings,
        Step::Unopened,
    ];
    for step in steps {
        if let Err(e) = run_step(db, sample, step, now, &mut swept).await {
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
    Logs,
    Reminders,
    Tidy,
    Warnings,
    Unopened,
}

async fn run_step<D: Db, S: Db>(
    db: &D,
    sample: &S,
    step: Step,
    now: u64,
    swept: &mut Swept,
) -> Result<(), product_db::Error> {
    match step {
        Step::Requests => swept.requests = requests(db, now).await?,
        Step::Grants => swept.grants = grants(db, now).await?,
        Step::Clock => clock(db, now).await?,
        Step::Logs => logs(db, now).await?,
        Step::Reminders => swept.reminded = reminders(db, now).await?,
        Step::Tidy => tidy(db, now).await?,
        Step::Warnings => swept.warned = unopened::warn(db, now).await?,
        Step::Unopened => swept.unopened = unopened::delete(db, sample, now).await?,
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

/// The experts' logs past three years: who had which access, the flags set
/// for someone, and the changes to notes, answers and tracings. The first
/// two are hash-chained, so the last row to go leaves its number and hash
/// as the start the chain goes on from (`auth_sdk_authz::access::ended`).
/// All in one batch: no row goes without the start that covers it.
async fn logs<D: Db>(db: &D, now: u64) -> Result<(), product_db::Error> {
    let before = at(now.saturating_sub(HISTORY_FOR));
    let mut writes: Vec<Write> = Vec::new();
    for (log, table) in [(ACCESS_LOG, &ACCESS_HISTORY), (FLAGS_LOG, &FLAG_HISTORY)] {
        let last: Vec<Link> = db
            .all(
                &Select::all(table)
                    .columns(&["id", "hash"])
                    .filter("at", Op::Lt, before)
                    .order_by("id", Order::Desc)
                    .limit(1),
            )
            .await?;
        let Some(last) = last.into_iter().next() else {
            continue;
        };
        writes.push(
            Insert::row(&HISTORY_STARTS)
                .value("log", log)
                .value("id", last.id)
                .value("hash", last.hash)
                .or_update(&["id", "hash"])
                .into(),
        );
        writes.push(Delete::rows(table).filter("id", Op::Le, last.id).into());
    }
    for table in [&feedback::tables::HISTORY, &tracings::tables::HISTORY] {
        writes.push(Delete::rows(table).filter("at", Op::Lt, before).into());
    }
    db.write(&writes).await
}

/// Shares ending within 14 days: each guardian is reminded once per end
/// date.
async fn reminders<D: Db>(db: &D, now: u64) -> Result<usize, product_db::Error> {
    let rows: Vec<GrantEnd> = db
        .all(
            &Select::all(&GRANTS)
                .columns(&["grant_id", "learner_id", "label", "email", "expires_at"])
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
            who: called(row.label.as_deref(), &row.email),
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
