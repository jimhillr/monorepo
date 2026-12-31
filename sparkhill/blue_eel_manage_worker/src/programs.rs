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
//! learner (`../authz/schema.zed`): `guardian + program_setter`. A
//! guardian sets it for their own learners; an educator only while a live
//! educator grant with the `programs` scope, which a guardian approved,
//! names them. The Worker reads that grant at the time of each call, so a
//! grant that ends or is revoked stops the educator at once. The program an
//! educator sets is theirs for that learner ([`tables::GRANT_PROGRAMS`]):
//! it is kept by the grant and goes with it, so two educators of one
//! learner never overwrite each other's, nor the one the learner's
//! guardians set ([`tables::LEARNER_PROGRAMS`]).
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
pub(crate) mod tests;

use std::collections::{HashMap, HashSet};

use product_db::{Delete, Insert, Op, Order, Select, Table, Update, Write};
use serde::Deserialize;

use crate::agreements::newest;
use crate::api::ApiResponse;
use crate::feedback::store::FeedbackDb as Db;
use crate::grants::check::{kind, read as read_scopes};
use crate::grants::grant_id;
use crate::grants::tables::GRANTS;
use crate::grants::wire::{Kind, Scope};
use crate::guardians::tables::LEARNERS;
use crate::guardians::wire::DataProgram;
use crate::guardians::{adult_of, at, history, learner_ids, not_saved, unreadable};
use tables::{GRANT_PROGRAMS, LEARNER_PROGRAMS, PROGRAMS};
use wire::{
    EducatorProgram, MAX_PROGRAMS, Program, ProgramLearner, ProgramsAction, ProgramsPage, Via,
};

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

/// A program set for a learner, by a guardian or by an educator.
#[derive(Debug, Clone, Deserialize)]
struct SetRow {
    learner_id: String,
    program_id: String,
    #[serde(alias = "grantee_sub")]
    set_by: String,
    set_at: i64,
    /// The educator's share; empty for a guardian's.
    #[serde(default)]
    grant_id: String,
}

const SET_COLUMNS: [&str; 4] = ["learner_id", "program_id", "set_by", "set_at"];
const GRANT_SET_COLUMNS: [&str; 5] = [
    "learner_id",
    "program_id",
    "grantee_sub",
    "set_at",
    "grant_id",
];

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

/// A live grant, as programs read it.
#[derive(Debug, Deserialize)]
struct HeldRow {
    grant_id: String,
    learner_id: String,
    label: Option<String>,
    email: String,
    kind: String,
    scopes: String,
}

const HELD_COLUMNS: [&str; 6] = ["grant_id", "learner_id", "label", "email", "kind", "scopes"];

impl HeldRow {
    /// Whether it lets the educator it names set a program.
    fn sets_programs(&self) -> bool {
        kind(&self.kind) == Some(Kind::Educator)
            && read_scopes(&self.scopes).contains(&Scope::Programs)
    }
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
            learner,
        } => {
            let fields = Fields::checked(&name, &practice, &technique)?;
            make(db, req, &fields, learner.as_deref()).await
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
            let via = may_set(db, req.sub, &learner, req.now).await?;
            if let Some(program) = program {
                mine(db, req.sub, &program).await?;
                return set(db, req, via, &learner, &program).await;
            }
            clear(db, req, via, &learner).await
        }
    }
}

/// The writes that make a program of `req.sub`'s from `fields`, set for
/// `learner` if there is one.
async fn make<D: Db>(
    db: &D,
    req: Request<'_>,
    fields: &Fields,
    learner: Option<&str>,
) -> Result<Vec<Write>, ApiResponse> {
    let via = match learner {
        Some(learner) => Some(may_set(db, req.sub, learner, req.now).await?),
        None => None,
    };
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
    let mut writes: Vec<Write> = vec![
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
    ];
    if let (Some(learner), Some(via)) = (learner, via) {
        writes.extend(set(db, req, via, learner, &id).await?);
    }
    Ok(writes)
}

/// The writes that take the program `req.sub` set by `via` off `learner`.
async fn clear<D: Db>(
    db: &D,
    req: Request<'_>,
    via: Via,
    learner: &str,
) -> Result<Vec<Write>, ApiResponse> {
    let was = match via {
        Via::Guardian => {
            set_for(
                db,
                &LEARNER_PROGRAMS,
                &SET_COLUMNS,
                "learner_id",
                &[learner],
            )
            .await?
        }
        Via::Grant => {
            let grant = grant_id(learner, req.sub);
            set_for(
                db,
                &GRANT_PROGRAMS,
                &GRANT_SET_COLUMNS,
                "grant_id",
                &[&grant],
            )
            .await?
        }
    };
    let clear = match via {
        Via::Guardian => Delete::rows(&LEARNER_PROGRAMS).filter("learner_id", Op::Eq, learner),
        Via::Grant => {
            Delete::rows(&GRANT_PROGRAMS).filter("grant_id", Op::Eq, grant_id(learner, req.sub))
        }
    };
    Ok(vec![
        clear.into(),
        history(
            learner,
            req.sub,
            event::CLEARED,
            was.first().map_or("", |w| w.program_id.as_str()),
            req.now,
        ),
    ])
}

/// The writes that set `program` for `learner`, by `req.sub`, who may: as
/// their guardians' one, or by the grant that lets an educator.
async fn set<D: Db>(
    db: &D,
    req: Request<'_>,
    via: Via,
    learner: &str,
    program: &str,
) -> Result<Vec<Write>, ApiResponse> {
    let row = match via {
        Via::Guardian => Insert::row(&LEARNER_PROGRAMS)
            .value("learner_id", learner)
            .value("program_id", program)
            .value("set_by", req.sub)
            .value("set_at", at(req.now))
            .or_update(&["program_id", "set_by", "set_at"]),
        Via::Grant => {
            let grant = grant_id(learner, req.sub);
            Insert::row(&GRANT_PROGRAMS)
                .value("grant_id", grant.as_str())
                .value("learner_id", learner)
                .value("grantee_sub", req.sub)
                .value("guardian_sub", approved_by(db, &grant).await?)
                .value("program_id", program)
                .value("set_at", at(req.now))
                .or_update(&["guardian_sub", "program_id", "set_at"])
        }
    };
    Ok(vec![
        row.into(),
        history(learner, req.sub, event::SET, program, req.now),
    ])
}

/// The guardian who approved the grant `id`.
async fn approved_by<D: Db>(db: &D, id: &str) -> Result<String, ApiResponse> {
    #[derive(Deserialize)]
    struct Row {
        approved_by: String,
    }
    let rows: Vec<Row> = db
        .all(
            &Select::all(&GRANTS)
                .columns(&["approved_by"])
                .filter("grant_id", Op::Eq, id)
                .limit(1),
        )
        .await
        .map_err(|_| unreadable())?;
    rows.into_iter()
        .next()
        .map(|r| r.approved_by)
        .ok_or_else(|| ApiResponse::error(404, NOT_YOURS))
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
                .columns(&HELD_COLUMNS)
                .filter("grantee_sub", Op::Eq, sub)
                .filter("expires_at", Op::Gt, at(now))
                .order_by("approved_at", Order::Asc)
                .limit(200),
        )
        .await
        .map_err(|_| unreadable())?;
    Ok(rows
        .into_iter()
        .filter(HeldRow::sets_programs)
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

/// The rows of `table`, one of the two that set programs, whose `column`
/// is one of `ids`.
async fn set_for<D: Db>(
    db: &D,
    table: &'static Table,
    columns: &'static [&'static str],
    column: &'static str,
    ids: &[&str],
) -> Result<Vec<SetRow>, ApiResponse> {
    db.all_of(&Select::all(table).columns(columns), column, ids)
        .await
        .map_err(|_| unreadable())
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

/// Each program `set` names, by its ID. `owned` are the ones already read;
/// the rest are another adult's.
async fn programs_of<D: Db>(
    db: &D,
    set: &[SetRow],
    owned: &[ProgramRow],
) -> Result<HashMap<String, ProgramRow>, ApiResponse> {
    let mut programs: HashMap<String, ProgramRow> = owned
        .iter()
        .map(|p| (p.program_id.clone(), p.clone()))
        .collect();
    let mut others: Vec<&str> = set
        .iter()
        .map(|s| s.program_id.as_str())
        .filter(|id| !programs.contains_key(*id))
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
    programs.extend(read.into_iter().map(|row| (row.program_id.clone(), row)));
    Ok(programs)
}

/// The label and email of each educator whose live grant on one of
/// `learners` lets them set a program, by grant.
async fn educators_of<D: Db>(
    db: &D,
    learners: &[&str],
    now: u64,
) -> Result<HashMap<String, (Option<String>, String)>, ApiResponse> {
    let rows: Vec<HeldRow> = db
        .all_of(
            &Select::all(&GRANTS)
                .columns(&HELD_COLUMNS)
                .filter("expires_at", Op::Gt, at(now)),
            "learner_id",
            learners,
        )
        .await
        .map_err(|_| unreadable())?;
    Ok(rows
        .into_iter()
        .filter(HeldRow::sets_programs)
        .map(|r| (r.grant_id, (r.label, r.email)))
        .collect())
}

/// `sub`'s page at `now`, with a fixed number of queries and one more for
/// each lot of learners, never one a learner: D1 answers at most 1,000 a
/// request, and a teacher may have 200 learners.
async fn page<D: Db>(db: &D, sub: &str, now: u64) -> Result<ProgramsPage, ApiResponse> {
    let owned = owned(db, sub).await?;
    let guarded = learner_ids(db, sub).await.map_err(|_| unreadable())?;
    let shared = held(db, sub, now).await?;

    let mut seen = HashSet::new();
    let all: Vec<(&str, Via)> = guarded
        .iter()
        .map(|id| (id.as_str(), Via::Guardian))
        .chain(shared.iter().map(|id| (id.as_str(), Via::Grant)))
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
    let of_guardians: Vec<&str> = guarded.iter().map(String::as_str).collect();
    let family = set_for(
        db,
        &LEARNER_PROGRAMS,
        &SET_COLUMNS,
        "learner_id",
        &of_guardians,
    )
    .await?;
    let taught = set_for(db, &GRANT_PROGRAMS, &GRANT_SET_COLUMNS, "learner_id", &ids).await?;
    let educators = educators_of(db, &of_guardians, now).await?;
    let all_set: Vec<SetRow> = family.iter().chain(&taught).cloned().collect();
    let found = programs_of(db, &all_set, &owned).await?;
    let read = |set: &SetRow| {
        found
            .get(&set.program_id)
            .map(|row| program(row.clone(), sub))
    };
    let learners = all
        .into_iter()
        .filter_map(|(id, via)| {
            let row = named.remove(id)?;
            let theirs = |s: &&SetRow| s.learner_id == id;
            let (mine, from_educators) = match via {
                Via::Guardian => (
                    family.iter().find(theirs),
                    taught
                        .iter()
                        .filter(theirs)
                        .filter_map(|s| {
                            let (label, email) = educators.get(&s.grant_id)?.clone();
                            Some(EducatorProgram {
                                label,
                                email,
                                program: read(s)?,
                            })
                        })
                        .collect(),
                ),
                Via::Grant => (
                    taught.iter().filter(theirs).find(|s| s.set_by == sub),
                    Vec::new(),
                ),
            };
            Some(ProgramLearner {
                nickname: row.nickname,
                avatar: row.avatar,
                via,
                program: mine.and_then(read),
                from_educators,
                id: row.learner_id,
            })
        })
        .collect();
    let programs = owned.into_iter().map(|row| program(row, sub)).collect();
    Ok(ProgramsPage { programs, learners })
}

/// Removing `program`: the program, and every row that sets it.
fn remove(program: &str) -> Vec<Write> {
    vec![
        Delete::rows(&LEARNER_PROGRAMS)
            .filter("program_id", Op::Eq, program)
            .into(),
        Delete::rows(&PROGRAMS)
            .filter("program_id", Op::Eq, program)
            .into(),
        Delete::rows(&GRANT_PROGRAMS)
            .filter("program_id", Op::Eq, program)
            .into(),
    ]
}

/// The delete that takes the program `learner`'s guardians set off them,
/// for the delete batch. An educator's goes with their grant.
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

/// The programs set for `learner`, for their Data page and export: its
/// name, what it practices, and who set it when, as `me` sees them. The
/// guardians' first, then each educator's.
///
/// # Errors
///
/// The refusal to send when they can't be read.
pub async fn for_data<D: Db>(
    db: &D,
    learner: &str,
    me: &str,
) -> Result<Vec<DataProgram>, ApiResponse> {
    let mut set = set_for(
        db,
        &LEARNER_PROGRAMS,
        &SET_COLUMNS,
        "learner_id",
        &[learner],
    )
    .await?;
    let taught = set_for(
        db,
        &GRANT_PROGRAMS,
        &GRANT_SET_COLUMNS,
        "learner_id",
        &[learner],
    )
    .await?;
    set.extend(taught);
    let found = programs_of(db, &set, &[]).await?;
    Ok(set
        .into_iter()
        .filter_map(|s| {
            let row = found.get(&s.program_id)?.clone();
            Some(DataProgram {
                name: row.name,
                practice: check::read(&row.practice),
                technique: row.technique,
                set_by: if s.set_by == me {
                    "you".to_owned()
                } else if s.grant_id.is_empty() {
                    "another guardian".to_owned()
                } else {
                    "an educator".to_owned()
                },
                set_at: crate::guardians::seconds(s.set_at),
            })
        })
        .collect())
}
