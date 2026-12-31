//! A guardian's data rights (sparkhill decision 0006 item 7, rights
//! phase 2), with no request to anyone: see everything kept about a
//! learner, export it, correct the nickname and picture, pause, delete a
//! learner, and delete the account. Each change writes one history row;
//! the history itself stays three years as the record of consent
//! (item 9) and holds IDs and event names only.
//!
//! A delete is one `product_db` batch, so it all happens or none of it
//! does, and the next call by anyone finds nothing: a session check is a
//! guardian check first (`sessions::check`), so a deleted learner's
//! session stops at once. `restore/replay-deletes.sql` replays the
//! deletes the history records after a D1 restore.

use base64::Engine;
use product_db::{Delete, Op, Order, Select, Update, Write};
use serde::Deserialize;

use super::tables::{ADULTS, CODES, GUARDIANS, HISTORY, LEARNERS};
use super::wire::{
    DataEvent, DataGuardian, DataInvite, DataPage, ExportFile, LearnerProfile, MAX_LEARNERS,
};
use super::{
    Request, check, guardians_of, history, learner_ids, must_guard, not_saved, seconds, unreadable,
};
use super::{count, zip};
use crate::api::ApiResponse;
use crate::closing::copy;
use crate::feedback::store::FeedbackDb as Db;
use crate::persona::sample::{Refused, erase};
use crate::persona::sample_sub;
use crate::retention::mail::{About, Notice, queue_for_guardians};

/// The history events this module writes. `restore/replay-deletes.sql`
/// reads the three deletes and the two pauses.
pub mod event {
    pub const CORRECTED: &str = "learner_corrected";
    pub const PAUSED: &str = "learner_paused";
    pub const RESUMED: &str = "learner_resumed";
    pub const EXPORTED: &str = "exported";
    pub const LEARNER_DELETED: &str = "learner_deleted";
    /// A guardian left a learner who stays with their other guardian.
    pub const GUARDIAN_LEFT: &str = "guardian_left";
    /// Written with an empty learner ID.
    pub const ACCOUNT_DELETED: &str = "account_deleted";
}

/// The most history rows a Data page or an export shows for one learner.
/// Phase 4's retention keeps three years; a learner with more rows than
/// this gets the oldest; phase 4 deletes rows past three years.
pub const MAX_HISTORY: u32 = 2000;

/// What a learner who is paused says when a session would start.
pub const PAUSED: &str =
    "a guardian paused this learner; resume them on their Data page to start a session";

#[derive(Debug, Deserialize)]
struct LearnerRow {
    nickname: String,
    avatar: String,
    consent_level: i64,
    created_by: String,
    created_at: i64,
    paused: i64,
}

#[derive(Debug, Deserialize)]
struct GuardianRow {
    guardian_sub: String,
    since: i64,
}

#[derive(Debug, Deserialize)]
struct InviteRow {
    made_by: String,
    expires_at: i64,
}

#[derive(Debug, Deserialize)]
struct EventRow {
    at: i64,
    actor: String,
    event: String,
    detail: String,
}

#[derive(Debug, Deserialize)]
struct AdultRow {
    guardian: i64,
    educator: i64,
    notice: i64,
    confirmed_at: i64,
    consent_method: String,
    consent_at: i64,
}

/// An account as its part to `me`: `you`, `another guardian`, or `Blue
/// Eel` for the Worker's own rows.
fn who(sub: &str, me: &str) -> String {
    if sub.is_empty() {
        "Blue Eel".to_owned()
    } else if sub == me {
        "you".to_owned()
    } else {
        "another guardian".to_owned()
    }
}

/// An educator's part, as a learner's guardian reads it.
const TEACHER: &str = "their educator";

/// Whether only an educator does `event`: their own session, or what a
/// school's teacher did for a learner until schools went (2026-12-30).
fn a_teachers(event: &str) -> bool {
    use crate::sessions::educator::event::{ENDED, STARTED};
    [STARTED, ENDED, "claim_code_made"].contains(&event) || event.starts_with("school_")
}

/// Everyone with a part in one learner, to name them by it.
struct People<'a> {
    me: &'a str,
    guardians: &'a [GuardianRow],
    /// Who did what only a teacher does ([`a_teachers`]).
    teachers: Vec<&'a str>,
}

impl<'a> People<'a> {
    fn new(me: &'a str, guardians: &'a [GuardianRow], events: &'a [EventRow]) -> Self {
        let teachers = events
            .iter()
            .filter(|e| a_teachers(&e.event))
            .map(|e| e.actor.as_str())
            .filter(|a| !a.is_empty())
            .collect();
        Self {
            me,
            guardians,
            teachers,
        }
    }

    fn guards(&self, sub: &str) -> bool {
        sub == self.me || self.guardians.iter().any(|g| g.guardian_sub == sub)
    }

    /// An account by its part: as [`who`], or as the learner's teacher.
    fn part(&self, sub: &str) -> String {
        if !self.guards(sub) && self.teachers.contains(&sub) {
            TEACHER.to_owned()
        } else {
            who(sub, self.me)
        }
    }

    /// Who did `e`: as [`Self::part`], except that an expert or educator
    /// acting on a grant (accepting, opening or ending it) who isn't known
    /// as their teacher is named by that part, never as a guardian.
    fn actor(&self, e: &EventRow) -> String {
        let part = self.part(&e.actor);
        let other = !e.actor.is_empty() && !self.guards(&e.actor) && part != TEACHER;
        if e.event.starts_with("grant_") && other {
            "an expert or educator".to_owned()
        } else {
            part
        }
    }

    /// A history detail with any account ID in it named by its part.
    /// Details hold a notice version, a session's end, a try's number, a
    /// program's ID, a `sub` or a signed consent form's record.
    fn detail(&self, text: &str) -> String {
        if let Some(mut record) = crate::grants::forms::Record::read(text) {
            record.guardian = self.part(&record.guardian);
            record.detail()
        } else if text.contains('|') {
            self.part(text)
        } else {
            text.to_owned()
        }
    }
}

async fn learner_row<D: Db>(db: &D, learner: &str) -> Result<Option<LearnerRow>, ApiResponse> {
    let rows: Vec<LearnerRow> = db
        .all(
            &Select::all(&LEARNERS)
                .columns(&[
                    "nickname",
                    "avatar",
                    "consent_level",
                    "created_by",
                    "created_at",
                    "paused",
                ])
                .filter("learner_id", Op::Eq, learner)
                .limit(1),
        )
        .await
        .map_err(|_| unreadable())?;
    Ok(rows.into_iter().next())
}

/// Whether `learner` is paused. A learner who doesn't exist isn't.
///
/// # Errors
///
/// A 503 when the database can't be read.
pub async fn paused<D: Db>(db: &D, learner: &str) -> Result<bool, ApiResponse> {
    Ok(learner_row(db, learner)
        .await?
        .is_some_and(|r| r.paused != 0))
}

/// Everything kept about `learner`, for `sub`, who must be one of their
/// guardians.
///
/// # Errors
///
/// The refusal to send: a 404 for anyone else, a 503 when unreadable.
pub async fn data<D: Db>(db: &D, sub: &str, learner: &str) -> Result<DataPage, ApiResponse> {
    must_guard(db, sub, learner).await?;
    let row = learner_row(db, learner)
        .await?
        .ok_or_else(|| ApiResponse::error(404, "that isn't one of your learners"))?;
    let guardian_rows: Vec<GuardianRow> = db
        .all(
            &guardians_of(learner)
                .columns(&["guardian_sub", "since"])
                .order_by("since", Order::Asc),
        )
        .await
        .map_err(|_| unreadable())?;
    let invite_rows: Vec<InviteRow> = db
        .all(
            &Select::all(&CODES)
                .columns(&["made_by", "expires_at"])
                .filter("learner_id", Op::Eq, learner)
                .order_by("expires_at", Order::Asc),
        )
        .await
        .map_err(|_| unreadable())?;
    let events: Vec<EventRow> = db
        .all(
            &Select::all(&HISTORY)
                .columns(&["at", "actor", "event", "detail"])
                .filter("learner_id", Op::Eq, learner)
                .order_by("at", Order::Asc)
                .limit(MAX_HISTORY),
        )
        .await
        .map_err(|_| unreadable())?;
    let people = People::new(sub, &guardian_rows, &events);
    Ok(DataPage {
        learner: LearnerProfile {
            id: learner.to_owned(),
            nickname: row.nickname,
            avatar: row.avatar,
            consent_level: u8::try_from(row.consent_level).unwrap_or(0),
            guardians: u8::try_from(guardian_rows.len()).unwrap_or(u8::MAX),
            paused: row.paused != 0,
        },
        created_at: seconds(row.created_at),
        created_by: people.part(&row.created_by),
        guardians: guardian_rows
            .iter()
            .map(|g| DataGuardian {
                who: who(&g.guardian_sub, sub),
                since: seconds(g.since),
            })
            .collect(),
        invites: invite_rows
            .iter()
            .map(|i| DataInvite {
                made_by: people.part(&i.made_by),
                expires_at: seconds(i.expires_at),
            })
            .collect(),
        grants: crate::grants::for_data(db, learner).await?,
        consent_forms: crate::grants::forms_for_data(db, learner).await?,
        programs: crate::programs::for_data(db, learner, sub).await?,
        practice: crate::grants::practice::for_data(db, learner).await?,
        history: events
            .iter()
            .map(|e| DataEvent {
                at: seconds(e.at),
                who: people.actor(e),
                event: e.event.clone(),
                detail: people.detail(&e.detail),
            })
            .collect(),
    })
}

/// What the zip's `README.txt` says.
const README: &str = "Your Blue Eel data\n\
\n\
Everything Blue Eel keeps about you and the learners you look after, or\n\
about the one learner you saved a copy of, as JSON.\n\
\n\
learners/<nickname>.json holds each learner's nickname, picture,\n\
guardians, invitations waiting, shares and history. Other adults are\n\
named by their part, never by their account.\n\
\n\
About you: account.json, in a copy of everything, holds what you\n\
confirmed about yourself, when you last signed in, your programs,\n\
the shares and requests with your name on them and your own\n\
history. For an expert it also holds your\n\
request, agreement and appointment, and your notes, answers and replies.\n\
Each tracing you uploaded is a file in tracings/; if they are more than\n\
8 MB together, account.json says how many have no file here.\n\
Times are in seconds since 1 January 1970, UTC.\n\
\n\
Not in it: the learners shared with you and their practice.\n\
That is theirs, and their guardians can save it.\n\
\n\
Consent forms: each signed consent form behind a share is listed under\n\
consent_forms, with its date, kind, size, wording version and SHA-256\n\
fingerprint. The form itself isn't in this file; keep your own copy.\n\
\n\
Practice shared: while a share carries progress or drawings, Blue Eel\n\
keeps the learner's practice for it from when it started, listed under\n\
practice. Each drawing kept is also here as an SVG file, in\n\
learners/<nickname>-drawings/.\n\
\n\
Programs: what each educator you share the learner with set for them, and\n\
what their guardians set, are listed under programs.\n\
\n\
What Blue Eel keeps and why: https://blue-eel.jimhillr.com/privacy\n";

/// A file name's part from a nickname: lower case letters and hyphens.
fn slug(nickname: &str) -> String {
    let words: Vec<String> = nickname
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_lowercase)
        .collect();
    if words.is_empty() {
        "learner".to_owned()
    } else {
        words.join("-")
    }
}

/// Each drawing a share kept for the learner `name`, as an SVG file:
/// `learners/<name>-drawings/<share>-<letter or word>-<n>.svg`, `<share>`
/// the first 8 characters of the grant's ID.
fn drawing_files(name: &str, practice: &[crate::progress::DataPractice]) -> Vec<(String, Vec<u8>)> {
    let mut files = Vec::new();
    for kept in practice {
        let share: String = kept.grant.chars().take(8).collect();
        for (n, drawing) in kept.drawings.iter().enumerate() {
            files.push((
                format!(
                    "learners/{name}-drawings/{share}-{}-{}.svg",
                    drawing.expression,
                    n + 1
                ),
                crate::progress::svg::svg(&drawing.recording).into_bytes(),
            ));
        }
    }
    files
}

/// The export of one learner (`Some`) or of `sub`'s whole account
/// (`None`), with the history rows it writes.
///
/// # Errors
///
/// The refusal to send.
pub async fn export<D: Db>(
    db: &D,
    req: Request<'_>,
    learner: Option<&str>,
) -> Result<(ExportFile, Vec<Write>), ApiResponse> {
    let ids = match learner {
        Some(id) => vec![id.to_owned()],
        None => learner_ids(db, req.sub).await.map_err(|_| unreadable())?,
    };
    let mut files = vec![("README.txt".to_owned(), README.as_bytes().to_vec())];
    let mut writes = Vec::new();
    let mut names = Vec::new();
    for id in ids.iter().take(MAX_LEARNERS) {
        let page = data(db, req.sub, id).await?;
        let mut name = slug(&page.learner.nickname);
        while names.contains(&name) {
            name.push_str("-2");
        }
        names.push(name.clone());
        let json = serde_json::to_vec_pretty(&page).map_err(|_| unreadable())?;
        files.push((format!("learners/{name}.json"), json));
        files.extend(drawing_files(&name, &page.practice));
        let what = if learner.is_some() {
            "learner"
        } else {
            "account"
        };
        writes.push(history(id, req.sub, event::EXPORTED, what, req.now));
    }
    let file_name = if learner.is_some() {
        format!(
            "blue-eel-{}-{}.zip",
            names.first().map_or("learner", String::as_str),
            zip::date(req.now)
        )
    } else {
        let mut account = account(db, req.sub).await?;
        let (own, tracings) = copy::of(db, req.sub).await.map_err(|_| unreadable())?;
        account.extend(own);
        files.extend(tracings);
        files.push((
            "account.json".to_owned(),
            serde_json::to_vec_pretty(&account).map_err(|_| unreadable())?,
        ));
        writes.push(history("", req.sub, event::EXPORTED, "account", req.now));
        format!("blue-eel-account-{}.zip", zip::date(req.now))
    };
    let bytes = zip::stored(&files);
    let file = ExportFile {
        file_name,
        zip_base64: base64::engine::general_purpose::STANDARD.encode(bytes),
    };
    Ok((file, writes))
}

/// What the account itself holds: the adult question's outcome (never
/// the year), and the adult's own history rows. [`copy::of`] adds the
/// rest.
async fn account<D: Db>(
    db: &D,
    sub: &str,
) -> Result<serde_json::Map<String, serde_json::Value>, ApiResponse> {
    let rows: Vec<AdultRow> = db
        .all(
            &Select::all(&ADULTS)
                .columns(&[
                    "guardian",
                    "educator",
                    "notice",
                    "confirmed_at",
                    "consent_method",
                    "consent_at",
                ])
                .filter("sub", Op::Eq, sub)
                .limit(1),
        )
        .await
        .map_err(|_| unreadable())?;
    let own: Vec<EventRow> = db
        .all(
            &Select::all(&HISTORY)
                .columns(&["at", "actor", "event", "detail"])
                .filter("learner_id", Op::Eq, "")
                .filter("actor", Op::Eq, sub)
                .order_by("at", Order::Asc)
                .limit(MAX_HISTORY),
        )
        .await
        .map_err(|_| unreadable())?;
    let people = People::new(sub, &[], &[]);
    let history: Vec<DataEvent> = own
        .iter()
        .map(|e| DataEvent {
            at: seconds(e.at),
            who: who(&e.actor, sub),
            event: e.event.clone(),
            detail: people.detail(&e.detail),
        })
        .collect();
    let adult = rows.first().map(|a| {
        serde_json::json!({
            "guardian": a.guardian != 0,
            "educator": a.educator != 0,
            "notice_version": a.notice,
            "confirmed_at": seconds(a.confirmed_at),
            "consent_method": a.consent_method,
            "consent_at": seconds(a.consent_at),
        })
    });
    Ok(serde_json::Map::from_iter([
        ("account".to_owned(), sub.into()),
        ("adult".to_owned(), serde_json::json!(adult)),
        ("history".to_owned(), serde_json::json!(history)),
    ]))
}

/// Correct `learner`'s nickname and picture.
///
/// # Errors
///
/// The refusal to send.
pub async fn correct<D: Db>(
    db: &D,
    req: Request<'_>,
    learner: &str,
    nickname: &str,
    avatar: &str,
) -> Result<Vec<Write>, ApiResponse> {
    let nickname = check::nickname(nickname).map_err(|w| ApiResponse::error(400, w))?;
    let avatar = check::avatar(avatar).map_err(|w| ApiResponse::error(400, w))?;
    must_guard(db, req.sub, learner).await?;
    Ok(vec![
        Update::rows(&LEARNERS)
            .set("nickname", nickname)
            .set("avatar", avatar)
            .filter("learner_id", Op::Eq, learner)
            .into(),
        history(learner, req.sub, event::CORRECTED, "", req.now),
    ])
}

/// Pause (`true`) or resume `learner`.
///
/// # Errors
///
/// The refusal to send.
pub async fn pause<D: Db>(
    db: &D,
    req: Request<'_>,
    learner: &str,
    pause: bool,
) -> Result<Vec<Write>, ApiResponse> {
    must_guard(db, req.sub, learner).await?;
    let name = if pause { event::PAUSED } else { event::RESUMED };
    Ok(vec![
        Update::rows(&LEARNERS)
            .set("paused", i64::from(pause))
            .filter("learner_id", Op::Eq, learner)
            .into(),
        history(learner, req.sub, name, "", req.now),
    ])
}

/// Every row about `learner`, deleted, and the history row that records
/// it: their grants and requests too (rights phase 3), so a deleted
/// learner's grants stop working at once, with the practice they kept.
pub(crate) fn delete_rows(learner: &str, sub: &str, now: u64) -> Vec<Write> {
    let mut writes = crate::grants::delete_for_learner(learner);
    writes.extend(crate::programs::delete_for_learner(learner));
    writes.extend(crate::retention::delete_for_learner(learner));

    writes.extend([
        Delete::rows(&CODES)
            .filter("learner_id", Op::Eq, learner)
            .into(),
        Delete::rows(&GUARDIANS)
            .filter("learner_id", Op::Eq, learner)
            .into(),
        Delete::rows(&LEARNERS)
            .filter("learner_id", Op::Eq, learner)
            .into(),
        history(learner, sub, event::LEARNER_DELETED, "", now),
    ]);
    writes
}

/// Delete `learner`, whichever of their guardians asks.
///
/// # Errors
///
/// The refusal to send.
pub async fn delete_learner<D: Db>(
    db: &D,
    req: Request<'_>,
    learner: &str,
) -> Result<Vec<Write>, ApiResponse> {
    must_guard(db, req.sub, learner).await?;
    // Their other guardian is told by email (decision 0006 item 8),
    // queued after the batch deletes what was waiting about them.
    let about = About {
        notice: Notice::LearnerDeleted,
        learner,
        email: "",
        until: 0,
    };
    let told = queue_for_guardians(db, req.sub, about, req.now)
        .await
        .map_err(|_| unreadable())?;
    let mut writes = delete_rows(learner, req.sub, req.now);
    writes.extend(told);
    Ok(writes)
}

/// Delete everything Blue Eel keeps for `req.sub`, at once and for good,
/// and leave their jimhillr account alone (PRIV-203; deleting the account
/// itself is [`crate::closing`]): each learner only they look after goes;
/// a learner with another guardian stays with them, and this guardian's
/// invite codes, grants they approved and requests they made for them go.
/// Grants they hold as an expert or educator go too, and so do an
/// expert's notes, tracings and appointment.
///
/// What they left as a persona is deleted here, through `sample` (the
/// database pinned to sample rows), before the writes this returns: if
/// either fails, they still have their account's rows and can ask again.
///
/// # Errors
///
/// The refusal to send.
pub async fn delete_account<D: Db, S: Db>(
    db: &D,
    sample: &S,
    req: Request<'_>,
) -> Result<Vec<Write>, ApiResponse> {
    delete_everything(db, sample, req.sub, "", req.now).await
}

/// [`delete_account`] for `sub`, with `detail` in its history row: empty
/// when they asked, else the reason ([`crate::retention::unopened`]).
///
/// # Errors
///
/// The refusal to send.
pub async fn delete_everything<D: Db, S: Db>(
    db: &D,
    sample: &S,
    sub: &str,
    detail: &str,
    now: u64,
) -> Result<Vec<Write>, ApiResponse> {
    let mut writes = account_rows(db, sub, detail, now).await?;
    writes.extend(crate::closing::expert_rows(sub));
    erase(sample, &sample_sub(sub), now)
        .await
        .map_err(|refused| match refused {
            Refused::Store(error) => not_saved(&error),
            Refused::NotSample => unreadable(),
        })?;
    Ok(writes)
}

/// Every row [`delete_account`] deletes for `sub`, and its history row
/// with `detail`: empty when they asked, else the reason.
///
/// # Errors
///
/// A 503 when unreadable.
pub async fn account_rows<D: Db>(
    db: &D,
    sub: &str,
    detail: &str,
    now: u64,
) -> Result<Vec<Write>, ApiResponse> {
    let (mut writes, _) = children_rows(db, sub, Leaving::ForGood, now).await?;
    writes.extend(crate::programs::delete_owned(db, sub).await?);
    writes.extend(crate::retention::delete_for_account(sub));
    writes.push(Delete::rows(&ADULTS).filter("sub", Op::Eq, sub).into());
    writes.push(history("", sub, event::ACCOUNT_DELETED, detail, now));
    Ok(writes)
}

/// How an adult leaves the learners others stay with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Leaving {
    /// Their place is deleted.
    ForGood,
    /// Their place is hidden until they keep their account or it is
    /// erased ([`crate::closing`]).
    ForNow,
}

/// Whose learners [`children_rows`] found.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Learners {
    /// Only they looked after them, so they are deleted.
    pub deleted: usize,
    /// They stay with their other guardian.
    pub shared: usize,
}

/// What goes at once when `sub` leaves, either way, because it is a
/// child's (PRIV-305): the learners only they look after, every share
/// they approved or hold with the practice it kept, and their invite
/// codes.
///
/// # Errors
///
/// A 503 when unreadable.
pub async fn children_rows<D: Db>(
    db: &D,
    sub: &str,
    leaving: Leaving,
    now: u64,
) -> Result<(Vec<Write>, Learners), ApiResponse> {
    let mut writes = Vec::new();
    let mut found = Learners::default();
    for learner in learner_ids(db, sub).await.map_err(|_| unreadable())? {
        let guardians = count(db, guardians_of(&learner))
            .await
            .map_err(|_| unreadable())?;
        if guardians < 2 {
            found.deleted += 1;
            writes.extend(delete_rows(&learner, sub, now));
            continue;
        }
        found.shared += 1;
        writes.push(
            Delete::rows(&CODES)
                .filter("learner_id", Op::Eq, learner.as_str())
                .filter("made_by", Op::Eq, sub)
                .into(),
        );
        writes.extend(crate::grants::delete_left(&learner, sub));
        if leaving == Leaving::ForGood {
            writes.push(
                Delete::rows(&GUARDIANS)
                    .filter("learner_id", Op::Eq, learner.as_str())
                    .filter("guardian_sub", Op::Eq, sub)
                    .into(),
            );
            writes.push(history(&learner, sub, event::GUARDIAN_LEFT, "", now));
        }
    }
    writes.extend(crate::grants::delete_held(sub));
    Ok((writes, found))
}
