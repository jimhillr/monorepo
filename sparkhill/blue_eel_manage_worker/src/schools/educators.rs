//! More than one educator for a school (`school#educator` in
//! `../../authz/schema.zed`).
//!
//! An educator who acts for a school makes a code for another teacher
//! there ([`SchoolsAction::InviteEducator`](super::wire::SchoolsAction)).
//! That teacher, signed in and confirmed as a teacher like the first,
//! types it with [`SchoolsAction::JoinSchool`](super::wire::SchoolsAction),
//! confirming they teach there and agreeing to the committed school
//! notice, and then acts for every class and learner of the school. A
//! code is random, shown once and kept only as its SHA-256 in
//! `blue_eel_learner_codes` (kind [`EDUCATOR`], its `learner_id` the
//! school's ID), works 14 days and counts against the same 5 wrong codes
//! an hour as a guardian's invite. An educator leaves with
//! [`SchoolsAction::LeaveSchool`](super::wire::SchoolsAction): the school,
//! its classes and its learners stay with the others, and the school's
//! only educator ends it instead. Each change is a history row whose
//! detail is IDs, never a name.

use product_db::{Delete, Insert, Op, Select, Write};

use super::wire::{EDUCATOR_INVITE_SECONDS, EducatorInvite, MAX_SCHOOL_EDUCATORS, MAX_SCHOOLS};
use super::{Notice, Request, current, event, must_act, school_ids};
use crate::api::ApiResponse;
use crate::feedback::store::FeedbackDb as Db;
use crate::guardians::tables::CODES;
use crate::guardians::{
    WRONG_CODE, WRONG_CODES, WRONG_EVENT, at, count, history, live_code, not_saved, unreadable,
    wrong_codes,
};

use super::tables::SCHOOL_EDUCATORS;

/// The code kind in `blue_eel_learner_codes` an invitation for another
/// teacher has; its `learner_id` holds the school's ID.
pub const EDUCATOR: &str = "educator";

/// What a teacher who typed 5 wrong codes in an hour is told.
pub const TOO_MANY_WRONG: &str =
    "that's 5 wrong codes in an hour; wait an hour, or ask the school's teacher for a new code";

/// How many educators act for `school`.
async fn educators_of<D: Db>(db: &D, school: &str) -> Result<usize, ApiResponse> {
    count(
        db,
        Select::all(&SCHOOL_EDUCATORS).filter("school_id", Op::Eq, school),
    )
    .await
    .map_err(|_| unreadable())
}

/// The invitations for `school` not yet used, as of `now`.
fn live_invites(school: &str, now: u64) -> Select {
    Select::all(&CODES)
        .filter("learner_id", Op::Eq, school)
        .filter("kind", Op::Eq, EDUCATOR)
        .filter("expires_at", Op::Gt, at(now))
}

/// A code for another teacher at `school`, which `req.sub` acts for. The
/// school's educators and its live invitations together stay within
/// [`MAX_SCHOOL_EDUCATORS`].
///
/// # Errors
///
/// The refusal to send.
pub async fn invite<D: Db>(
    db: &D,
    req: Request<'_>,
    school: &str,
) -> Result<(Vec<Write>, EducatorInvite), ApiResponse> {
    must_act(db, req.sub, school).await?;
    let educators = educators_of(db, school).await?;
    let waiting = count(db, live_invites(school, req.now))
        .await
        .map_err(|_| unreadable())?;
    if educators + waiting >= MAX_SCHOOL_EDUCATORS {
        return Err(ApiResponse::error(
            400,
            "a school can have up to 10 teachers, counting invitations not yet used",
        ));
    }
    let code = crate::guardians::check::make_code(&req.random[16..]);
    let expires_at = req.now + EDUCATOR_INVITE_SECONDS;
    Ok((
        vec![
            Insert::row(&CODES)
                .value("code_hash", crate::guardians::check::hash(&code))
                .value("kind", EDUCATOR)
                .value("learner_id", school)
                .value("made_by", req.sub)
                .value("expires_at", at(expires_at))
                .into(),
            history(
                "",
                req.sub,
                event::EDUCATOR_INVITED,
                &format!(
                    "{school} {}",
                    crate::guardians::check::hex(&req.random[..4])
                ),
                req.now,
            ),
        ],
        EducatorInvite {
            school: school.to_owned(),
            code,
            expires_at,
        },
    ))
}

/// `req.sub` acting for the school whose invitation `typed` is, agreeing
/// to the school notice at `seen`. A wrong code is counted in the history
/// before the refusal, as on `/join`.
///
/// # Errors
///
/// The refusal to send.
pub async fn join<D: Db>(
    db: &D,
    req: Request<'_>,
    notice: &Notice,
    typed: &str,
    seen: u32,
) -> Result<Vec<Write>, ApiResponse> {
    current(notice, seen)?;
    let wrong = wrong_codes(db, req.sub, req.now).await?;
    if wrong >= WRONG_CODES {
        return Err(ApiResponse::error(429, TOO_MANY_WRONG));
    }
    let Some(code) = live_code(db, typed, EDUCATOR, req.now).await? else {
        let try_number = (wrong + 1).to_string();
        db.write(&[history("", req.sub, WRONG_EVENT, &try_number, req.now)])
            .await
            .map_err(|e| not_saved(&e))?;
        return Err(ApiResponse::error(404, WRONG_CODE));
    };
    let school = code.learner_id.as_str();
    let used: Write = Delete::rows(&CODES)
        .filter("code_hash", Op::Eq, code.code_hash.as_str())
        .into();
    let mine = school_ids(db, req.sub).await?;
    if mine.iter().any(|s| s == school) {
        return Ok(vec![used]);
    }
    if mine.len() >= MAX_SCHOOLS {
        return Err(ApiResponse::error(
            400,
            "you can act for up to 3 schools; leave or end one first",
        ));
    }
    if educators_of(db, school).await? >= MAX_SCHOOL_EDUCATORS {
        return Err(ApiResponse::error(
            400,
            "that school already has 10 teachers",
        ));
    }
    Ok(vec![
        Insert::row(&SCHOOL_EDUCATORS)
            .value("school_id", school)
            .value("educator_sub", req.sub)
            .value("since", at(req.now))
            .into(),
        used,
        history(
            "",
            req.sub,
            event::EDUCATOR_JOINED,
            &format!("{school} notice {seen} from {}", code.made_by),
            req.now,
        ),
    ])
}

/// `req.sub` no longer acting for `school`, which goes on with its other
/// educators; the invitations they made for it go too.
///
/// # Errors
///
/// The refusal to send: a 409 for the school's only educator.
pub async fn leave<D: Db>(
    db: &D,
    req: Request<'_>,
    school: &str,
) -> Result<Vec<Write>, ApiResponse> {
    must_act(db, req.sub, school).await?;
    if educators_of(db, school).await? <= 1 {
        return Err(ApiResponse::error(
            409,
            "you're the only teacher acting for this school; end the school instead",
        ));
    }
    let mut writes = left(school, req.sub);
    writes.push(history("", req.sub, event::EDUCATOR_LEFT, school, req.now));
    Ok(writes)
}

/// The rows that go when `sub` stops acting for `school` while it has
/// other educators: their place and the invitations they made for it.
pub(super) fn left(school: &str, sub: &str) -> Vec<Write> {
    vec![
        Delete::rows(&SCHOOL_EDUCATORS)
            .filter("school_id", Op::Eq, school)
            .filter("educator_sub", Op::Eq, sub)
            .into(),
        uninvite(school, sub),
    ]
}

/// The invitations `sub` made for `school`, deleted.
pub(super) fn uninvite(school: &str, sub: &str) -> Write {
    Delete::rows(&CODES)
        .filter("learner_id", Op::Eq, school)
        .filter("kind", Op::Eq, EDUCATOR)
        .filter("made_by", Op::Eq, sub)
        .into()
}

/// The school's invitations, deleted when it ends.
pub(super) fn end(school: &str) -> Write {
    Delete::rows(&CODES)
        .filter("learner_id", Op::Eq, school)
        .filter("kind", Op::Eq, EDUCATOR)
        .into()
}

/// How many educators act for `school`, for its page.
///
/// # Errors
///
/// The refusal to send when they can't be read.
pub(super) async fn on_page<D: Db>(db: &D, school: &str) -> Result<u32, ApiResponse> {
    Ok(u32::try_from(educators_of(db, school).await?).unwrap_or(u32::MAX))
}
