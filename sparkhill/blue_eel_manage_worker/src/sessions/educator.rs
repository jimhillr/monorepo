//! An educator's timed session with one learner (sparkhill decision 0006
//! item 10, decision 0002 item 4).
//!
//! An educator signs in on their own tablet and starts a timed session for
//! a learner a guardian shared with them, through the same route as a
//! guardian's ([`super`]) with `educator` set. They may only while that
//! live grant carries `sessions`.
//!
//! Each finished tracing adds one try to the practice the educator's own
//! grant keeps ([`crate::grants::practice::keep_try`]): which letter or
//! word, whether it passed, when. Blue Eel sends no drawing
//! ([`SessionAction::Tried`] has no place for one), and no other grant on
//! the learner gets it. It goes with the grant.

use crate::agreements::newest_for;
use crate::api::ApiResponse;
use crate::feedback::store::FeedbackDb as Db;
use crate::grants::wire::{Kind, Scope};
use crate::grants::{self, grant_id, live_grant};
use crate::guardians::{adult_of, history, not_saved, rights, unreadable};

use super::wire::{Kept, LENGTHS, LiveSession, SessionAction};
use super::{Request, running_until};

/// The history events an educator's session writes.
pub mod event {
    /// The detail is `ends <seconds>`.
    pub const STARTED: &str = "educator_session_started";
    /// It ended before its time.
    pub const ENDED: &str = "educator_session_ended";
}

/// What a learner not shared with the educator for this says.
pub const NOT_YOURS: &str = "no guardian lets you start this learner's practice";

/// What a call for an educator's session that has ended says.
const SESSION_OVER: &str =
    "this learner session has ended; their educator needs to start a new one";

/// The events an educator's session is made of.
const EVENTS: (&str, &str) = (event::STARTED, event::ENDED);

/// An educator's `POST` to [`super::wire::SESSION_PATH`]: the
/// actions with `educator` set, and [`SessionAction::Tried`]. The caller
/// checked that the email is verified.
pub async fn handle<D: Db>(db: &D, req: Request<'_>) -> ApiResponse {
    if !req.teaching {
        return ApiResponse::error(503, grants::SHARING_OFF);
    }
    let Ok(adult) = adult_of(db, req.sub).await else {
        return unreadable();
    };
    if !adult.is_some_and(|a| a.blocked == 0 && a.educator != 0) {
        return ApiResponse::error(403, "answer the adult question as a teacher first");
    }
    let Ok(action) = serde_json::from_str::<SessionAction>(req.body) else {
        return ApiResponse::error(400, "that isn't a learner session action");
    };
    let done = match action {
        SessionAction::Start {
            learner, minutes, ..
        } => start(db, req, &learner, minutes).await,
        SessionAction::Check { learner, .. } => check(db, req, &learner)
            .await
            .map(|ends_at| live(&learner, ends_at)),
        SessionAction::End { learner, .. } => end(db, req, &learner).await,
        SessionAction::Tried {
            learner,
            level,
            expression,
            passed,
        } => tried(db, req, &learner, (&level, &expression, passed)).await,
        SessionAction::Practice { .. } => Err(ApiResponse::error(
            400,
            "that isn't a learner session action",
        )),
    };
    done.unwrap_or_else(|refusal| refusal)
}

fn live(learner: &str, ends_at: u64) -> ApiResponse {
    ApiResponse::json(
        200,
        &serde_json::json!(LiveSession {
            learner: learner.to_owned(),
            ends_at,
            shares: true,
            drawings: false,
        }),
    )
}

/// Refuses unless `req.sub` may start `learner`'s practice now: by a live
/// educator grant with `sessions`, for a learner no guardian paused.
async fn may_practice<D: Db>(db: &D, req: Request<'_>, learner: &str) -> Result<(), ApiResponse> {
    live_grant(db, &grant_id(learner, req.sub), req.now)
        .await?
        .filter(|g| {
            grants::check::kind(&g.kind) == Some(Kind::Educator)
                && grants::check::read(&g.scopes).contains(&Scope::Sessions)
        })
        .ok_or_else(|| ApiResponse::error(404, NOT_YOURS))?;
    if rights::paused(db, learner).await? {
        return Err(ApiResponse::error(
            403,
            "this learner's guardian paused them, so they can't practice until the guardian resumes them",
        ));
    }
    Ok(())
}

/// When `req.sub`'s running session with `learner` ends.
async fn check<D: Db>(db: &D, req: Request<'_>, learner: &str) -> Result<u64, ApiResponse> {
    may_practice(db, req, learner).await?;
    match running_until(db, EVENTS, req.sub, learner, req.now).await {
        Ok(Some(ends_at)) => Ok(ends_at),
        Ok(None) => Err(ApiResponse::error(403, SESSION_OVER)),
        Err(_) => Err(unreadable()),
    }
}

async fn start<D: Db>(
    db: &D,
    req: Request<'_>,
    learner: &str,
    minutes: u16,
) -> Result<ApiResponse, ApiResponse> {
    if !LENGTHS.contains(&minutes) {
        return Err(ApiResponse::error(
            400,
            "pick one of the session lengths Blue Eel offers",
        ));
    }
    newest_for(db, req.sub).await?;
    may_practice(db, req, learner).await?;
    let ends_at = req.now + u64::from(minutes) * 60;
    let row = history(
        learner,
        req.sub,
        event::STARTED,
        &format!("ends {ends_at}"),
        req.now,
    );
    db.write(&[row]).await.map_err(|e| not_saved(&e))?;
    // An educator may look after learners of their own.
    let _ = crate::retention::signed_in(db, req.sub, None, req.now).await;
    Ok(live(learner, ends_at))
}

/// Ends the session early. It asks only that the educator started it, so a
/// share that ended meanwhile never keeps one open.
async fn end<D: Db>(db: &D, req: Request<'_>, learner: &str) -> Result<ApiResponse, ApiResponse> {
    let until = running_until(db, EVENTS, req.sub, learner, req.now)
        .await
        .map_err(|_| unreadable())?;
    if let Some(ends_at) = until {
        let row = history(
            learner,
            req.sub,
            event::ENDED,
            &format!("early by {}", ends_at.saturating_sub(req.now)),
            req.now,
        );
        db.write(&[row]).await.map_err(|e| not_saved(&e))?;
    }
    Ok(ApiResponse::json(
        200,
        &serde_json::json!({ "learner": learner, "ended": true }),
    ))
}

/// One more try on a letter or word, during the running session.
async fn tried<D: Db>(
    db: &D,
    req: Request<'_>,
    learner: &str,
    (level, expression, passed): (&str, &str, bool),
) -> Result<ApiResponse, ApiResponse> {
    crate::progress::practiced(level, expression).map_err(|w| ApiResponse::error(400, w))?;
    check(db, req, learner).await?;
    let tried = (level, expression, passed);
    let kept = grants::practice::keep_try(db, learner, req.sub, tried, req.now).await?;
    Ok(ApiResponse::json(200, &serde_json::json!(Kept { kept })))
}
