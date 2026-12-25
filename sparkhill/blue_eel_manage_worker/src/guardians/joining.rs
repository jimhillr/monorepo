//! How a learner gets a guardian by code (sparkhill decision 0006 items 1
//! and 10): which codes work, and one join at a time.
//!
//! A school learner's first guardian joins with the teacher's claim code.
//! Once a learner has a guardian, only that guardian's own invite adds
//! another: a claim code opens nothing from then on, whenever it was made.
//!
//! Joining is several reads and then one batch, so each join also writes a
//! history row whose ID comes from the joins before it ([`joined`]). Two
//! people joining the same learner at the same moment write the same ID,
//! the database refuses the second batch whole, and [`accept`] looks again
//! at what the first left.

use product_db::{Delete, Insert, Op, Order, Select, Write};
use serde::Deserialize;

use super::tables::{CODES, GUARDIANS, HISTORY};
use super::wire::{MAX_GUARDIANS, MAX_LEARNERS};
use super::{
    CodeRow, Request, TOO_MANY_WRONG, WRONG_CODE, WRONG_CODES, WRONG_EVENT, at, count,
    guardians_of, history, learner_ids, live_code, must_guard, not_saved, unreadable, wrong_codes,
};
use crate::api::ApiResponse;
use crate::feedback::check::id as row_id;
use crate::feedback::store::FeedbackDb as Db;

/// The history event for a guardian who joined by code; its detail is who
/// made the code.
const JOINED: &str = "guardian_added";

/// The most earlier joins read for [`joined`]'s ID, newest first.
const JOINS_READ: u32 = 100;

/// A code that adds a guardian to a learner.
#[derive(Debug)]
pub(crate) enum Opens {
    /// A second guardian's invite, from the learner's guardian.
    Invite(CodeRow),
    /// A school learner's claim code, from their teacher.
    Claim(CodeRow),
}

#[derive(Debug, Deserialize)]
struct IdRow {
    id: String,
}

/// What the code typed as `typed` opens at `now`: an invite whose maker
/// still looks after the learner, or a claim code for a learner no
/// guardian looks after yet.
///
/// # Errors
///
/// A 503 when the database can't be read.
pub(crate) async fn opens<D: Db>(
    db: &D,
    typed: &str,
    now: u64,
) -> Result<Option<Opens>, ApiResponse> {
    if let Some(code) = live_code(db, typed, "invite", now).await? {
        let maker = guardians_of(&code.learner_id).filter("guardian_sub", Op::Eq, &*code.made_by);
        let guards = count(db, maker).await.map_err(|_| unreadable())? > 0;
        return Ok(guards.then_some(Opens::Invite(code)));
    }
    let Some(code) = live_code(db, typed, crate::schools::CLAIM, now).await? else {
        return Ok(None);
    };
    let taken = has_guardian(db, &code.learner_id).await?;
    Ok((!taken).then_some(Opens::Claim(code)))
}

/// Whether anyone looks after `learner`.
///
/// # Errors
///
/// A 503 when the database can't be read.
pub(crate) async fn has_guardian<D: Db>(db: &D, learner: &str) -> Result<bool, ApiResponse> {
    let guardians = count(db, guardians_of(learner))
        .await
        .map_err(|_| unreadable())?;
    Ok(guardians > 0)
}

/// `req.sub` joins the learner the code typed as `typed` opens.
///
/// # Errors
///
/// The refusal to send; nothing is saved then but a wrong try's count.
pub(super) async fn accept<D: Db>(
    db: &D,
    req: Request<'_>,
    typed: &str,
) -> Result<(), ApiResponse> {
    let writes = joining(db, req, typed).await?;
    if db.write(&writes).await.is_ok() {
        return Ok(());
    }
    // Someone else may have joined since the reads: check it all again.
    let writes = joining(db, req, typed).await?;
    db.write(&writes).await.map_err(|error| not_saved(&error))
}

/// What `req.sub` joining with `typed` writes, in one batch.
async fn joining<D: Db>(db: &D, req: Request<'_>, typed: &str) -> Result<Vec<Write>, ApiResponse> {
    let wrong = wrong_codes(db, req.sub, req.now).await?;
    if wrong >= WRONG_CODES {
        return Err(ApiResponse::error(429, TOO_MANY_WRONG));
    }
    let (code, claiming) = match opens(db, typed, req.now).await? {
        Some(Opens::Invite(code)) => (code, false),
        Some(Opens::Claim(code)) => (code, true),
        None => {
            // Counted in the history before answering, so the next try
            // sees it.
            let try_number = (wrong + 1).to_string();
            db.write(&[history("", req.sub, WRONG_EVENT, &try_number, req.now)])
                .await
                .map_err(|e| not_saved(&e))?;
            return Err(ApiResponse::error(404, WRONG_CODE));
        }
    };
    let used = Delete::rows(&CODES)
        .filter("code_hash", Op::Eq, code.code_hash.as_str())
        .into();
    let learner = code.learner_id.as_str();
    if must_guard(db, req.sub, learner).await.is_ok() {
        return Ok(vec![used]);
    }
    has_room(db, req.sub, learner).await?;
    let mut writes = vec![
        joined(db, learner, req.sub, &code.made_by, req.now).await?,
        Insert::row(&GUARDIANS)
            .value("learner_id", learner)
            .value("guardian_sub", req.sub)
            .value("since", at(req.now))
            .into(),
        used,
    ];
    if claiming {
        // A school learner's claim code (rights phase 6): they stay with
        // this guardian when the class ends.
        writes.extend(crate::schools::claim(
            learner,
            req.sub,
            &code.made_by,
            req.now,
        ));
    }
    Ok(writes)
}

/// Refuses when `learner` has all the guardians they can, or `sub` all the
/// learners.
async fn has_room<D: Db>(db: &D, sub: &str, learner: &str) -> Result<(), ApiResponse> {
    let guardians = count(db, guardians_of(learner))
        .await
        .map_err(|_| unreadable())?;
    if guardians >= MAX_GUARDIANS {
        return Err(ApiResponse::error(
            400,
            "a learner can have up to 2 guardians",
        ));
    }
    let mine = learner_ids(db, sub).await.map_err(|_| unreadable())?;
    if mine.len() >= MAX_LEARNERS {
        return Err(ApiResponse::error(
            400,
            "a guardian can look after up to 10 learners",
        ));
    }
    Ok(())
}

/// The history row for `sub` joining `learner` with a code `made_by`
/// someone. Its ID is the hash of the learner and the joins already in
/// their history, so of two joins that read the same history only one is
/// ever saved.
async fn joined<D: Db>(
    db: &D,
    learner: &str,
    sub: &str,
    made_by: &str,
    now: u64,
) -> Result<Write, ApiResponse> {
    let before: Vec<IdRow> = db
        .all(
            &Select::all(&HISTORY)
                .columns(&["id"])
                .filter("learner_id", Op::Eq, learner)
                .filter("event", Op::Eq, JOINED)
                .order_by("at", Order::Desc)
                .limit(JOINS_READ),
        )
        .await
        .map_err(|_| unreadable())?;
    let mut ids: Vec<&str> = before.iter().map(|row| row.id.as_str()).collect();
    ids.sort_unstable();
    let mut parts = vec!["joined", learner];
    parts.extend(ids);
    Ok(Insert::row(&HISTORY)
        .value("id", row_id(&parts))
        .value("at", at(now))
        .value("learner_id", learner)
        .value("actor", sub)
        .value("event", JOINED)
        .value("detail", made_by)
        .into())
}
