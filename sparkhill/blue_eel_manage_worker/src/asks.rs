//! Asking to join as an expert (sparkhill decision 0008 item 7). Blue Eel
//! appoints its experts: an adult asks with a short note on who they are,
//! and their page shows **Waiting**, **Approved** or **Not this time** each
//! time they sign in. Once appointed, they accept the expert agreement
//! before any learner's practice reaches them, and again whenever it
//! changes ([`crate::agreements`]).
//!
//! `auth_sdk`'s access tables still decide who is waiting and who is
//! appointed ([`crate::access`]); [`tables::ASKS`] keeps only the note,
//! the admin's "not this time" and the agreement. The admin reads the
//! note beside the request on their access page ([`with_notes`]). The note goes as soon as
//! the admin answers, and a request or a "not this time" older than 30
//! days reads as none and is deleted at the next request.

pub mod tables;
#[cfg(test)]
mod tests;
pub mod wire;

use auth_sdk_access_ui::server::Reply;
use auth_sdk_access_ui::server::{HAS_ACCESS, NO_EMAIL};
use auth_sdk_access_ui::wire::{AccessPage, Action as AdminAction};
use auth_sdk_authz::access::{Access, AccessError, AccessStore};
use auth_sdk_token_check::User;
use product_db::{Delete, Insert, Op, Select, Write};
use serde::Deserialize;
use std::collections::BTreeSet;

use crate::access::permissions;
use crate::agreements::ExpertAgreement;
use crate::api::{ApiResponse, NOT_APPOINTED};
use crate::feedback::store::FeedbackDb as Db;
use crate::guardians::{adult_of, at, not_saved, seconds};
use tables::ASKS;
use wire::{Action, DECLINED_SECS, MAX_NOTE, MyRequest};

/// What every refusal to read says.
pub const UNREADABLE: &str = "your request could not be read; try again in a minute";

/// What an empty note says.
pub const EMPTY_NOTE: &str = "write a line or two about who you are first";

/// What a long note says.
pub const LONG_NOTE: &str = "keep the note under 500 characters";

/// What asking for the agreement says to someone not appointed.
pub const AGREE_FIRST: &str = "accept the expert agreement first; it opens at your next sign-in";

/// What making someone an admin says when they may not be one yet.
pub const NOT_YET_ADMIN: &str = "an admin has to be an adult who accepted the expert agreement: make them a domain expert first, and ask them to accept it when they sign in";

/// What agreeing to an older agreement says.
pub const AGREEMENT_CHANGED: &str =
    "the expert agreement changed; load the page again and read it first";

#[derive(Debug, Default, Deserialize)]
struct Row {
    #[serde(default)]
    note: Option<String>,
    #[serde(default)]
    declined_at: Option<i64>,
    #[serde(default)]
    agreed_at: Option<i64>,
    /// The version of the expert agreement they accepted.
    #[serde(default)]
    agreement: Option<i64>,
}

impl Row {
    /// Whether they accepted the expert agreement as it is now.
    fn agreed(&self) -> bool {
        self.agreed_at.is_some() && self.agreement.is_some_and(is_current)
    }
}

/// Whether `version` is the committed expert agreement's. One that can't
/// be read is nobody's.
fn is_current(version: i64) -> bool {
    ExpertAgreement::committed().is_ok_and(|a| i64::from(a.version) == version)
}

#[derive(Debug, Deserialize)]
struct SubRow {
    sub: String,
}

#[derive(Debug, Deserialize)]
struct NoteRow {
    sub: String,
    #[serde(default)]
    note: Option<String>,
}

async fn row<D: Db>(db: &D, sub: &str) -> Result<Row, product_db::Error> {
    let rows: Vec<Row> = db
        .all(&Select::all(&ASKS).filter("sub", Op::Eq, sub))
        .await?;
    Ok(rows.into_iter().next().unwrap_or_default())
}

/// The note, trimmed and without control characters but line breaks: not
/// empty and at most [`MAX_NOTE`] characters.
///
/// # Errors
///
/// What to fix, for the person.
pub fn note(text: &str) -> Result<String, &'static str> {
    let kept: String = text
        .chars()
        .filter(|c| *c == '\n' || !c.is_control())
        .collect();
    let kept = kept.trim();
    if kept.is_empty() {
        Err(EMPTY_NOTE)
    } else if kept.chars().count() > MAX_NOTE {
        Err(LONG_NOTE)
    } else {
        Ok(kept.to_owned())
    }
}

/// Whether `sub` may see learners' practice as an expert: appointed and
/// past the agreement as it is now. The admin set the agreement's terms, so they need
/// not accept it.
///
/// # Errors
///
/// The database's error: a 503, never a quiet "no".
pub async fn agreed<S: AccessStore, D: Db>(
    access: &Access<S>,
    db: &D,
    sub: &str,
) -> Result<bool, product_db::Error> {
    let can = permissions(access, sub).await;
    if can.appoint {
        return Ok(true);
    }
    Ok(can.tune && row(db, sub).await?.agreed())
}

/// Whether `sub` may be made an admin: an adult who accepted the expert
/// agreement as it is now (sparkhill decision 0002 item 3). Accepting it
/// says they are 18 or older, and nobody whose birth year said they are a
/// child counts.
///
/// # Errors
///
/// The database's error.
pub async fn may_be_admin<D: Db>(db: &D, sub: &str) -> Result<bool, product_db::Error> {
    let child = adult_of(db, sub).await?.is_some_and(|a| a.blocked != 0);
    Ok(!child && row(db, sub).await?.agreed())
}

/// Whether `sub` accepted some version of the expert agreement, so a page
/// that asks says it changed.
///
/// # Errors
///
/// The database's error.
pub async fn agreed_before<D: Db>(db: &D, sub: &str) -> Result<bool, product_db::Error> {
    Ok(row(db, sub).await?.agreed_at.is_some())
}

/// Everyone who accepted the expert agreement as it is now.
///
/// # Errors
///
/// The database's error.
pub async fn all_agreed<D: Db>(db: &D) -> Result<BTreeSet<String>, product_db::Error> {
    let Ok(current) = ExpertAgreement::committed() else {
        return Ok(BTreeSet::new());
    };
    let rows: Vec<SubRow> = db
        .all(&Select::all(&ASKS).columns(&["sub"]).filter(
            "agreement",
            Op::Eq,
            i64::from(current.version),
        ))
        .await?;
    Ok(rows.into_iter().map(|r| r.sub).collect())
}

/// When `sub` accepted the expert agreement: when they became an expert.
/// `None` for the admin, who never needs to.
///
/// # Errors
///
/// The database's error.
pub async fn agreed_at<D: Db>(db: &D, sub: &str) -> Result<Option<u64>, product_db::Error> {
    Ok(row(db, sub).await?.agreed_at.map(seconds))
}

/// When the admin declined `sub`'s request, within the last 30 days, so
/// their next sign-in opens the page that says "Not this time".
///
/// # Errors
///
/// The database's error.
pub async fn declined<D: Db>(
    db: &D,
    sub: &str,
    now: u64,
) -> Result<Option<u64>, product_db::Error> {
    Ok(row(db, sub)
        .await?
        .declined_at
        .map(seconds)
        .filter(|at| at.saturating_add(DECLINED_SECS) >= now))
}

/// Where `sub`'s own request stands.
async fn mine<S: AccessStore, D: Db>(
    access: &Access<S>,
    db: &D,
    sub: &str,
    now: u64,
) -> Result<MyRequest, ()> {
    let can = permissions(access, sub).await;
    let row = row(db, sub).await.map_err(|_| ())?;
    if can.tune {
        return Ok(MyRequest::Approved {
            agreed: can.appoint || row.agreed(),
        });
    }
    if let Some(asked_at) = access.my_request(sub, now).await.map_err(|_| ())? {
        return Ok(MyRequest::Waiting {
            asked_at,
            note: row.note.unwrap_or_default(),
        });
    }
    match declined(db, sub, now).await.map_err(|_| ())? {
        Some(declined_at) => Ok(MyRequest::Declined { declined_at }),
        None => Ok(MyRequest::None),
    }
}

/// Requests and declines older than 30 days, with no agreement: deleted
/// with each new request, so a note never outlives its request.
fn prune(now: u64) -> Write {
    Delete::rows(&ASKS)
        .filter("asked_at", Op::Lt, at(now.saturating_sub(DECLINED_SECS)))
        .filter("agreed_at", Op::IsNull, 0_i64)
        .into()
}

/// Answers [`wire::PATH`] for the signed-in `user`: `GET` their own
/// request, `POST` an [`Action`]. `db` is Blue Eel's database, `None`
/// when it isn't bound.
pub async fn answer<S: AccessStore, D: Db>(
    user: &User,
    access: &Access<S>,
    db: Option<&D>,
    method: &str,
    body: &str,
    now: u64,
) -> ApiResponse {
    let Some(db) = db else {
        return ApiResponse::error(503, UNREADABLE);
    };
    match method {
        "GET" => {}
        "POST" => {
            let Ok(action) = serde_json::from_str::<Action>(body) else {
                return ApiResponse::error(400, "that isn't something this page can do");
            };
            if let Err(refused) = act(user, access, db, &action, now).await {
                return refused;
            }
        }
        _ => return ApiResponse::error(405, "use GET or POST"),
    }
    match mine(access, db, &user.sub, now).await {
        Ok(request) => ApiResponse::json(200, &serde_json::json!(request)),
        Err(()) => ApiResponse::error(503, UNREADABLE),
    }
}

async fn act<S: AccessStore, D: Db>(
    user: &User,
    access: &Access<S>,
    db: &D,
    action: &Action,
    now: u64,
) -> Result<(), ApiResponse> {
    match action {
        Action::Ask { note: text, name } => {
            let text = note(text).map_err(|e| ApiResponse::error(400, e))?;
            // The admin approves people by the email their sign-in
            // verified, never one typed in.
            let Some(email) = user.email.as_deref() else {
                return Err(ApiResponse::error(400, NO_EMAIL));
            };
            match access.ask(&user.sub, name, email, now).await {
                Ok(()) => {}
                Err(AccessError::IsAdmin | AccessError::AlreadyAppointed) => {
                    return Err(ApiResponse::error(409, HAS_ACCESS));
                }
                Err(AccessError::Store(_)) => return Err(ApiResponse::error(503, UNREADABLE)),
                Err(error) => return Err(ApiResponse::error(400, &error.to_string())),
            }
            let ask = Insert::row(&ASKS)
                .value("sub", user.sub.as_str())
                .value("note", text)
                .value("asked_at", at(now))
                .value("declined_at", None::<i64>)
                .or_update(&["note", "asked_at", "declined_at"]);
            db.write(&[prune(now), ask.into()])
                .await
                .map_err(|e| not_saved(&e))
        }
        Action::Agree { version } => {
            if !permissions(access, &user.sub).await.tune {
                return Err(ApiResponse::error(403, NOT_APPOINTED));
            }
            if !is_current(i64::from(*version)) {
                return Err(ApiResponse::error(409, AGREEMENT_CHANGED));
            }
            let agree = Insert::row(&ASKS)
                .value("sub", user.sub.as_str())
                .value("note", None::<String>)
                .value("agreed_at", at(now))
                .value("agreement", i64::from(*version))
                .or_update(&["note", "agreed_at", "agreement"]);
            db.write(&[agree.into()]).await.map_err(|e| not_saved(&e))
        }
    }
}

/// Refuses, before the access page acts on `body`, to make someone an
/// admin who may not be one ([`may_be_admin`]).
///
/// # Errors
///
/// The refusal to send.
pub async fn before_admin<D: Db>(db: Option<&D>, body: &str) -> Result<(), ApiResponse> {
    let Ok(AdminAction::MakeAdmin { sub, .. }) = serde_json::from_str(body) else {
        return Ok(());
    };
    let may = match db {
        Some(db) => may_be_admin(db, &sub).await.ok(),
        None => None,
    };
    match may {
        Some(true) => Ok(()),
        Some(false) => Err(ApiResponse::error(409, NOT_YET_ADMIN)),
        None => Err(ApiResponse::error(503, crate::api::UNREADABLE)),
    }
}

/// After the admin's access page changed something (`body`, a `POST` the
/// access page answered with a 200): a decline keeps "not this time" for
/// the person's page, and either answer drops their note. Best effort:
/// the answer already happened, so a failure here only leaves the note
/// until its 30 days end.
pub async fn after_admin<D: Db>(db: Option<&D>, body: &str, now: u64) {
    let (Some(db), Ok(action)) = (db, serde_json::from_str::<AdminAction>(body)) else {
        return;
    };
    let write = match &action {
        AdminAction::Decline { sub } => Insert::row(&ASKS)
            .value("sub", sub.as_str())
            .value("note", None::<String>)
            .value("declined_at", at(now))
            .or_update(&["note", "declined_at"]),
        AdminAction::Approve { sub, .. } | AdminAction::MakeAdmin { sub, .. } => Insert::row(&ASKS)
            .value("sub", sub.as_str())
            .value("note", None::<String>)
            .value("declined_at", None::<i64>)
            .or_update(&["note", "declined_at"]),
        // Removing an expert ends every grant they hold (sparkhill decision
        // 0006 item 5) and forgets when they opened the experts' pages.
        AdminAction::Remove { sub } => {
            crate::whats_new::forget(db, sub).await;
            crate::grants::end_for_removed(db, sub, now).await;
            return;
        }
        AdminAction::ChangeLevel { .. } | AdminAction::SetLabel { .. } => return,
    };
    let _ = db.write(&[write.into()]).await;
    // An admin holds no grant (sparkhill decision 0006 item 5), so a new
    // one's end as a removed expert's do.
    if let AdminAction::MakeAdmin { sub, .. } = &action {
        crate::grants::end_for_removed(db, sub, now).await;
    }
}

/// The admin's access page as `server::handle` answered it, with each
/// waiting request's note beside it, so the admin's home lists who is
/// waiting first with what they wrote. Any answer but a readable 200, or
/// notes that can't be read, goes out as it was: the notes only help.
pub async fn with_notes<D: Db>(db: Option<&D>, reply: Reply) -> Reply {
    if reply.status != 200 {
        return reply;
    }
    let (Some(db), Ok(mut page)) = (db, serde_json::from_str::<AccessPage>(&reply.body)) else {
        return reply;
    };
    let Ok(notes) = db
        .all::<NoteRow>(&Select::all(&ASKS).filter("note", Op::IsNotNull, 0_i64))
        .await
    else {
        return reply;
    };
    for request in &mut page.requests {
        if let Some(note) = notes.iter().find(|n| n.sub == request.sub) {
            request
                .note
                .clone_from(note.note.as_ref().unwrap_or(&String::new()));
        }
    }
    match serde_json::to_string(&page) {
        Ok(body) => Reply { status: 200, body },
        Err(_) => reply,
    }
}
