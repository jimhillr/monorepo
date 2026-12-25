//! Schools (sparkhill decision 0002 item 6, decision 0006 item 10; phase 6
//! of `../docs/plans/2026-12-guardian-learner-expert-rights.md`).
//!
//! An educator acting for a school adds learners for a class under the
//! school's consent, for use only in that class's handwriting practice.
//! The educator agrees to the school notice's terms
//! (`../docs/privacy/school-notice.toml`) for each school: that they
//! teach there, that the school authorized them, and that they give each
//! family the plain list of what is kept (`[home]`), which the page
//! carries to print or send. That makes `school#educator`; each learner
//! they add makes `learner#school` and `learner#educator`
//! (`../authz/schema.zed`), which let them set the learner's program
//! ([`crate::programs`]). A school learner has no guardian, no drawings
//! and nothing shared: only a nickname, a picture, their class, their
//! program, and how they did in the class's sessions ([`practice`]).
//!
//! A guardian claims a school learner with a code from the educator
//! ([`wire::SchoolsAction::ClaimCode`], accepted as an invite on `/join`,
//! [`crate::guardians`]), which adds them as the learner's guardian with
//! every data right. The school's link ends when the educator removes the
//! learner or ends the school, when the educator deletes their account,
//! and by itself on the 31 August after the class ends ([`sweep`]); a
//! learner no guardian claimed is deleted then, and a claimed one stays
//! with their guardian.
//!
//! The route answers 503 while `GUARDIAN_SIGN_UP` is off, and 403 unless
//! the admin turned the `school_accounts` flag on for the educator
//! (`../authz/flags.toml`, [`crate::flags::schools_on`]): the legal
//! review (HUM-EQXE) decides when it opens for everyone. Each change is a
//! history row whose detail is an ID, never a name.

pub mod check;
pub mod educators;
pub mod practice;
pub mod tables;
pub mod wire;

#[cfg(test)]
mod educator_tests;
#[cfg(test)]
mod joining_tests;
#[cfg(test)]
mod practice_tests;
#[cfg(test)]
mod size_tests;
#[cfg(test)]
mod tests;

use std::collections::HashMap;

use product_db::{Delete, Insert, Op, Order, Select, Update, Write};
use serde::Deserialize;

use crate::agreements::newest;
use crate::api::ApiResponse;
use crate::feedback::store::FeedbackDb as Db;
use crate::guardians::joining::has_guardian;
use crate::guardians::rights::Leaving;
use crate::guardians::tables::{CODES, LEARNERS};
use crate::guardians::{adult_of, at, count, history, not_saved, seconds, unreadable};
use tables::{CLASS_LETTERS, CLASSES, PICTURE_CODES, SCHOOL_EDUCATORS, SCHOOL_LEARNERS, SCHOOLS};
use wire::{
    CLAIM_SECONDS, ClaimCode, Class, ClassLearner, ClassProgress, EducatorInvite, Home,
    MAX_CLASS_LEARNERS, MAX_CLASS_SECONDS, MAX_CLASSES, MAX_SCHOOLS, School, SchoolsAction,
    SchoolsPage,
};

/// The school notice, served on the page and agreed to per school.
pub const NOTICE: &str = include_str!("../../docs/privacy/school-notice.toml");

/// The code kind in `blue_eel_learner_codes` a claim code has.
pub const CLAIM: &str = "claim";

/// The history events schools write. Each detail is an ID, never a name.
pub mod event {
    /// Written with an empty learner ID; the detail is the school's ID
    /// and the notice version.
    pub const SCHOOL_ADDED: &str = "school_added";
    /// Written with an empty learner ID; the detail is the school's ID
    /// and the notice version.
    pub const TERMS_AGREED: &str = "school_terms_agreed";
    /// Written with an empty learner ID; the detail is the class's ID.
    pub const CLASS_ADDED: &str = "class_added";
    /// The detail is the class's ID.
    pub const LEARNER_ADDED: &str = "school_learner_added";
    pub const CLAIM_CODE_MADE: &str = "claim_code_made";
    /// A guardian claimed the learner; the detail is the educator who made
    /// the code.
    pub const CLAIMED: &str = "learner_claimed";
    /// The school's link to a claimed learner ended; the detail is why.
    pub const LINK_ENDED: &str = "school_link_ended";
    /// Written with an empty learner ID; the detail is the school's ID.
    pub const SCHOOL_ENDED: &str = "school_ended";
    /// Written with an empty learner ID; the detail is the school's ID
    /// and a random ID for the invitation, never the code.
    pub const EDUCATOR_INVITED: &str = "school_educator_invited";
    /// Written with an empty learner ID; the detail is the school's ID,
    /// the notice version and the educator who made the code.
    pub const EDUCATOR_JOINED: &str = "school_educator_joined";
    /// Written with an empty learner ID; the detail is the school's ID.
    pub const EDUCATOR_LEFT: &str = "school_educator_left";
    /// A teacher started a session for a learner in their class; the
    /// detail is `ends <seconds>`.
    pub const SESSION_STARTED: &str = "school_session_started";
    /// The teacher's session ended before its time.
    pub const SESSION_ENDED: &str = "school_session_ended";
    /// A teacher opened the class's progress, on a learner a guardian
    /// claimed; the detail is the class's ID.
    pub const PROGRESS_OPENED: &str = "school_progress_opened";
    /// Written with an empty learner ID; the detail is the class's ID.
    pub const PICTURE_CODES_ON: &str = "class_picture_codes_on";
    /// Written with an empty learner ID; the detail is the class's ID.
    pub const PICTURE_CODES_OFF: &str = "class_picture_codes_off";
    /// The detail of a delete or a link the sweep ended.
    pub const CLASS_OVER: &str = "class over";
}

/// What the route says to an adult the flag doesn't open it for.
pub const SCHOOLS_OFF: &str = "school accounts aren't open yet";

/// What a school, class or learner that isn't the educator's says.
const NOT_YOURS: &str = "that isn't one of your schools, classes or learners";

/// What a claim code for a learner a guardian looks after says: only that
/// guardian adds another ([`crate::guardians::joining`]).
const HAS_GUARDIAN: &str = "a guardian looks after this learner now; only they can invite another";

/// How many classes the sweep ends in one run.
const CLASSES_PER_RUN: u32 = 5;

/// `school-notice.toml`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Notice {
    pub version: u32,
    /// What the newest version changed.
    pub changed: String,
    pub terms: Vec<String>,
    pub home: Home,
}

impl Notice {
    /// The committed file.
    ///
    /// # Errors
    ///
    /// The file doesn't parse (a test keeps that from landing).
    pub fn committed() -> Result<Self, toml::de::Error> {
        toml::from_str(NOTICE)
    }
}

/// One signed-in educator's request to [`wire::SCHOOLS_PATH`].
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

#[derive(Debug, Deserialize)]
struct SchoolRow {
    school_id: String,
    name: String,
    terms: i64,
}

#[derive(Debug, Deserialize)]
struct SchoolId {
    school_id: String,
}

#[derive(Debug, Deserialize)]
struct EducatorRow {
    educator_sub: String,
}

#[derive(Debug, Deserialize)]
struct ClassRow {
    class_id: String,
    school_id: String,
    name: String,
    ends_at: i64,
    delete_at: i64,
}

#[derive(Debug, Deserialize)]
struct LinkRow {
    learner_id: String,
    class_id: String,
    school_id: String,
    claimed: i64,
}

#[derive(Debug, Deserialize)]
struct LearnerRow {
    learner_id: String,
    nickname: String,
    avatar: String,
}

const CLASS_COLUMNS: [&str; 5] = ["class_id", "school_id", "name", "ends_at", "delete_at"];
const LINK_COLUMNS: [&str; 4] = ["learner_id", "class_id", "school_id", "claimed"];

/// Answer `req` on `db`: `GET` the page, `POST` an action and the page
/// after it. The caller checked the flag.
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
    let Some(adult) = adult.filter(|a| a.blocked == 0 && a.educator != 0) else {
        return ApiResponse::error(403, "answer the adult question as a teacher first");
    };
    let Ok(notice) = Notice::committed() else {
        return unreadable();
    };
    let mut shown = Shown::default();
    if req.method == "POST" {
        let Ok(action) = serde_json::from_str::<SchoolsAction>(req.body) else {
            return ApiResponse::error(400, "that isn't a schools action");
        };
        if action.needs_newest_notice()
            && let Err(refusal) = newest(&adult)
        {
            return refusal;
        }
        let writes = match act(db, req, &notice, action).await {
            Ok((writes, made)) => {
                shown = made;
                writes
            }
            Err(refusal) => return refusal,
        };
        // Opening the progress of a class no guardian watches writes nothing.
        if !writes.is_empty()
            && let Err(error) = db.write(&writes).await
        {
            return not_saved(&error);
        }
    }
    match page(db, req.sub, notice, shown).await {
        Ok(page) => ApiResponse::json(200, &serde_json::json!(page)),
        Err(refusal) => refusal,
    }
}

/// What an action made or opened, shown once on the page after it.
#[derive(Debug, Default)]
struct Shown {
    code: Option<ClaimCode>,
    invite: Option<EducatorInvite>,
    progress: Option<ClassProgress>,
}

/// What an action writes and what it shows, or why it was refused.
type Outcome = Result<(Vec<Write>, Shown), ApiResponse>;

// Here, not beside the type: Blue Eel keeps an exact copy of `wire.rs`.
impl SchoolsAction {
    /// Whether it keeps something new, which waits until the educator
    /// agreed to the learner notice as it is now (standards decision
    /// 0057). The school's own terms are checked as well.
    #[must_use]
    pub fn needs_newest_notice(&self) -> bool {
        match self {
            Self::AddSchool { .. }
            | Self::AddClass { .. }
            | Self::AddLearner { .. }
            | Self::ClaimCode { .. }
            | Self::InviteEducator { .. }
            | Self::JoinSchool { .. } => true,
            Self::PictureCodes { on, .. } => *on,
            Self::AgreeTerms { .. }
            | Self::RemoveLearner { .. }
            | Self::EndSchool { .. }
            | Self::LeaveSchool { .. }
            | Self::ClassProgress { .. } => false,
        }
    }
}

async fn act<D: Db>(db: &D, req: Request<'_>, notice: &Notice, action: SchoolsAction) -> Outcome {
    let none = |writes| Ok((writes, Shown::default()));
    match action {
        SchoolsAction::AddSchool { name, notice: seen } => add_school(db, req, notice, &name, seen)
            .await
            .map(|w| (w, Shown::default())),
        SchoolsAction::AgreeTerms {
            school,
            notice: seen,
        } => {
            current(notice, seen)?;
            must_act(db, req.sub, &school).await?;
            none(vec![
                Update::rows(&SCHOOLS)
                    .set("terms", i64::from(seen))
                    .set("agreed_at", at(req.now))
                    .filter("school_id", Op::Eq, school.as_str())
                    .into(),
                history(
                    "",
                    req.sub,
                    event::TERMS_AGREED,
                    &format!("{school} notice {seen}"),
                    req.now,
                ),
            ])
        }
        SchoolsAction::AddClass {
            school,
            name,
            ends_on,
        } => add_class(db, req, &school, &name, &ends_on)
            .await
            .map(|w| (w, Shown::default())),
        SchoolsAction::AddLearner {
            class,
            nickname,
            avatar,
        } => add_learner(db, req, notice, &class, &nickname, &avatar).await,
        SchoolsAction::ClaimCode { learner } => claim_code(db, req, &learner).await,
        SchoolsAction::RemoveLearner { learner } => {
            let link = learner_link(db, req.sub, &learner).await?;
            none(unlink(&link, req.sub, "", req.now))
        }
        SchoolsAction::EndSchool { school } => {
            must_act(db, req.sub, &school).await?;
            none(end_school(db, &school, req.sub, req.now).await?)
        }
        SchoolsAction::InviteEducator { school } => {
            let (writes, invite) = educators::invite(db, req, &school).await?;
            let shown = Shown {
                invite: Some(invite),
                ..Shown::default()
            };
            Ok((writes, shown))
        }
        SchoolsAction::JoinSchool { code, notice: seen } => {
            none(educators::join(db, req, notice, &code, seen).await?)
        }
        SchoolsAction::LeaveSchool { school } => none(educators::leave(db, req, &school).await?),
        SchoolsAction::PictureCodes { class, on } => {
            none(practice::set_codes(db, req, &class, on).await?)
        }
        SchoolsAction::ClassProgress { class } => {
            let (writes, progress) = practice::open(db, req, &class).await?;
            let shown = Shown {
                progress: Some(progress),
                ..Shown::default()
            };
            Ok((writes, shown))
        }
    }
}

async fn add_school<D: Db>(
    db: &D,
    req: Request<'_>,
    notice: &Notice,
    name: &str,
    seen: u32,
) -> Result<Vec<Write>, ApiResponse> {
    let name = check::name(name).map_err(|w| ApiResponse::error(400, w))?;
    current(notice, seen)?;
    if school_ids(db, req.sub).await?.len() >= MAX_SCHOOLS {
        return Err(ApiResponse::error(
            400,
            "you can act for up to 3 schools; end one first",
        ));
    }
    let id = crate::guardians::check::hash(&format!(
        "school {} {}",
        req.sub,
        crate::guardians::check::hex(req.random)
    ));
    Ok(vec![
        Insert::row(&SCHOOLS)
            .value("school_id", id.as_str())
            .value("name", name.as_str())
            .value("made_by", req.sub)
            .value("made_at", at(req.now))
            .value("terms", i64::from(seen))
            .value("agreed_at", at(req.now))
            .into(),
        Insert::row(&SCHOOL_EDUCATORS)
            .value("school_id", id.as_str())
            .value("educator_sub", req.sub)
            .value("since", at(req.now))
            .into(),
        history(
            "",
            req.sub,
            event::SCHOOL_ADDED,
            &format!("{id} notice {seen}"),
            req.now,
        ),
    ])
}

async fn add_class<D: Db>(
    db: &D,
    req: Request<'_>,
    school: &str,
    name: &str,
    ends_on: &str,
) -> Result<Vec<Write>, ApiResponse> {
    let name = check::name(name).map_err(|w| ApiResponse::error(400, w))?;
    let ends_at = check::day(ends_on)
        .filter(|&end| end > req.now && end <= req.now + MAX_CLASS_SECONDS)
        .ok_or_else(|| {
            ApiResponse::error(
                400,
                "a class ends on a day within the next 13 months, as 2027-06-15",
            )
        })?;
    must_act(db, req.sub, school).await?;
    if classes_of(db, school).await?.len() >= MAX_CLASSES {
        return Err(ApiResponse::error(
            400,
            "a school can have up to 20 classes at once",
        ));
    }
    let id = crate::guardians::check::hash(&format!(
        "class {school} {}",
        crate::guardians::check::hex(req.random)
    ));
    Ok(vec![
        Insert::row(&CLASSES)
            .value("class_id", id.as_str())
            .value("school_id", school)
            .value("name", name.as_str())
            .value("ends_at", at(ends_at))
            .value("delete_at", at(check::august_31_after(ends_at)))
            .value("made_by", req.sub)
            .value("made_at", at(req.now))
            .into(),
        history("", req.sub, event::CLASS_ADDED, &id, req.now),
    ])
}

/// Refuses a notice version that isn't the committed one.
fn current(notice: &Notice, seen: u32) -> Result<(), ApiResponse> {
    if seen == notice.version {
        Ok(())
    } else {
        Err(ApiResponse::error(
            409,
            "the school notice changed; read it again first",
        ))
    }
}

async fn add_learner<D: Db>(
    db: &D,
    req: Request<'_>,
    notice: &Notice,
    class: &str,
    nickname: &str,
    avatar: &str,
) -> Outcome {
    let nickname =
        crate::guardians::check::nickname(nickname).map_err(|w| ApiResponse::error(400, w))?;
    let avatar = crate::guardians::check::avatar(avatar).map_err(|w| ApiResponse::error(400, w))?;
    let row = class_row(db, class).await?.ok_or_else(not_yours)?;
    let school = must_act(db, req.sub, &row.school_id).await?;
    if school.terms != i64::from(notice.version) {
        return Err(ApiResponse::error(
            409,
            "the school notice changed; agree to it again for this school first",
        ));
    }
    if seconds(row.ends_at) <= req.now {
        return Err(ApiResponse::error(409, "that class has ended"));
    }
    let learners = count(
        db,
        Select::all(&SCHOOL_LEARNERS).filter("class_id", Op::Eq, class),
    )
    .await
    .map_err(|_| unreadable())?;
    if learners >= MAX_CLASS_LEARNERS {
        return Err(ApiResponse::error(
            400,
            "a class can have up to 40 learners",
        ));
    }
    let id = crate::guardians::check::learner_id(&req.random[..16]);
    Ok((
        vec![
            Insert::row(&LEARNERS)
                .value("learner_id", id.as_str())
                .value("nickname", nickname)
                .value("avatar", avatar)
                .value("consent_level", 0)
                .value("created_by", req.sub)
                .value("created_at", at(req.now))
                .value("paused", 0)
                .into(),
            Insert::row(&SCHOOL_LEARNERS)
                .value("learner_id", id.as_str())
                .value("class_id", class)
                .value("school_id", row.school_id.as_str())
                .value("educator_sub", req.sub)
                .value("since", at(req.now))
                .value("claimed", 0)
                .into(),
            history(&id, req.sub, event::LEARNER_ADDED, class, req.now),
        ],
        Shown::default(),
    ))
}

async fn claim_code<D: Db>(db: &D, req: Request<'_>, learner: &str) -> Outcome {
    learner_link(db, req.sub, learner).await?;
    if has_guardian(db, learner).await? {
        return Err(ApiResponse::error(400, HAS_GUARDIAN));
    }
    let code = crate::guardians::check::make_code(&req.random[16..]);
    let expires_at = req.now + CLAIM_SECONDS;
    Ok((
        vec![
            Insert::row(&CODES)
                .value("code_hash", crate::guardians::check::hash(&code))
                .value("kind", CLAIM)
                .value("learner_id", learner)
                .value("made_by", req.sub)
                .value("expires_at", at(expires_at))
                .into(),
            history(learner, req.sub, event::CLAIM_CODE_MADE, "", req.now),
        ],
        Shown {
            code: Some(ClaimCode {
                learner: learner.to_owned(),
                code,
                expires_at,
            }),
            ..Shown::default()
        },
    ))
}

fn not_yours() -> ApiResponse {
    ApiResponse::error(404, NOT_YOURS)
}

/// The IDs of the schools `sub` acts for.
async fn school_ids<D: Db>(db: &D, sub: &str) -> Result<Vec<String>, ApiResponse> {
    let rows: Vec<SchoolId> = db
        .all(
            &Select::all(&SCHOOL_EDUCATORS)
                .columns(&["school_id"])
                .filter("educator_sub", Op::Eq, sub)
                .order_by("since", Order::Asc)
                .limit(u32::try_from(MAX_SCHOOLS).unwrap_or(3) + 1),
        )
        .await
        .map_err(|_| unreadable())?;
    Ok(rows.into_iter().map(|r| r.school_id).collect())
}

/// `school`, if `sub` acts for it; the same 404 as one that doesn't exist
/// otherwise.
async fn must_act<D: Db>(db: &D, sub: &str, school: &str) -> Result<SchoolRow, ApiResponse> {
    if !school_ids(db, sub).await?.iter().any(|s| s == school) {
        return Err(not_yours());
    }
    let rows: Vec<SchoolRow> = db
        .all(
            &Select::all(&SCHOOLS)
                .columns(&["school_id", "name", "terms"])
                .filter("school_id", Op::Eq, school)
                .limit(1),
        )
        .await
        .map_err(|_| unreadable())?;
    rows.into_iter().next().ok_or_else(not_yours)
}

async fn class_row<D: Db>(db: &D, class: &str) -> Result<Option<ClassRow>, ApiResponse> {
    let rows: Vec<ClassRow> = db
        .all(
            &Select::all(&CLASSES)
                .columns(&CLASS_COLUMNS)
                .filter("class_id", Op::Eq, class)
                .limit(1),
        )
        .await
        .map_err(|_| unreadable())?;
    Ok(rows.into_iter().next())
}

async fn classes_of<D: Db>(db: &D, school: &str) -> Result<Vec<ClassRow>, ApiResponse> {
    db.all(
        &Select::all(&CLASSES)
            .columns(&CLASS_COLUMNS)
            .filter("school_id", Op::Eq, school)
            .order_by("made_at", Order::Asc)
            .limit(u32::try_from(MAX_CLASSES).unwrap_or(20) + 1),
    )
    .await
    .map_err(|_| unreadable())
}

async fn links_in<D: Db>(db: &D, class: &str) -> Result<Vec<LinkRow>, product_db::Error> {
    links_of(db, &[class]).await
}

/// The links of every class in `classes`, oldest first.
async fn links_of<D: Db>(db: &D, classes: &[&str]) -> Result<Vec<LinkRow>, product_db::Error> {
    db.all_of(
        &Select::all(&SCHOOL_LEARNERS)
            .columns(&LINK_COLUMNS)
            .order_by("since", Order::Asc)
            .limit(most(MAX_CLASS_LEARNERS, classes)),
        "class_id",
        classes,
    )
    .await
}

/// The query limit for up to `each` rows, and one over, in every one of
/// `of`.
fn most(each: usize, of: &[&str]) -> u32 {
    u32::try_from((each + 1) * of.len()).unwrap_or(u32::MAX)
}

/// Every class of `schools` with its links: the schools in the order
/// given, each one's classes and each class's learners oldest first. Two
/// queries, however many classes there are.
async fn rooms<D: Db>(
    db: &D,
    schools: &[&str],
) -> Result<Vec<(ClassRow, Vec<LinkRow>)>, ApiResponse> {
    let mut classes: Vec<ClassRow> = db
        .all_of(
            &Select::all(&CLASSES)
                .columns(&CLASS_COLUMNS)
                .order_by("made_at", Order::Asc)
                .limit(most(MAX_CLASSES, schools)),
            "school_id",
            schools,
        )
        .await
        .map_err(|_| unreadable())?;
    // A stable sort, so each school's classes stay oldest first.
    classes.sort_by_key(|c| schools.iter().position(|s| *s == c.school_id));
    let links = links_of(db, &class_ids(&classes))
        .await
        .map_err(|_| unreadable())?;
    let mut by_class: HashMap<String, Vec<LinkRow>> = HashMap::new();
    for link in links {
        by_class
            .entry(link.class_id.clone())
            .or_default()
            .push(link);
    }
    Ok(classes
        .into_iter()
        .map(|class| {
            let links = by_class.remove(&class.class_id).unwrap_or_default();
            (class, links)
        })
        .collect())
}

fn class_ids(classes: &[ClassRow]) -> Vec<&str> {
    classes.iter().map(|c| c.class_id.as_str()).collect()
}

/// `learner`'s link to a school `sub` acts for; the same 404 as a learner
/// who doesn't exist otherwise.
async fn learner_link<D: Db>(db: &D, sub: &str, learner: &str) -> Result<LinkRow, ApiResponse> {
    let rows: Vec<LinkRow> = db
        .all(
            &Select::all(&SCHOOL_LEARNERS)
                .columns(&LINK_COLUMNS)
                .filter("learner_id", Op::Eq, learner)
                .limit(1),
        )
        .await
        .map_err(|_| unreadable())?;
    let link = rows.into_iter().next().ok_or_else(not_yours)?;
    if school_ids(db, sub).await?.contains(&link.school_id) {
        Ok(link)
    } else {
        Err(not_yours())
    }
}

/// The learners in the classes of every school `sub` acts for, whose
/// program they may set (`learner#educator`, [`crate::programs`]).
///
/// # Errors
///
/// The refusal to send when they can't be read.
pub async fn educator_learners<D: Db>(db: &D, sub: &str) -> Result<Vec<String>, ApiResponse> {
    let schools = school_ids(db, sub).await?;
    let schools: Vec<&str> = schools.iter().map(String::as_str).collect();
    Ok(rooms(db, &schools)
        .await?
        .into_iter()
        .flat_map(|(_, links)| links)
        .map(|link| link.learner_id)
        .collect())
}

/// Ending `link`: a learner no guardian claimed is deleted with every row
/// about them; a claimed one stays with their guardian, and only the
/// school's link, the class's progress and its claim codes go. `detail` says why the sweep did
/// it, empty when the educator did.
fn unlink(link: &LinkRow, actor: &str, detail: &str, now: u64) -> Vec<Write> {
    let learner = link.learner_id.as_str();
    if link.claimed == 0 {
        let mut writes = crate::guardians::rights::delete_rows(learner, actor, now);
        if !detail.is_empty() {
            // Say why in the history: the delete row has no detail.
            writes.push(history(learner, actor, event::LINK_ENDED, detail, now));
        }
        return writes;
    }
    let mut writes = delete_for_learner(learner);
    writes.extend([
        Delete::rows(&CODES)
            .filter("learner_id", Op::Eq, learner)
            .filter("kind", Op::Eq, CLAIM)
            .into(),
        history(learner, actor, event::LINK_ENDED, detail, now),
    ]);
    writes
}

/// Every write that ends `school`: each class's learners as [`unlink`],
/// the classes, who acts for it and the school.
async fn end_school<D: Db>(
    db: &D,
    school: &str,
    actor: &str,
    now: u64,
) -> Result<Vec<Write>, ApiResponse> {
    let mut writes = Vec::new();
    for class in classes_of(db, school).await? {
        for link in links_in(db, &class.class_id)
            .await
            .map_err(|_| unreadable())?
        {
            writes.extend(unlink(&link, actor, "", now));
        }
    }
    writes.extend([
        Delete::rows(&PICTURE_CODES)
            .filter("school_id", Op::Eq, school)
            .into(),
        Delete::rows(&CLASSES)
            .filter("school_id", Op::Eq, school)
            .into(),
        educators::end(school),
        Delete::rows(&SCHOOL_EDUCATORS)
            .filter("school_id", Op::Eq, school)
            .into(),
        Delete::rows(&SCHOOLS)
            .filter("school_id", Op::Eq, school)
            .into(),
        history("", actor, event::SCHOOL_ENDED, school, now),
    ]);
    Ok(writes)
}

/// The school link's rows about `learner`, the class's progress with it,
/// for the learner delete batch.
#[must_use]
pub fn delete_for_learner(learner: &str) -> Vec<Write> {
    vec![
        Delete::rows(&SCHOOL_LEARNERS)
            .filter("learner_id", Op::Eq, learner)
            .into(),
        Delete::rows(&CLASS_LETTERS)
            .filter("learner_id", Op::Eq, learner)
            .into(),
    ]
}

/// The writes for an account `sub` deletes: each school only they act for
/// ends, as [`wire::SchoolsAction::EndSchool`]; any other school just
/// loses them. A teacher leaving [`Leaving::ForNow`] keeps their place,
/// hidden; only the invitations they made go.
///
/// # Errors
///
/// The refusal to send when the schools can't be read.
pub async fn delete_for_educator<D: Db>(
    db: &D,
    sub: &str,
    leaving: Leaving,
    now: u64,
) -> Result<Vec<Write>, ApiResponse> {
    let mut writes = Vec::new();
    for school in school_ids(db, sub).await? {
        let educators: Vec<EducatorRow> = db
            .all(
                &Select::all(&SCHOOL_EDUCATORS)
                    .columns(&["educator_sub"])
                    .filter("school_id", Op::Eq, school.as_str())
                    .limit(2),
            )
            .await
            .map_err(|_| unreadable())?;
        if educators.iter().all(|e| e.educator_sub == sub) {
            writes.extend(end_school(db, &school, sub, now).await?);
        } else if leaving == Leaving::ForNow {
            writes.push(educators::uninvite(&school, sub));
        } else {
            writes.extend(educators::left(&school, sub));
            writes.push(history("", sub, event::EDUCATOR_LEFT, &school, now));
        }
    }
    Ok(writes)
}

/// A guardian `sub` claiming `learner` with a claim code `made_by` an
/// educator (from [`crate::guardians`]'s `AcceptInvite`): they become the
/// learner's guardian, and the learner stays with them when the class
/// ends. Every other claim code for the learner goes.
#[must_use]
pub fn claim(learner: &str, sub: &str, made_by: &str, now: u64) -> Vec<Write> {
    vec![
        Update::rows(&SCHOOL_LEARNERS)
            .set("claimed", 1)
            .filter("learner_id", Op::Eq, learner)
            .into(),
        Delete::rows(&CODES)
            .filter("learner_id", Op::Eq, learner)
            .filter("kind", Op::Eq, CLAIM)
            .into(),
        history(learner, sub, event::CLAIMED, made_by, now),
    ]
}

/// The daily sweep's step (rights phase 4's [`crate::retention::sweep`]):
/// each class whose 31 August has come ends, a few a run. Answers how
/// many learners were deleted.
///
/// # Errors
///
/// A refused read or write; the rest waits for the next sweep.
pub async fn sweep<D: Db>(db: &D, now: u64) -> Result<usize, product_db::Error> {
    let classes: Vec<ClassRow> = db
        .all(
            &Select::all(&CLASSES)
                .columns(&CLASS_COLUMNS)
                .filter("delete_at", Op::Le, at(now))
                .order_by("delete_at", Order::Asc)
                .limit(CLASSES_PER_RUN),
        )
        .await?;
    let mut deleted = 0;
    for class in classes {
        let mut writes = Vec::new();
        for link in links_in(db, &class.class_id).await? {
            deleted += usize::from(link.claimed == 0);
            writes.extend(unlink(&link, "", event::CLASS_OVER, now));
        }
        writes.extend([
            Delete::rows(&PICTURE_CODES)
                .filter("class_id", Op::Eq, class.class_id.as_str())
                .into(),
            Delete::rows(&CLASSES)
                .filter("class_id", Op::Eq, class.class_id.as_str())
                .into(),
        ]);
        db.write(&writes).await?;
    }
    Ok(deleted)
}

/// `sub`'s page, with what the action just made or opened. It takes a
/// few queries, one more a school and one more for each lot of learners,
/// never one a learner (D1 answers at most 1,000 a request).
async fn page<D: Db>(
    db: &D,
    sub: &str,
    notice: Notice,
    shown: Shown,
) -> Result<SchoolsPage, ApiResponse> {
    let ids = school_ids(db, sub).await?;
    let ids: Vec<&str> = ids.iter().map(String::as_str).collect();
    let mut rows: Vec<SchoolRow> = db
        .all_of(
            &Select::all(&SCHOOLS).columns(&["school_id", "name", "terms"]),
            "school_id",
            &ids,
        )
        .await
        .map_err(|_| unreadable())?;
    let mut classes = classes_on_page(db, &ids).await?;
    let mut schools = Vec::new();
    for id in ids {
        let at = rows
            .iter()
            .position(|row| row.school_id == id)
            .ok_or_else(not_yours)?;
        let row = rows.swap_remove(at);
        schools.push(School {
            educators: educators::on_page(db, id).await?,
            classes: classes.remove(id).unwrap_or_default(),
            id: row.school_id,
            name: row.name,
            terms: u32::try_from(row.terms).unwrap_or(0),
        });
    }
    Ok(SchoolsPage {
        notice: notice.version,
        changed: notice.changed,
        terms: notice.terms,
        home: notice.home,
        schools,
        code: shown.code,
        invite: shown.invite,
        progress: shown.progress,
    })
}

/// The classes of each of `schools` with their learners, by school.
async fn classes_on_page<D: Db>(
    db: &D,
    schools: &[&str],
) -> Result<HashMap<String, Vec<Class>>, ApiResponse> {
    let (classes, links): (Vec<ClassRow>, Vec<Vec<LinkRow>>) =
        rooms(db, schools).await?.into_iter().unzip();
    let codes = practice::seeds_of(db, &class_ids(&classes)).await?;
    let ids: Vec<&str> = links
        .iter()
        .flatten()
        .map(|l| l.learner_id.as_str())
        .collect();
    let rows: Vec<LearnerRow> = db
        .all_of(
            &Select::all(&LEARNERS).columns(&["learner_id", "nickname", "avatar"]),
            "learner_id",
            &ids,
        )
        .await
        .map_err(|_| unreadable())?;
    let mut named: HashMap<String, LearnerRow> = rows
        .into_iter()
        .map(|row| (row.learner_id.clone(), row))
        .collect();
    let mut by_school: HashMap<String, Vec<Class>> = HashMap::new();
    for (class, links) in classes.into_iter().zip(links) {
        let codes = codes.get(&class.class_id).map(String::as_str);
        let learners = links
            .into_iter()
            .filter_map(|link| {
                let learner = named.remove(&link.learner_id)?;
                Some(ClassLearner {
                    pictures: practice::shown(codes, &link.learner_id),
                    id: link.learner_id,
                    nickname: learner.nickname,
                    avatar: learner.avatar,
                    claimed: link.claimed != 0,
                })
            })
            .collect();
        by_school.entry(class.school_id).or_default().push(Class {
            id: class.class_id,
            name: class.name,
            ends_at: seconds(class.ends_at),
            delete_at: seconds(class.delete_at),
            learners,
        });
    }
    Ok(by_school)
}
