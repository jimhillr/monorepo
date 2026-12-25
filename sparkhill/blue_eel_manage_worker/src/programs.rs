//! Programs (sparkhill decision 0002 items 6 and 7, decision 0006 items 5
//! and 10; phase 5 of `../docs/plans/2026-12-guardian-learner-expert-rights.md`).
//!
//! A program is which letters and words a learner practices, and which
//! technique. Any adult who answered the adult question as an educator or
//! a guardian makes them ([`wire::ProgramsAction::Make`]); a program
//! names no learner, so an educator can make one, try it and hand it out
//! as a practice link before any family is linked (decision 0008 item 6).
//!
//! Setting the program a learner practices is `assign_program` on the
//! learner (`../authz/schema.zed`): `guardian + program_setter + educator`. A
//! guardian sets it for their own learners; an educator only while a live
//! educator grant with the `programs` scope, which a guardian approved,
//! names them. The Worker reads that grant at the time of each call, so a
//! grant that ends or is revoked stops the educator at once. An educator
//! acting for a school also sets the program of each learner in their
//! classes while the school's link lasts (rights phase 6, [`crate::schools`]). The program
//! they set stays on the learner until a guardian takes it off, the
//! educator removes it, or either deletes their account.
//!
//! Blue Eel applies what a learner sees in decision 0002 item 7's order:
//! Blue Eel's defaults, then the learner's program, then what the guardian
//! picks on the session form.
//!
//! The route answers 503 while `GUARDIAN_SIGN_UP` is off. Each change is
//! a history row whose detail is a program's ID, never its name.
//! A learner's program joins their Data page, the delete batch and the
//! restore replay ([`for_data`], [`delete_for_learner`], [`delete_owned`],
//! `restore/replay-deletes.sql`).

pub mod check;
pub mod tables;
pub mod wire;

#[cfg(test)]
mod tests;

use std::collections::{HashMap, HashSet};

use product_db::{Delete, Insert, Op, Order, Select, Update, Write};
use serde::Deserialize;

use crate::agreements::newest;
use crate::api::ApiResponse;
use crate::feedback::store::FeedbackDb as Db;
use crate::grants::check::{kind, read as read_scopes};
use crate::grants::tables::GRANTS;
use crate::grants::wire::{Kind, Scope};
use crate::guardians::tables::LEARNERS;
use crate::guardians::wire::DataProgram;
use crate::guardians::{adult_of, at, history, learner_ids, not_saved, unreadable};
use tables::{LEARNER_PROGRAMS, PROGRAMS};
use wire::{MAX_PROGRAMS, Program, ProgramLearner, ProgramsAction, ProgramsPage, Via};

/// The history events programs write. Each detail is a program's ID.
/// `restore/replay-deletes.sql` reads [`event::REMOVED`] and
/// [`event::CLEARED`].
pub mod event {
    /// Written with an empty learner ID.
    pub const MADE: &str = "program_made";
    /// Written with an empty learner ID.
    pub const CHANGED: &str = "program_changed";
    /// Written with an empty learner ID.
    pub const REMOVED: &str = "program_removed";
    pub const SET: &str = "program_set";
    pub const CLEARED: &str = "program_cleared";
}

/// What the route says while sign-up is switched off.
pub const PROGRAMS_OFF: &str = "programs aren't open yet";

/// What setting a learner's program says to someone who may not.
pub const NOT_YOURS: &str = "you can't set that learner's program";

/// One signed-in adult's request to [`wire::PROGRAMS_PATH`].
#[derive(Debug, Clone, Copy)]
pub struct Request<'a> {
    /// Their Auth0 `sub`.
    pub sub: &'a str,
    /// Whether the token carried a verified email.
    pub verified: bool,
    /// Upper case.
    pub method: &'a str,
    pub body: &'a str,
    /// Seconds since the Unix epoch.
    pub now: u64,
    /// 32 random bytes from the Worker's `crypto.getRandomValues`.
    pub random: &'a [u8; 32],
}

#[derive(Debug, Clone, Deserialize)]
struct ProgramRow {
    program_id: String,
    owner_sub: String,
    name: String,
    practice: String,
    technique: String,
}

#[derive(Debug, Deserialize)]
struct AssignedRow {
    program_id: String,
    set_by: String,
    set_at: i64,
}

/// One learner on the page and the program they practice.
#[derive(Debug, Deserialize)]
struct SetRow {
    learner_id: String,
    program_id: String,
}

/// One learner on the page.
#[derive(Debug, Deserialize)]
struct NamedRow {
    learner_id: String,
    nickname: String,
    avatar: String,
}

#[derive(Debug, Deserialize)]
struct LearnerRow {
    paused: i64,
}

#[derive(Debug, Deserialize)]
struct HeldRow {
    learner_id: String,
    kind: String,
    scopes: String,
}

const PROGRAM_COLUMNS: [&str; 5] = ["program_id", "owner_sub", "name", "practice", "technique"];

/// Answer `req` on `db`: `GET` the page, `POST` an action and the page
/// after it.
pub async fn handle<D: Db>(db: &D, req: Request<'_>) -> ApiResponse {
    if !req.verified {
        return ApiResponse::error(
            403,
            "sign in with an email your jimhillr account has verified first",
        );
    }
    let Ok(adult) = adult_of(db, req.sub).await else {
        return unreadable();
    };
    let Some(adult) = adult.filter(|a| a.blocked == 0 && (a.educator != 0 || a.guardian != 0))
    else {
        return ApiResponse::error(
            403,
            "answer the adult question as a teacher or a guardian first",
        );
    };
    if req.method == "POST" {
        let Ok(action) = serde_json::from_str::<ProgramsAction>(req.body) else {
            return ApiResponse::error(400, "that isn't a programs action");
        };
        if action.needs_newest_notice()
            && let Err(refusal) = newest(&adult)
        {
            return refusal;
        }
        let writes = match act(db, req, action).await {
            Ok(writes) => writes,
            Err(refusal) => return refusal,
        };
        if let Err(error) = db.write(&writes).await {
            return not_saved(&error);
        }
    }
    match page(db, req.sub, req.now).await {
        Ok(page) => ApiResponse::json(200, &serde_json::json!(page)),
        Err(refusal) => refusal,
    }
}

async fn act<D: Db>(
    db: &D,
    req: Request<'_>,
    action: ProgramsAction,
) -> Result<Vec<Write>, ApiResponse> {
    match action {
        ProgramsAction::Make {
            name,
            practice,
            technique,
        } => {
            let fields = Fields::checked(&name, &practice, &technique)?;
            if owned(db, req.sub).await?.len() >= MAX_PROGRAMS {
                return Err(ApiResponse::error(
                    400,
                    "you can keep up to 20 programs; remove one first",
                ));
            }
            let id = crate::guardians::check::hash(&format!(
                "program {} {}",
                req.sub,
                crate::guardians::check::hex(req.random)
            ));
            Ok(vec![
                Insert::row(&PROGRAMS)
                    .value("program_id", id.as_str())
                    .value("owner_sub", req.sub)
                    .value("name", fields.name.as_str())
                    .value("practice", fields.practice.as_str())
                    .value("technique", fields.technique)
                    .value("made_at", at(req.now))
                    .value("changed_at", at(req.now))
                    .into(),
                history("", req.sub, event::MADE, &id, req.now),
            ])
        }
        ProgramsAction::Change {
            program,
            name,
            practice,
            technique,
        } => {
            let fields = Fields::checked(&name, &practice, &technique)?;
            mine(db, req.sub, &program).await?;
            Ok(vec![
                Update::rows(&PROGRAMS)
                    .set("name", fields.name.as_str())
                    .set("practice", fields.practice.as_str())
                    .set("technique", fields.technique)
                    .set("changed_at", at(req.now))
                    .filter("program_id", Op::Eq, program.as_str())
                    .filter("owner_sub", Op::Eq, req.sub)
                    .into(),
                history("", req.sub, event::CHANGED, &program, req.now),
            ])
        }
        ProgramsAction::Remove { program } => {
            mine(db, req.sub, &program).await?;
            let mut writes = remove(&program);
            writes.push(history("", req.sub, event::REMOVED, &program, req.now));
            Ok(writes)
        }
        ProgramsAction::Assign { learner, program } => {
            may_set(db, req.sub, &learner, req.now).await?;
            if let Some(program) = program {
                mine(db, req.sub, &program).await?;
                return Ok(vec![
                    Insert::row(&LEARNER_PROGRAMS)
                        .value("learner_id", learner.as_str())
                        .value("program_id", program.as_str())
                        .value("set_by", req.sub)
                        .value("set_at", at(req.now))
                        .or_update(&["program_id", "set_by", "set_at"])
                        .into(),
                    history(&learner, req.sub, event::SET, &program, req.now),
                ]);
            }
            let was = assigned(db, &learner).await?;
            Ok(vec![
                Delete::rows(&LEARNER_PROGRAMS)
                    .filter("learner_id", Op::Eq, learner.as_str())
                    .into(),
                history(
                    &learner,
                    req.sub,
                    event::CLEARED,
                    was.as_ref().map_or("", |w| w.program_id.as_str()),
                    req.now,
                ),
            ])
        }
    }
}

/// A program's fields, checked.
struct Fields {
    name: String,
    practice: String,
    technique: &'static str,
}

impl Fields {
    fn checked(name: &str, practice: &[String], technique: &str) -> Result<Fields, ApiResponse> {
        let refuse = |why: &'static str| ApiResponse::error(400, why);
        Ok(Fields {
            name: check::name(name).map_err(refuse)?,
            practice: check::kept(&check::practice(practice).map_err(refuse)?),
            technique: check::technique(technique).map_err(refuse)?,
        })
    }
}

/// Refuses unless `sub` made `program`, with the same 404 as one that
/// doesn't exist.
async fn mine<D: Db>(db: &D, sub: &str, program: &str) -> Result<(), ApiResponse> {
    if owned(db, sub)
        .await?
        .iter()
        .any(|p| p.program_id == program)
    {
        Ok(())
    } else {
        Err(ApiResponse::error(404, "that isn't one of your programs"))
    }
}

/// Refuses unless `sub` may set `learner`'s program at `now`: one of
/// their guardians, or an educator holding a live grant with `programs`.
/// A paused learner's program can't be set (decision 0006 item 7).
async fn may_set<D: Db>(db: &D, sub: &str, learner: &str, now: u64) -> Result<Via, ApiResponse> {
    let via = if learner_ids(db, sub)
        .await
        .map_err(|_| unreadable())?
        .iter()
        .any(|l| l == learner)
    {
        Via::Guardian
    } else if held(db, sub, now).await?.iter().any(|l| l == learner) {
        Via::Grant
    } else if crate::schools::educator_learners(db, sub)
        .await?
        .iter()
        .any(|l| l == learner)
    {
        Via::School
    } else {
        return Err(ApiResponse::error(404, NOT_YOURS));
    };
    match learner_row(db, learner).await? {
        Some(row) if row.paused == 0 => Ok(via),
        Some(_) => Err(ApiResponse::error(
            409,
            "a guardian paused this learner; nothing about them changes until they resume",
        )),
        None => Err(ApiResponse::error(404, NOT_YOURS)),
    }
}

/// The learners shared with `sub` by a live educator grant with the
/// `programs` scope at `now`.
async fn held<D: Db>(db: &D, sub: &str, now: u64) -> Result<Vec<String>, ApiResponse> {
    let rows: Vec<HeldRow> = db
        .all(
            &Select::all(&GRANTS)
                .columns(&["learner_id", "kind", "scopes"])
                .filter("grantee_sub", Op::Eq, sub)
                .filter("expires_at", Op::Gt, at(now))
                .order_by("approved_at", Order::Asc)
                .limit(200),
        )
        .await
        .map_err(|_| unreadable())?;
    Ok(rows
        .into_iter()
        .filter(|r| {
            kind(&r.kind) == Some(Kind::Educator)
                && read_scopes(&r.scopes).contains(&Scope::Programs)
        })
        .map(|r| r.learner_id)
        .collect())
}

/// The programs `sub` made, oldest first.
async fn owned<D: Db>(db: &D, sub: &str) -> Result<Vec<ProgramRow>, ApiResponse> {
    db.all(
        &Select::all(&PROGRAMS)
            .columns(&PROGRAM_COLUMNS)
            .filter("owner_sub", Op::Eq, sub)
            .order_by("made_at", Order::Asc)
            .limit(u32::try_from(MAX_PROGRAMS).unwrap_or(20) + 1),
    )
    .await
    .map_err(|_| unreadable())
}

async fn program_row<D: Db>(db: &D, id: &str) -> Result<Option<ProgramRow>, ApiResponse> {
    let rows: Vec<ProgramRow> = db
        .all(
            &Select::all(&PROGRAMS)
                .columns(&PROGRAM_COLUMNS)
                .filter("program_id", Op::Eq, id)
                .limit(1),
        )
        .await
        .map_err(|_| unreadable())?;
    Ok(rows.into_iter().next())
}

async fn assigned<D: Db>(db: &D, learner: &str) -> Result<Option<AssignedRow>, ApiResponse> {
    let rows: Vec<AssignedRow> = db
        .all(
            &Select::all(&LEARNER_PROGRAMS)
                .columns(&["program_id", "set_by", "set_at"])
                .filter("learner_id", Op::Eq, learner)
                .limit(1),
        )
        .await
        .map_err(|_| unreadable())?;
    Ok(rows.into_iter().next())
}

async fn learner_row<D: Db>(db: &D, learner: &str) -> Result<Option<LearnerRow>, ApiResponse> {
    let rows: Vec<LearnerRow> = db
        .all(
            &Select::all(&LEARNERS)
                .columns(&["paused"])
                .filter("learner_id", Op::Eq, learner)
                .limit(1),
        )
        .await
        .map_err(|_| unreadable())?;
    Ok(rows.into_iter().next())
}

fn program(row: ProgramRow, sub: &str) -> Program {
    Program {
        mine: row.owner_sub == sub,
        id: row.program_id,
        name: row.name,
        practice: check::read(&row.practice),
        technique: row.technique,
    }
}

/// The program each of `learners` practices, by learner. `owned` are the
/// ones already read; the rest are another adult's.
async fn programs_of<D: Db>(
    db: &D,
    learners: &[&str],
    owned: &[ProgramRow],
) -> Result<HashMap<String, ProgramRow>, ApiResponse> {
    let set: Vec<SetRow> = db
        .all_of(
            &Select::all(&LEARNER_PROGRAMS).columns(&["learner_id", "program_id"]),
            "learner_id",
            learners,
        )
        .await
        .map_err(|_| unreadable())?;
    let mut programs: HashMap<&str, ProgramRow> = owned
        .iter()
        .map(|p| (p.program_id.as_str(), p.clone()))
        .collect();
    let mut others: Vec<&str> = set
        .iter()
        .map(|s| s.program_id.as_str())
        .filter(|id| !programs.contains_key(id))
        .collect();
    others.sort_unstable();
    others.dedup();
    let read: Vec<ProgramRow> = db
        .all_of(
            &Select::all(&PROGRAMS).columns(&PROGRAM_COLUMNS),
            "program_id",
            &others,
        )
        .await
        .map_err(|_| unreadable())?;
    for row in read {
        if let Some(&id) = others.iter().find(|id| **id == row.program_id) {
            programs.insert(id, row);
        }
    }
    Ok(set
        .iter()
        .filter_map(|s| {
            let program = programs.get(s.program_id.as_str())?;
            Some((s.learner_id.clone(), program.clone()))
        })
        .collect())
}

/// `sub`'s page at `now`, with a fixed number of queries and one more for
/// each lot of learners, never one a learner: D1 answers at most 1,000 a
/// request, and a teacher may have 2,400 learners.
async fn page<D: Db>(db: &D, sub: &str, now: u64) -> Result<ProgramsPage, ApiResponse> {
    let owned = owned(db, sub).await?;
    let guarded = learner_ids(db, sub).await.map_err(|_| unreadable())?;
    let shared = held(db, sub, now).await?;
    let taught = crate::schools::educator_learners(db, sub).await?;
    let mut seen = HashSet::new();
    let all: Vec<(&str, Via)> = guarded
        .iter()
        .map(|id| (id.as_str(), Via::Guardian))
        .chain(shared.iter().map(|id| (id.as_str(), Via::Grant)))
        .chain(taught.iter().map(|id| (id.as_str(), Via::School)))
        .filter(|(id, _)| seen.insert(*id))
        .collect();
    let ids: Vec<&str> = all.iter().map(|(id, _)| *id).collect();
    let rows: Vec<NamedRow> = db
        .all_of(
            &Select::all(&LEARNERS).columns(&["learner_id", "nickname", "avatar"]),
            "learner_id",
            &ids,
        )
        .await
        .map_err(|_| unreadable())?;
    let mut named: HashMap<String, NamedRow> = rows
        .into_iter()
        .map(|row| (row.learner_id.clone(), row))
        .collect();
    let mut practiced = programs_of(db, &ids, &owned).await?;
    let learners = all
        .into_iter()
        .filter_map(|(id, via)| {
            let row = named.remove(id)?;
            Some(ProgramLearner {
                nickname: row.nickname,
                avatar: row.avatar,
                via,
                program: practiced.remove(id).map(|p| program(p, sub)),
                id: row.learner_id,
            })
        })
        .collect();
    let programs = owned.into_iter().map(|row| program(row, sub)).collect();
    Ok(ProgramsPage { programs, learners })
}

/// Removing `program`: the program and every learner's row naming it.
fn remove(program: &str) -> Vec<Write> {
    vec![
        Delete::rows(&LEARNER_PROGRAMS)
            .filter("program_id", Op::Eq, program)
            .into(),
        Delete::rows(&PROGRAMS)
            .filter("program_id", Op::Eq, program)
            .into(),
    ]
}

/// The deletes that take `learner`'s program off them, for the delete
/// batch.
#[must_use]
pub fn delete_for_learner(learner: &str) -> Vec<Write> {
    vec![
        Delete::rows(&LEARNER_PROGRAMS)
            .filter("learner_id", Op::Eq, learner)
            .into(),
    ]
}

/// The deletes for an account `sub` deletes: every program they made, off
/// every learner practicing it.
///
/// # Errors
///
/// The refusal to send when the programs can't be read.
pub async fn delete_owned<D: Db>(db: &D, sub: &str) -> Result<Vec<Write>, ApiResponse> {
    Ok(owned(db, sub)
        .await?
        .iter()
        .flat_map(|p| remove(&p.program_id))
        .collect())
}

/// `learner`'s program for their Data page and export: its name, what it
/// practices, and who set it when, as `me` sees them.
///
/// # Errors
///
/// The refusal to send when it can't be read.
pub async fn for_data<D: Db>(
    db: &D,
    learner: &str,
    me: &str,
) -> Result<Option<DataProgram>, ApiResponse> {
    let Some(set) = assigned(db, learner).await? else {
        return Ok(None);
    };
    let Some(row) = program_row(db, &set.program_id).await? else {
        return Ok(None);
    };
    Ok(Some(DataProgram {
        name: row.name,
        practice: check::read(&row.practice),
        technique: row.technique,
        set_by: if set.set_by == me {
            "you".to_owned()
        } else if learner_ids(db, &set.set_by)
            .await
            .map_err(|_| unreadable())?
            .iter()
            .any(|l| l == learner)
        {
            "another guardian".to_owned()
        } else {
            "an educator".to_owned()
        },
        set_at: crate::guardians::seconds(set.set_at),
    }))
}
