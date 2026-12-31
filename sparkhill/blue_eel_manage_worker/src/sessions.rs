//! Timed learner sessions (sparkhill decision 0006 item 4, as amended
//! 2026-12-13; Blue Eel's side is `../blue_eel/src/learner_session.rs`).
//!
//! Jim, 2026-12-13: "A guardian should sign in and then approve learners
//! access for a set amount of time in which that session is approved for
//! that amount of time." A guardian signs in to Blue Eel on the tablet,
//! picks a length, and the learner taps their picture: Blue Eel `POST`s
//! [`wire::SessionAction::Start`] here with the guardian's token. The
//! session is two rows in the append-only learner history, started (with
//! when it ends) and, if it ends early, ended; nothing else is kept.
//!
//! [`live`] is the check every later learner call makes first: the caller
//! is a guardian of the learner, and their session with that learner has
//! neither ended nor run out of time, and no guardian paused the learner.
//! Deleting a learner or leaving as a guardian (phase 2) ends it at once,
//! because the guardian check fails; pausing does too.
//!
//! An educator starts one the same way for a learner shared with them
//! (decision 0006 item 10, [`educator`]); its history
//! events are its own, so neither adult's session ever stands for the
//! other's.
//!
//! The Worker answers 503 while `GUARDIAN_SIGN_UP` is off
//! ([`route::answer_session`]).

pub mod educator;
#[cfg(test)]
mod educator_tests;
pub mod route;
pub mod wire;

use product_db::{Op, Order, Select};
use serde::Deserialize;

use crate::agreements::newest_for;
use crate::api::ApiResponse;
use crate::feedback::store::FeedbackDb as Db;
use crate::grants::wire::Scope;
use crate::guardians::check::NOT_CONFIRMED;
use crate::guardians::rights;
use crate::guardians::tables::{HISTORY, LEARNERS};
use crate::guardians::{
    LearnerRow, adult_of, history, learner_ids, must_guard, not_saved, unreadable,
};
use wire::{Kept, LENGTHS, LiveSession, SessionAction, SessionLearner, SessionPage};

/// The history event a session starts with; its detail is `ends <seconds>`.
/// What starting a session says to an adult with no learners yet.
pub const NOT_A_GUARDIAN: &str =
    "only a guardian can start a learner session; add your learners under My learners first";

pub const STARTED: &str = "learner_session_started";

/// The history event of a session ended before its time.
pub const ENDED: &str = "learner_session_ended";

/// What a call for a session that has ended says.
pub const SESSION_OVER: &str =
    "this learner session has ended; a guardian needs to start a new one";

/// One guardian's request to [`wire::SESSION_PATH`].
#[derive(Debug, Clone, Copy)]
pub struct Request<'a> {
    /// Their Auth0 `sub`.
    pub sub: &'a str,
    /// Whether the token carried a verified email (decision 0006 item 2).
    pub verified: bool,
    /// Whether `LEARNER_SHARING` is on: only then is practice kept.
    pub sharing: bool,
    /// Whether sharing is on for them, so they may start a session for a learner
    /// shared with them.
    pub teaching: bool,
    /// Upper case.
    pub method: &'a str,
    pub body: &'a str,
    /// Seconds since the Unix epoch.
    pub now: u64,
}

#[derive(Debug, Deserialize)]
struct EventRow {
    at: i64,
    detail: String,
}

/// When `sub`'s session with `learner` ends, if it is still running at
/// `now`. It doesn't check that `sub` is still a guardian; [`check`] does
/// both.
///
/// # Errors
///
/// When the history can't be read.
pub async fn live<D: Db>(
    db: &D,
    sub: &str,
    learner: &str,
    now: u64,
) -> Result<Option<u64>, product_db::Error> {
    running_until(db, (STARTED, ENDED), sub, learner, now).await
}

/// When the session `sub` started with `learner` under the `events`
/// (started, ended) ends, if it is still running at `now`: the newest
/// start, with no end since and its time not up.
///
/// # Errors
///
/// When the history can't be read.
pub(crate) async fn running_until<D: Db>(
    db: &D,
    (started_event, ended_event): (&str, &str),
    sub: &str,
    learner: &str,
    now: u64,
) -> Result<Option<u64>, product_db::Error> {
    let newest = |event: &str| {
        Select::all(&HISTORY)
            .columns(&["at", "detail"])
            .filter("learner_id", Op::Eq, learner)
            .filter("actor", Op::Eq, sub)
            .filter("event", Op::Eq, event)
            .order_by("at", Order::Desc)
            .limit(1)
    };
    let started: Vec<EventRow> = db.all(&newest(started_event)).await?;
    let Some(start) = started.into_iter().next() else {
        return Ok(None);
    };
    let Some(ends_at) = start
        .detail
        .strip_prefix("ends ")
        .and_then(|s| s.parse::<u64>().ok())
    else {
        return Ok(None);
    };
    if ends_at <= now {
        return Ok(None);
    }
    // An end in the same second as the start counts: when in doubt, over.
    let ended: Vec<EventRow> = db
        .all(&newest(ended_event).filter("at", Op::Ge, start.at))
        .await?;
    Ok(ended.is_empty().then_some(ends_at))
}

/// The check every learner call makes first: `sub` is one of `learner`'s
/// guardians and their session with them is running. `Ok` with when it
/// ends, or the refusal to send.
///
/// # Errors
///
/// A 404 for anyone who isn't the learner's guardian (as for a learner
/// who doesn't exist), a 403 once the session is over, a 503 when the
/// database can't be read.
pub async fn check<D: Db>(db: &D, sub: &str, learner: &str, now: u64) -> Result<u64, ApiResponse> {
    must_guard(db, sub, learner).await?;
    if rights::paused(db, learner).await? {
        return Err(ApiResponse::error(403, rights::PAUSED));
    }
    match live(db, sub, learner, now).await {
        Ok(Some(ends_at)) => Ok(ends_at),
        Ok(None) => Err(ApiResponse::error(403, SESSION_OVER)),
        Err(_) => Err(unreadable()),
    }
}

/// `GET` or `POST` [`wire::SESSION_PATH`] for a signed-in adult, while
/// `GUARDIAN_SIGN_UP` is on.
pub async fn handle<D: Db>(db: &D, req: Request<'_>) -> ApiResponse {
    if !req.verified {
        return ApiResponse::error(
            403,
            "sign in with an email your jimhillr account has verified first",
        );
    }
    if req.method == "POST" && SessionAction::body_by_educator(req.body) {
        return educator::handle(db, req).await;
    }
    match adult_of(db, req.sub).await {
        Err(_) => return unreadable(),
        Ok(Some(adult)) if adult.blocked != 0 => return ApiResponse::error(403, NOT_CONFIRMED),
        Ok(Some(adult)) if adult.guardian != 0 => {}
        // An adult who hasn't confirmed as a guardian yet sees an empty
        // picker, whose My learners asks the adult question and adds
        // learners (one app per product, standards decision 0044).
        Ok(_) if req.method != "POST" => {
            return ApiResponse::json(
                200,
                &serde_json::json!(SessionPage {
                    learners: Vec::new(),
                    lengths: LENGTHS.to_vec(),
                    running: Vec::new(),
                }),
            );
        }
        Ok(_) => return ApiResponse::error(403, NOT_A_GUARDIAN),
    }
    if req.method != "POST" {
        return match page(db, req.sub, req.now).await {
            Ok(page) => ApiResponse::json(200, &serde_json::json!(page)),
            Err(_) => unreadable(),
        };
    }
    let Ok(action) = serde_json::from_str::<SessionAction>(req.body) else {
        return ApiResponse::error(400, "that isn't a learner session action");
    };
    match action {
        SessionAction::Start {
            learner, minutes, ..
        } => start(db, req, &learner, minutes).await,
        SessionAction::Check { learner, .. } => match check(db, req.sub, &learner, req.now).await {
            Ok(ends_at) => running(db, req, &learner, ends_at).await,
            Err(refusal) => refusal,
        },
        SessionAction::End { learner, .. } => end(db, req, &learner).await,
        SessionAction::Practice { learner, tracing } => practice(db, req, &learner, &tracing).await,
        // Only an educator's session takes it, handled above.
        SessionAction::Tried { .. } => {
            ApiResponse::error(400, "that isn't a learner session action")
        }
    }
}

/// What Blue Eel should send of `learner`'s finished tracings now:
/// nothing when it is empty, and the drawing only with `drawings`.
async fn shares<D: Db>(db: &D, req: Request<'_>, learner: &str) -> Result<Vec<Scope>, ApiResponse> {
    if !req.sharing {
        return Ok(Vec::new());
    }
    crate::grants::practice::kept_for(db, learner, req.now).await
}

async fn running<D: Db>(db: &D, req: Request<'_>, learner: &str, ends_at: u64) -> ApiResponse {
    match shares(db, req, learner).await {
        Ok(shares) => ApiResponse::json(
            200,
            &serde_json::json!(LiveSession {
                learner: learner.to_owned(),
                ends_at,
                shares: !shares.is_empty(),
                drawings: shares.contains(&Scope::Drawings),
            }),
        ),
        Err(refusal) => refusal,
    }
}

/// One finished tracing, during `req.sub`'s running session with
/// `learner`: kept for the grants that carry it, and nothing else.
async fn practice<D: Db>(
    db: &D,
    req: Request<'_>,
    learner: &str,
    tracing: &crate::progress::Tracing,
) -> ApiResponse {
    if let Err(refusal) = check(db, req.sub, learner, req.now).await {
        return refusal;
    }
    let kept = if req.sharing {
        crate::grants::practice::keep(db, learner, tracing, req.now).await
    } else {
        crate::progress::tracing(tracing)
            .map(|()| 0)
            .map_err(|w| ApiResponse::error(400, w))
    };
    match kept {
        Ok(kept) => ApiResponse::json(200, &serde_json::json!(Kept { kept })),
        Err(refusal) => refusal,
    }
}

async fn page<D: Db>(db: &D, sub: &str, now: u64) -> Result<SessionPage, product_db::Error> {
    let mut learners = Vec::new();
    let mut running = Vec::new();
    for id in learner_ids(db, sub).await? {
        let rows: Vec<LearnerRow> = db
            .all(
                &Select::all(&LEARNERS)
                    .columns(&["nickname", "avatar", "consent_level", "paused"])
                    .filter("learner_id", Op::Eq, id.as_str())
                    .limit(1),
            )
            .await?;
        let Some(row) = rows.into_iter().next() else {
            continue;
        };
        // A paused learner isn't offered (decision 0006 item 7).
        if row.paused != 0 {
            continue;
        }
        if let Some(ends_at) = live(db, sub, &id, now).await? {
            // Whether it shares is said on Start and Check, which Blue Eel
            // asks before a learner practices.
            running.push(LiveSession {
                learner: id.clone(),
                ends_at,
                shares: false,
                drawings: false,
            });
        }
        learners.push(SessionLearner {
            id,
            nickname: row.nickname,
            avatar: row.avatar,
        });
    }
    running.sort_by_key(|s| std::cmp::Reverse(s.ends_at));
    Ok(SessionPage {
        learners,
        lengths: LENGTHS.to_vec(),
        running,
    })
}

async fn start<D: Db>(db: &D, req: Request<'_>, learner: &str, minutes: u16) -> ApiResponse {
    if !LENGTHS.contains(&minutes) {
        return ApiResponse::error(400, "pick one of the session lengths Blue Eel offers");
    }
    if let Err(refusal) = must_guard(db, req.sub, learner).await {
        return refusal;
    }
    // A session already running goes on to its end; a new one waits until
    // they agree to what Blue Eel keeps as it is now.
    if let Err(refusal) = newest_for(db, req.sub).await {
        return refusal;
    }
    match rights::paused(db, learner).await {
        Ok(false) => {}
        Ok(true) => return ApiResponse::error(403, rights::PAUSED),
        Err(refusal) => return refusal,
    }
    let ends_at = req.now + u64::from(minutes) * 60;
    let row = history(
        learner,
        req.sub,
        STARTED,
        &format!("ends {ends_at}"),
        req.now,
    );
    match db.write(&[row]).await {
        Ok(()) => {
            // A page left open for days starts one without signing in again.
            let _ = crate::retention::signed_in(db, req.sub, None, req.now).await;
            running(db, req, learner, ends_at).await
        }
        Err(error) => not_saved(&error),
    }
}

async fn end<D: Db>(db: &D, req: Request<'_>, learner: &str) -> ApiResponse {
    if let Err(refusal) = must_guard(db, req.sub, learner).await {
        return refusal;
    }
    let ended = serde_json::json!({ "learner": learner, "ended": true });
    match live(db, req.sub, learner, req.now).await {
        Err(_) => unreadable(),
        // Already over, by time or by an earlier end: nothing to write.
        Ok(None) => ApiResponse::json(200, &ended),
        Ok(Some(ends_at)) => {
            let row = history(
                learner,
                req.sub,
                ENDED,
                &format!("early by {}", ends_at.saturating_sub(req.now)),
                req.now,
            );
            match db.write(&[row]).await {
                Ok(()) => ApiResponse::json(200, &ended),
                Err(error) => not_saved(&error),
            }
        }
    }
}

#[cfg(test)]
mod tests;
