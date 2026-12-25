//! Practice at school (sparkhill decision 0006 item 10, decision 0002
//! item 4; rights phase 6).
//!
//! A teacher signs in on a classroom tablet and starts a timed session for
//! a learner in one of their classes, through the same route as a
//! guardian's ([`crate::sessions`]) with `school` set. The learner taps
//! their picture; with the class's picture codes on, they then tap their
//! own three pictures ([`pictures`]). The code keeps classmates from
//! starting as each other. It is no secret from anyone who watches, and it
//! opens nothing by itself: the teacher's own sign-in does that.
//!
//! Each finished tracing adds one try to the class's progress
//! ([`CLASS_LETTERS`]): which letter or word, whether it passed, when.
//! Blue Eel sends no drawing ([`SessionAction::Tried`] has no place for
//! one), and none of it reaches a guardian's grants. Nothing is kept
//! unless the school agreed to the school notice as it is now, whose list
//! for families names it. It goes with the school's link: the learner
//! taken out, the class over, the school ended or the learner deleted, a
//! claimed learner's too.
//!
//! The teacher opens the progress on My class ([`open`]). A guardian who
//! claimed their child sees it on the learner's Data page
//! ([`for_data`]), with each session and each time a teacher opened it.

use std::collections::HashMap;

use product_db::{Delete, Insert, Op, Order, Select, Write};
use serde::Deserialize;

use super::tables::{CLASS_LETTERS, PICTURE_CODES, SCHOOL_LEARNERS};
use super::wire::{ClassProgress, LearnerProgress, MAX_CLASS_LEARNERS};
use super::{
    ClassRow, LinkRow, Notice, SCHOOLS_OFF, class_row, event, learner_link, links_in, must_act,
    not_yours,
};
use crate::agreements::newest_for;
use crate::api::ApiResponse;
use crate::feedback::store::FeedbackDb as Db;
use crate::guardians::check::{AVATARS, hash, hex};
use crate::guardians::wire::DataSchool;
use crate::guardians::{adult_of, at, history, not_saved, rights, seconds, unreadable};
use crate::progress::{LetterProgress, practiced};
use crate::sessions::wire::{Kept, LENGTHS, LiveSession, SessionAction};
use crate::sessions::{Request, running_until};

/// How many pictures a picture code has.
pub const CODE_PICTURES: usize = 3;

/// The most letters and words the page shows for one learner, newest
/// practiced first: more than the whole course has.
const MAX_LETTERS: u32 = 300;

/// What a call for a teacher's session that has ended says.
const SESSION_OVER: &str = "this learner session has ended; their teacher needs to start a new one";

/// What starting says when the learner tapped other pictures.
const WRONG_PICTURES: &str = "those aren't that learner's three pictures; try again";

/// The events a teacher's session is made of.
const EVENTS: (&str, &str) = (event::SESSION_STARTED, event::SESSION_ENDED);

#[derive(Debug, Deserialize)]
struct SeedRow {
    class_id: String,
    seed: String,
}

#[derive(Debug, Deserialize)]
struct LetterRow {
    expression: String,
    level: String,
    tries: i64,
    passes: i64,
    last_at: i64,
}

#[derive(Debug, Deserialize)]
struct SinceRow {
    class_id: String,
    since: i64,
}

/// A teacher's `POST` to [`crate::sessions::wire::SESSION_PATH`]: the
/// actions with `school` set, and [`SessionAction::Tried`]. The caller
/// checked that the email is verified.
pub async fn handle<D: Db>(db: &D, req: Request<'_>) -> ApiResponse {
    if !req.schools {
        return ApiResponse::error(403, SCHOOLS_OFF);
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
            learner,
            minutes,
            pictures,
            ..
        } => start(db, req, &learner, minutes, &pictures).await,
        SessionAction::Check { learner, .. } => check(db, req, &learner)
            .await
            .map(|(_, ends_at)| live(&learner, ends_at)),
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
        }),
    )
}

/// `learner`'s link, if they may practice in a session `req.sub` starts
/// now: in a class of a school they act for, which hasn't ended, whose
/// school agreed to the notice as it is, and not paused by a guardian.
async fn may_practice<D: Db>(
    db: &D,
    req: Request<'_>,
    learner: &str,
) -> Result<LinkRow, ApiResponse> {
    let link = learner_link(db, req.sub, learner).await?;
    let school = must_act(db, req.sub, &link.school_id).await?;
    let notice = Notice::committed().map_err(|_| unreadable())?;
    if school.terms != i64::from(notice.version) {
        return Err(ApiResponse::error(
            409,
            "the school notice changed; agree to it again on My class before a learner practices",
        ));
    }
    let class = class_row(db, &link.class_id).await?.ok_or_else(not_yours)?;
    if seconds(class.ends_at) <= req.now {
        return Err(ApiResponse::error(409, "that class has ended"));
    }
    if rights::paused(db, learner).await? {
        return Err(ApiResponse::error(
            403,
            "this learner's guardian paused them, so they can't practice until the guardian resumes them",
        ));
    }
    Ok(link)
}

/// `learner`'s link and when `req.sub`'s running session with them ends.
async fn check<D: Db>(
    db: &D,
    req: Request<'_>,
    learner: &str,
) -> Result<(LinkRow, u64), ApiResponse> {
    let link = may_practice(db, req, learner).await?;
    match running_until(db, EVENTS, req.sub, learner, req.now).await {
        Ok(Some(ends_at)) => Ok((link, ends_at)),
        Ok(None) => Err(ApiResponse::error(403, SESSION_OVER)),
        Err(_) => Err(unreadable()),
    }
}

async fn start<D: Db>(
    db: &D,
    req: Request<'_>,
    learner: &str,
    minutes: u16,
    tapped: &[String],
) -> Result<ApiResponse, ApiResponse> {
    if !LENGTHS.contains(&minutes) {
        return Err(ApiResponse::error(
            400,
            "pick one of the session lengths Blue Eel offers",
        ));
    }
    newest_for(db, req.sub).await?;
    let link = may_practice(db, req, learner).await?;
    if let Some(seed) = seed_of(db, &link.class_id).await?
        && pictures(&seed, learner)[..] != *tapped
    {
        return Err(ApiResponse::error(403, WRONG_PICTURES));
    }
    let ends_at = req.now + u64::from(minutes) * 60;
    let row = history(
        learner,
        req.sub,
        event::SESSION_STARTED,
        &format!("ends {ends_at}"),
        req.now,
    );
    db.write(&[row]).await.map_err(|e| not_saved(&e))?;
    Ok(live(learner, ends_at))
}

/// Ends the session early. It asks only that the learner is still in the
/// teacher's class, so a class or a notice that changed never keeps one
/// open.
async fn end<D: Db>(db: &D, req: Request<'_>, learner: &str) -> Result<ApiResponse, ApiResponse> {
    learner_link(db, req.sub, learner).await?;
    let until = running_until(db, EVENTS, req.sub, learner, req.now)
        .await
        .map_err(|_| unreadable())?;
    if let Some(ends_at) = until {
        let row = history(
            learner,
            req.sub,
            event::SESSION_ENDED,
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
    (level, expression, pass): (&str, &str, bool),
) -> Result<ApiResponse, ApiResponse> {
    practiced(level, expression).map_err(|w| ApiResponse::error(400, w))?;
    let (link, _) = check(db, req, learner).await?;
    let before: Vec<LetterRow> = db
        .all(
            &letters_of(learner)
                .filter("expression", Op::Eq, expression)
                .limit(1),
        )
        .await
        .map_err(|_| unreadable())?;
    let (tries, passes) = before.first().map_or((0, 0), |r| (r.tries, r.passes));
    let row = Insert::row(&CLASS_LETTERS)
        .value("learner_id", learner)
        .value("class_id", link.class_id.as_str())
        .value("expression", expression)
        .value("level", level)
        .value("tries", tries + 1)
        .value("passes", passes + i64::from(pass))
        .value("last_at", at(req.now))
        .or_update(&["level", "tries", "passes", "last_at"]);
    db.write(&[row.into()]).await.map_err(|e| not_saved(&e))?;
    Ok(ApiResponse::json(200, &serde_json::json!(Kept { kept: 1 })))
}

fn letters_of(learner: &str) -> Select {
    Select::all(&CLASS_LETTERS)
        .columns(&["expression", "level", "tries", "passes", "last_at"])
        .filter("learner_id", Op::Eq, learner)
}

/// How `learner` did in their class's sessions, newest practiced first.
async fn progress_of<D: Db>(db: &D, learner: &str) -> Result<Vec<LetterProgress>, ApiResponse> {
    let rows: Vec<LetterRow> = db
        .all(
            &letters_of(learner)
                .order_by("last_at", Order::Desc)
                .limit(MAX_LETTERS),
        )
        .await
        .map_err(|_| unreadable())?;
    Ok(rows
        .into_iter()
        .map(|r| LetterProgress {
            expression: r.expression,
            level: r.level,
            tries: seconds(r.tries),
            passes: seconds(r.passes),
            last_at: seconds(r.last_at),
        })
        .collect())
}

/// The class, if `sub` acts for its school; the same 404 as one that
/// doesn't exist otherwise.
async fn my_class<D: Db>(db: &D, sub: &str, class: &str) -> Result<ClassRow, ApiResponse> {
    let row = class_row(db, class).await?.ok_or_else(not_yours)?;
    must_act(db, sub, &row.school_id).await?;
    Ok(row)
}

/// The progress of `class`, and a history row for each learner in it with
/// a guardian to read it.
pub(super) async fn open<D: Db>(
    db: &D,
    req: super::Request<'_>,
    class: &str,
) -> Result<(Vec<Write>, ClassProgress), ApiResponse> {
    my_class(db, req.sub, class).await?;
    let mut writes = Vec::new();
    let mut learners = Vec::new();
    for link in links_in(db, class).await.map_err(|_| unreadable())? {
        let letters = progress_of(db, &link.learner_id).await?;
        if letters.is_empty() {
            continue;
        }
        if link.claimed != 0 {
            writes.push(history(
                &link.learner_id,
                req.sub,
                event::PROGRESS_OPENED,
                class,
                req.now,
            ));
        }
        learners.push(LearnerProgress {
            learner: link.learner_id,
            letters,
        });
    }
    debug_assert!(learners.len() <= MAX_CLASS_LEARNERS + 1);
    let progress = ClassProgress {
        class: class.to_owned(),
        learners,
    };
    Ok((writes, progress))
}

/// The writes that turn `class`'s picture codes on, with new pictures for
/// everyone in it, or off.
pub(super) async fn set_codes<D: Db>(
    db: &D,
    req: super::Request<'_>,
    class: &str,
    on: bool,
) -> Result<Vec<Write>, ApiResponse> {
    let row = my_class(db, req.sub, class).await?;
    let (write, event): (Write, _) = if on {
        (
            Insert::row(&PICTURE_CODES)
                .value("class_id", class)
                .value("school_id", row.school_id.as_str())
                .value("seed", hex(req.random))
                .value("set_by", req.sub)
                .value("set_at", at(req.now))
                .or_update(&["seed", "set_by", "set_at"])
                .into(),
            event::PICTURE_CODES_ON,
        )
    } else {
        (
            Delete::rows(&PICTURE_CODES)
                .filter("class_id", Op::Eq, class)
                .into(),
            event::PICTURE_CODES_OFF,
        )
    };
    Ok(vec![write, history("", req.sub, event, class, req.now)])
}

/// The seed of `class`'s picture codes, while they are on.
async fn seed_of<D: Db>(db: &D, class: &str) -> Result<Option<String>, ApiResponse> {
    Ok(seeds_of(db, &[class]).await?.remove(class))
}

/// The seed of each of `classes` whose picture codes are on, by class.
pub(super) async fn seeds_of<D: Db>(
    db: &D,
    classes: &[&str],
) -> Result<HashMap<String, String>, ApiResponse> {
    let rows: Vec<SeedRow> = db
        .all_of(
            &Select::all(&PICTURE_CODES).columns(&["class_id", "seed"]),
            "class_id",
            classes,
        )
        .await
        .map_err(|_| unreadable())?;
    Ok(rows.into_iter().map(|r| (r.class_id, r.seed)).collect())
}

/// `learner`'s three pictures with the class's `seed`, for their
/// teacher's page; none while the codes are off.
pub(super) fn shown(seed: Option<&str>, learner: &str) -> Vec<String> {
    seed.map_or_else(Vec::new, |seed| {
        pictures(seed, learner)
            .iter()
            .map(|&p| p.to_owned())
            .collect()
    })
}

/// The three different pictures `learner` taps, in order: drawn from the
/// class's `seed` and their ID, so a learner added later has theirs too
/// and only the seed is kept.
#[must_use]
pub fn pictures(seed: &str, learner: &str) -> [&'static str; CODE_PICTURES] {
    let mut left = AVATARS.to_vec();
    let drawn = hash(&format!("pictures {seed} {learner}"));
    std::array::from_fn(|n| {
        let digits = drawn.get(n * 8..n * 8 + 8).unwrap_or("0");
        let number = usize::from_str_radix(digits, 16).unwrap_or(0);
        left.remove(number % left.len())
    })
}

/// What a school keeps about `learner`, for their guardian's Data page and
/// export; none once the school's link has ended.
///
/// # Errors
///
/// A 503 when unreadable.
pub async fn for_data<D: Db>(db: &D, learner: &str) -> Result<Option<DataSchool>, ApiResponse> {
    let links: Vec<SinceRow> = db
        .all(
            &Select::all(&SCHOOL_LEARNERS)
                .columns(&["class_id", "since"])
                .filter("learner_id", Op::Eq, learner)
                .limit(1),
        )
        .await
        .map_err(|_| unreadable())?;
    let Some(link) = links.into_iter().next() else {
        return Ok(None);
    };
    let Some(class) = class_row(db, &link.class_id).await? else {
        return Ok(None);
    };
    Ok(Some(DataSchool {
        since: seconds(link.since),
        ends_at: seconds(class.delete_at),
        letters: progress_of(db, learner).await?,
    }))
}
