//! A family account nobody opens for three years is deleted, once its
//! guardian was emailed (sparkhill decision 0006 item 8; Jim, 2026-12-30:
//! "Delete after 3 unopened years").
//!
//! - **Opened** is the later of [`SEEN`]'s `seen_at` and `opened_at`: the
//!   guardian signed in, started a learner session or changed something, or
//!   an educator started a session for a learner only this guardian looks
//!   after. For accounts from before the rule it is the day migration 0036
//!   ran, at the earliest.
//! - **Warned**: [`warn`] queues one email after [`WARN_AFTER`].
//!   [`super::mail::drain`] writes `warned_at` only once the email was
//!   accepted for sending, so one that failed, was dropped, or waits while
//!   `GUARDIAN_MAIL` is off never counts. Opening the account clears it.
//! - **Deleted**: [`delete`] deletes an account [`DELETE_AFTER`] it was
//!   opened and [`WARNED_FOR`] after the warning, and not before the day the
//!   email named is over everywhere. It is the guardian's own **Delete only
//!   my Blue Eel data**: at once, for good, and the jimhillr account stays.
//!
//! It leaves alone: a guardian with no email on file, somebody the admin
//! appointed (the admin removes them first), an account in its 90 days to
//! undo a delete, and a learner's last guardian while the other one has
//! those 90 days running.

use product_db::{Error, Op, Order, Select, Update, Write};
use serde::Deserialize;

use super::mail::{self, About, Notice};
use super::tables::SEEN;
use super::{DAY, delete_for_account};
use crate::closing::tables::APPOINTMENTS;
use crate::feedback::store::FeedbackDb as Db;
use crate::guardians::rights::delete_everything;
use crate::guardians::tables::HISTORY;
use crate::guardians::{adult_of, at, count, guardians_of, learner_ids, seconds};
use crate::sessions::educator;

/// Three years, the longest they can be.
pub const DELETE_AFTER: u64 = 1_096 * DAY;
/// The least time between the email and the delete.
pub const WARNED_FOR: u64 = 92 * DAY;
/// An account nobody opened this long gets the email.
pub const WARN_AFTER: u64 = DELETE_AFTER - WARNED_FOR;
/// The day the email names is a UTC day; this is past its end in every time
/// zone.
const DAY_IS_OVER: u64 = 2 * DAY;

/// The detail of `account_deleted` when this deleted it.
pub const DETAIL: &str = "not opened for three years";

/// How many rows a run looks at, so ones it leaves alone never keep it from
/// the rest.
const LOOK_AT: u32 = 50;
/// The most emails one run queues, and accounts one run deletes: a full
/// family takes about 200 queries, and a run may make 1,000.
const WARNINGS_PER_RUN: usize = 10;
const DELETES_PER_RUN: usize = 2;
/// How many that can't be deleted a run passes over.
const FAILURES_PER_RUN: usize = 5;

#[derive(Debug, Clone, Deserialize)]
struct Row {
    sub: String,
    seen_at: i64,
    opened_at: i64,
    warned_at: i64,
}

impl Row {
    fn opened(&self) -> u64 {
        seconds(self.seen_at.max(self.opened_at))
    }

    /// Whether the email went out for this time away, not an earlier one.
    fn warned(&self) -> bool {
        self.warned_at > 0 && seconds(self.warned_at) >= self.opened() + WARN_AFTER
    }

    fn may_go(&self, now: u64) -> bool {
        self.warned()
            && self.opened() + DELETE_AFTER + DAY_IS_OVER <= now
            && seconds(self.warned_at) + WARNED_FOR + DAY_IS_OVER <= now
    }
}

/// What one run deleted.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Deleted {
    pub accounts: usize,
    /// Accounts that couldn't be deleted and are tried again tomorrow.
    pub failed: usize,
}

/// The last day the guardian can sign in to keep the account.
#[must_use]
pub fn keep_until(opened: u64, sent: u64) -> u64 {
    (opened + DELETE_AFTER).max(sent + WARNED_FOR)
}

fn rows_not_opened_since(cut: u64) -> Select {
    Select::all(&SEEN)
        .columns(&["sub", "seen_at", "opened_at", "warned_at"])
        .filter("seen_at", Op::Lt, at(cut))
        .filter("opened_at", Op::Lt, at(cut))
        .order_by("opened_at", Order::Asc)
        .limit(LOOK_AT)
}

async fn row_of<D: Db>(db: &D, sub: &str) -> Result<Option<Row>, Error> {
    let rows: Vec<Row> = db
        .all(
            &Select::all(&SEEN)
                .columns(&["sub", "seen_at", "opened_at", "warned_at"])
                .filter("sub", Op::Eq, sub)
                .limit(1),
        )
        .await?;
    Ok(rows.into_iter().next())
}

/// Whether an account not opened since `cut` is still to be warned about or
/// deleted. It also puts right what the rows alone don't say: an educator's
/// session with a learner only this guardian looks after moves `opened_at`,
/// and somebody who looks after nobody loses only this row.
async fn unopened_family<D: Db>(db: &D, row: &Row, cut: u64) -> Result<bool, Error> {
    let guardian = adult_of(db, &row.sub)
        .await?
        .is_some_and(|a| a.guardian != 0 && a.blocked == 0);
    if !guardian {
        // An educator's or expert's account stays; when they last signed in,
        // and their email, are of no more use.
        db.write(&delete_for_account(&row.sub)).await?;
        return Ok(false);
    }
    let appointed = Select::all(&APPOINTMENTS).filter("sub", Op::Eq, row.sub.as_str());
    if count(db, appointed).await? > 0 {
        return Ok(false);
    }
    let mut only_theirs = Vec::new();
    for learner in learner_ids(db, &row.sub).await? {
        if count(db, guardians_of(&learner)).await? > 1 {
            continue;
        }
        // The other guardian deleted their account and may still keep it:
        // the learner must be there if they do.
        if count(db, guardians_of(&learner).including_deleted()).await? > 1 {
            return Ok(false);
        }
        only_theirs.push(learner);
    }
    let Some(practiced) = newest_educator_session(db, only_theirs, cut).await? else {
        return Ok(true);
    };
    db.write(&[opened(&row.sub, practiced)]).await?;
    Ok(false)
}

#[derive(Deserialize)]
struct AtRow {
    at: i64,
}

/// When an educator last started a session for any of `learners`, if that
/// was at `cut` or later.
async fn newest_educator_session<D: Db>(
    db: &D,
    learners: Vec<String>,
    cut: u64,
) -> Result<Option<u64>, Error> {
    if learners.is_empty() {
        return Ok(None);
    }
    let rows: Vec<AtRow> = db
        .all(
            &Select::all(&HISTORY)
                .columns(&["at"])
                .any_of("learner_id", learners)
                .filter("event", Op::Eq, educator::event::STARTED)
                .filter("at", Op::Ge, at(cut))
                .order_by("at", Order::Desc)
                .limit(1),
        )
        .await?;
    Ok(rows.first().map(|r| seconds(r.at)))
}

/// `sub`'s account was opened at `when`, so an earlier warning is void.
#[must_use]
pub fn opened(sub: &str, when: u64) -> Write {
    Update::rows(&SEEN)
        .set("opened_at", at(when))
        .set("warned_at", 0_i64)
        .filter("sub", Op::Eq, sub)
        .into()
}

/// The email to `row`'s guardian was accepted for sending at `now`. If they
/// opened the account since it was read, nothing is written: they came back.
#[must_use]
pub fn warned(sub: &str, seen_at: i64, opened_at: i64, now: u64) -> Write {
    Update::rows(&SEEN)
        .set("warned_at", at(now))
        .filter("sub", Op::Eq, sub)
        .filter("seen_at", Op::Eq, seen_at)
        .filter("opened_at", Op::Eq, opened_at)
        .into()
}

/// Queues the email for accounts nobody opened for [`WARN_AFTER`], and
/// again for one that was dropped unsent.
///
/// # Errors
///
/// The database's.
pub async fn warn<D: Db>(db: &D, now: u64) -> Result<usize, Error> {
    let cut = now.saturating_sub(WARN_AFTER);
    let unwarned = rows_not_opened_since(cut)
        .filter("warned_at", Op::Eq, 0_i64)
        .filter("email", Op::Ne, "");
    let mut queued = 0;
    for row in db.all::<Row>(&unwarned).await? {
        if queued == WARNINGS_PER_RUN {
            break;
        }
        if mail::warning_waits(db, &row.sub).await? || !unopened_family(db, &row, cut).await? {
            continue;
        }
        let about = About {
            notice: Notice::Unopened,
            learner: "",
            email: "",
            until: keep_until(row.opened(), now),
        };
        db.write(&[mail::queue_to(&row.sub, "", about, now)])
            .await?;
        queued += 1;
    }
    Ok(queued)
}

/// Deletes the accounts nobody opened for three years whose guardian was
/// emailed in time. `sample` is the database pinned to sample rows. One that
/// can't be deleted never keeps the others from it.
///
/// # Errors
///
/// The database's, when the day's row budget is met or the accounts can't
/// be read.
pub async fn delete<D: Db, S: Db>(db: &D, sample: &S, now: u64) -> Result<Deleted, Error> {
    let cut = now.saturating_sub(DELETE_AFTER + DAY_IS_OVER);
    let due = rows_not_opened_since(cut)
        .filter("warned_at", Op::Gt, 0_i64)
        .filter(
            "warned_at",
            Op::Le,
            at(now.saturating_sub(WARNED_FOR + DAY_IS_OVER)),
        );
    let mut done = Deleted::default();
    for row in db.all::<Row>(&due).await? {
        if done.accounts == DELETES_PER_RUN || done.failed == FAILURES_PER_RUN {
            break;
        }
        match delete_one(db, sample, &row, cut, now).await {
            Ok(deleted) => done.accounts += usize::from(deleted),
            Err(over @ Error::OverBudget { .. }) => return Err(over),
            Err(_) => done.failed += 1,
        }
    }
    Ok(done)
}

async fn delete_one<D: Db, S: Db>(
    db: &D,
    sample: &S,
    row: &Row,
    cut: u64,
    now: u64,
) -> Result<bool, Error> {
    if !unopened_family(db, row, cut).await? {
        return Ok(false);
    }
    let writes = delete_everything(db, sample, &row.sub, DETAIL, now)
        .await
        .map_err(|refusal| Error::Database {
            message: format!("an unopened account could not be read ({})", refusal.status),
        })?;
    // Read again just before the delete: they may have come back meanwhile.
    if !row_of(db, &row.sub).await?.is_some_and(|r| r.may_go(now)) {
        return Ok(false);
    }
    db.write(&writes).await?;
    Ok(true)
}
