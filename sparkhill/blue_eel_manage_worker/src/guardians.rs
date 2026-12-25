//! Guardians and the learners they own (sparkhill decision 0006, phase 1;
//! plan `../docs/plans/2026-12-guardian-learner-expert-rights.md`).
//!
//! A learner is a profile a guardian creates, never an account. Every
//! adult answers a neutral adult question first (their year of birth,
//! never kept); only a confirmed guardian with a verified email adds
//! learners and invites one more guardian with equal rights. Nothing is
//! tied to a device (decision 0006 item 4): a learner practices on a
//! tablet only while one of their guardians is signed in to Blue Eel there.
//! Every change is in an append-only history.
//!
//! The Worker answers 503 while `GUARDIAN_SIGN_UP` is off, and sign-up
//! opens only where `../authz/consent.toml` lists the request's country
//! (the United States since Jim, 2026-12-14, while the lawyer review,
//! HUM-EQXE, is pending). Nothing here keeps a learner's practice; that
//! waits for later phases. A guardian's data rights (phase 2) are in
//! [`rights`].

pub mod check;
pub mod consent;
pub mod join;
pub mod rights;
pub mod route;
pub mod tables;
pub mod wire;
pub mod zip;

use product_db::{Delete, Insert, Op, Select, Write};
use serde::Deserialize;

use crate::agreements;
use crate::api::ApiResponse;
use crate::feedback::check::id as row_id;
use crate::feedback::store::FeedbackDb as Db;
use check::{Answer, NOT_CONFIRMED};
use consent::Consent;
use tables::{ADULTS, CODES, GUARDIANS, HISTORY, LEARNERS};
use wire::{
    Code, GuardianAction, GuardianPage, INVITE_SECONDS, LearnerProfile, MAX_GUARDIANS,
    MAX_LEARNERS, Role,
};

/// What every route says while guardian sign-up is switched off
/// (`GUARDIAN_SIGN_UP` in `wrangler.toml`).
pub const SIGN_UP_OFF: &str = "guardian accounts aren't open yet";

/// What sign-up says where `consent.toml` doesn't open it.
pub const NOT_OPEN_HERE: &str = "guardian accounts aren't open where you are yet";

/// What every refusal to read says.
const UNREADABLE: &str = "your learners could not be read; try again in a minute";

/// One signed-in adult's request to [`wire::GUARDIAN_PATH`].
#[derive(Debug, Clone, Copy)]
pub struct Request<'a> {
    /// Their Auth0 `sub`.
    pub sub: &'a str,
    /// Whether the token carried a verified email (decision 0006 item 2).
    pub verified: bool,
    /// Upper case.
    pub method: &'a str,
    pub body: &'a str,
    /// Seconds since the Unix epoch.
    pub now: u64,
    /// Cloudflare's `CF-IPCountry`.
    pub country: Option<&'a str>,
    /// 32 random bytes from the Worker's `crypto.getRandomValues`.
    pub random: &'a [u8; 32],
}

#[derive(Debug, Deserialize)]
pub(crate) struct AdultRow {
    pub(crate) guardian: i64,
    pub(crate) educator: i64,
    pub(crate) blocked: i64,
    /// The learner notice version they agreed to.
    pub(crate) notice: i64,
    confirmed_at: i64,
}

#[derive(Debug, Deserialize)]
struct LearnerIdRow {
    learner_id: String,
}

#[derive(Debug, Deserialize)]
pub(crate) struct LearnerRow {
    pub(crate) nickname: String,
    pub(crate) avatar: String,
    consent_level: i64,
    #[serde(default)]
    pub(crate) paused: i64,
}

#[derive(Debug, Deserialize)]
pub(crate) struct CodeRow {
    pub(crate) code_hash: String,
    pub(crate) learner_id: String,
    pub(crate) made_by: String,
    pub(crate) expires_at: i64,
}

#[derive(Debug, Deserialize)]
struct Count {
    n: i64,
}

pub(crate) fn seconds(at: i64) -> u64 {
    u64::try_from(at).unwrap_or(0)
}

pub(crate) fn at(now: u64) -> i64 {
    i64::try_from(now).unwrap_or(i64::MAX)
}

pub(crate) fn unreadable() -> ApiResponse {
    ApiResponse::error(503, UNREADABLE)
}

pub(crate) fn not_saved(error: &product_db::Error) -> ApiResponse {
    match error {
        product_db::Error::OverBudget { .. } => ApiResponse::error(
            503,
            "Blue Eel has saved all it can for today; try again tomorrow",
        ),
        _ => ApiResponse::error(503, "nothing was saved; try again in a minute"),
    }
}

/// One history row. `detail` is never personal data.
pub(crate) fn history(learner: &str, actor: &str, event: &str, detail: &str, now: u64) -> Write {
    Insert::row(&HISTORY)
        .value(
            "id",
            row_id(&["learner", learner, actor, event, detail, &now.to_string()]),
        )
        .value("at", at(now))
        .value("learner_id", learner)
        .value("actor", actor)
        .value("event", event)
        .value("detail", detail)
        .into()
}

pub(crate) async fn count<D: Db>(db: &D, query: Select) -> Result<usize, product_db::Error> {
    let rows: Vec<Count> = db.all(&query.count()).await?;
    Ok(rows
        .first()
        .map_or(0, |r| usize::try_from(r.n).unwrap_or(usize::MAX)))
}

pub(crate) async fn adult_of<D: Db>(
    db: &D,
    sub: &str,
) -> Result<Option<AdultRow>, product_db::Error> {
    let rows: Vec<AdultRow> = db
        .all(
            &Select::all(&ADULTS)
                .columns(&["guardian", "educator", "blocked", "notice", "confirmed_at"])
                .filter("sub", Op::Eq, sub)
                .limit(1),
        )
        .await?;
    Ok(rows.into_iter().next())
}

pub(crate) async fn learner_ids<D: Db>(
    db: &D,
    sub: &str,
) -> Result<Vec<String>, product_db::Error> {
    let rows: Vec<LearnerIdRow> = db
        .all(
            &Select::all(&GUARDIANS)
                .columns(&["learner_id"])
                .filter("guardian_sub", Op::Eq, sub)
                .order_by("since", product_db::Order::Asc)
                .limit(u32::try_from(MAX_LEARNERS).unwrap_or(10) + 1),
        )
        .await?;
    Ok(rows.into_iter().map(|r| r.learner_id).collect())
}

pub(crate) fn guardians_of(learner: &str) -> Select {
    Select::all(&GUARDIANS).filter("learner_id", Op::Eq, learner)
}

/// The Guardian page for `sub`, with a code just made.
async fn page<D: Db>(
    db: &D,
    sub: &str,
    open: bool,
    code: Option<Code>,
) -> Result<GuardianPage, product_db::Error> {
    let adult = adult_of(db, sub).await?.filter(|a| a.blocked == 0);
    let newest = adult.as_ref().is_none_or(agreements::is_newest);
    let adult = adult.map(|a| wire::Adult {
        guardian: a.guardian != 0,
        educator: a.educator != 0,
        confirmed_at: seconds(a.confirmed_at),
    });
    let mut learners = Vec::new();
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
        let guardians = count(db, guardians_of(&id)).await?;
        learners.push(LearnerProfile {
            id,
            nickname: row.nickname,
            avatar: row.avatar,
            consent_level: u8::try_from(row.consent_level).unwrap_or(0),
            guardians: u8::try_from(guardians).unwrap_or(u8::MAX),
            paused: row.paused != 0,
        });
    }
    let committed = consent::Notice::committed();
    let agree_again = committed
        .as_ref()
        .ok()
        .filter(|_| !newest)
        .map(|n| n.changed.clone());
    let (notice, notice_items) = committed.map_or((0, Vec::new()), |n| {
        let items = n
            .item
            .into_iter()
            .map(|i| wire::NoticeItem {
                level: i.level,
                says: i.says,
            })
            .collect();
        (n.version, items)
    });
    Ok(GuardianPage {
        open,
        notice,
        notice_items,
        agree_again,
        adult,
        learners,
        code,
    })
}

async fn answer_page<D: Db>(db: &D, sub: &str, open: bool, code: Option<Code>) -> ApiResponse {
    match page(db, sub, open, code).await {
        Ok(page) => ApiResponse::json(200, &serde_json::json!(page)),
        Err(_) => unreadable(),
    }
}

/// `GET` or `POST` [`wire::GUARDIAN_PATH`] for a signed-in adult, while
/// `GUARDIAN_SIGN_UP` is on. `consent` is `consent.toml`.
pub async fn handle<D: Db>(db: &D, consent: &Consent, req: Request<'_>) -> ApiResponse {
    if !req.verified {
        return ApiResponse::error(
            403,
            "sign in with an email your jimhillr account has verified first",
        );
    }
    let open = consent.open_in(req.country);
    if req.method != "POST" {
        return answer_page(db, req.sub, open, None).await;
    }
    let Ok(action) = serde_json::from_str::<GuardianAction>(req.body) else {
        return ApiResponse::error(400, "that isn't a guardian action");
    };
    let Ok(adult) = adult_of(db, req.sub).await else {
        return unreadable();
    };
    if adult.as_ref().is_some_and(|a| a.blocked != 0) {
        return ApiResponse::error(403, NOT_CONFIRMED);
    }
    if let GuardianAction::ConfirmAdult {
        role,
        birth_year,
        notice,
    } = action
    {
        return confirm_adult(db, req, open, adult.as_ref(), role, birth_year, notice).await;
    }
    if let GuardianAction::AgreeNotice { notice } = action {
        return agree_notice(db, req, open, adult.as_ref(), notice).await;
    }
    // Anyone may delete what Blue Eel keeps, experts included.
    let any_adult = matches!(action, GuardianAction::DeleteAccount);
    if !any_adult && adult.as_ref().is_none_or(|a| a.guardian == 0) {
        return ApiResponse::error(403, "answer the adult question as a guardian first");
    }
    if action.needs_newest_notice()
        && let Some(Err(refusal)) = adult.as_ref().map(agreements::newest)
    {
        return refusal;
    }
    let outcome = match action {
        GuardianAction::ConfirmAdult { .. } | GuardianAction::AgreeNotice { .. } => {
            return unreadable();
        }
        GuardianAction::AddLearner { nickname, avatar } => {
            if !open {
                return ApiResponse::error(403, NOT_OPEN_HERE);
            }
            add_learner(db, req, &nickname, &avatar).await
        }
        GuardianAction::InviteGuardian { learner } => invite(db, req, &learner).await,
        GuardianAction::AcceptInvite { code } => {
            if !open {
                return ApiResponse::error(403, NOT_OPEN_HERE);
            }
            accept(db, req, &code).await
        }
        // The data rights (decision 0006 item 7) work wherever the
        // guardian is: sign-up closing never locks anyone out of them.
        GuardianAction::Data { learner } => {
            return match rights::data(db, req.sub, &learner).await {
                Ok(page) => ApiResponse::json(200, &serde_json::json!(page)),
                Err(refusal) => refusal,
            };
        }
        GuardianAction::Export { learner } => {
            return match rights::export(db, req, learner.as_deref()).await {
                Ok((file, writes)) => match db.write(&writes).await {
                    Ok(()) => ApiResponse::json(200, &serde_json::json!(file)),
                    Err(error) => not_saved(&error),
                },
                Err(refusal) => refusal,
            };
        }
        GuardianAction::Correct {
            learner,
            nickname,
            avatar,
        } => rights::correct(db, req, &learner, &nickname, &avatar)
            .await
            .map(|w| (w, None)),
        GuardianAction::Pause { learner } => rights::pause(db, req, &learner, true)
            .await
            .map(|w| (w, None)),
        GuardianAction::Resume { learner } => rights::pause(db, req, &learner, false)
            .await
            .map(|w| (w, None)),
        GuardianAction::DeleteLearner { learner } => rights::delete_learner(db, req, &learner)
            .await
            .map(|w| (w, None)),
        GuardianAction::DeleteAccount => rights::delete_account(db, req).await.map(|w| (w, None)),
    };
    match outcome {
        Ok((writes, code)) => {
            if let Err(error) = db.write(&writes).await {
                return not_saved(&error);
            }
            answer_page(db, req.sub, open, code).await
        }
        Err(refusal) => refusal,
    }
}

/// What an action writes and the code it shows, or why it was refused.
type Outcome = Result<(Vec<Write>, Option<Code>), ApiResponse>;

/// Any adult may agree to the notice as it is now, wherever they are:
/// sign-up closing never leaves someone on an old one.
async fn agree_notice<D: Db>(
    db: &D,
    req: Request<'_>,
    open: bool,
    adult: Option<&AdultRow>,
    notice: u32,
) -> ApiResponse {
    if adult.is_none() {
        return ApiResponse::error(403, "answer the adult question first");
    }
    match agreements::agree(req.sub, notice, req.now) {
        Ok(writes) => match db.write(&writes).await {
            Ok(()) => answer_page(db, req.sub, open, None).await,
            Err(error) => not_saved(&error),
        },
        Err(refusal) => refusal,
    }
}

/// Confirms `role` for the caller. The year of birth decides it once: an
/// account that already confirmed a role isn't asked again, and a year it
/// sends anyway (a page opened before this rule) can refuse the new role
/// but never takes away the one it has, which would lock a guardian out of
/// their learners' data for one mistyped digit (decision 0006 item 2).
async fn confirm_adult<D: Db>(
    db: &D,
    req: Request<'_>,
    open: bool,
    adult: Option<&AdultRow>,
    role: Role,
    birth_year: Option<u16>,
    notice: u32,
) -> ApiResponse {
    if !open {
        return ApiResponse::error(403, NOT_OPEN_HERE);
    }
    let current = consent::Notice::committed().map_or(0, |n| n.version);
    if notice != current {
        return ApiResponse::error(409, "the notice changed; read it again first");
    }
    let confirmed = adult.is_some_and(|a| a.guardian != 0 || a.educator != 0);
    let answer = match birth_year {
        Some(year) => check::answer(year, req.now),
        None if confirmed => Answer::Adult,
        None => return ApiResponse::error(400, "say what year you were born"),
    };
    let writes = match answer {
        Answer::Unsure => return ApiResponse::error(403, NOT_CONFIRMED),
        Answer::Child if confirmed => return ApiResponse::error(403, NOT_CONFIRMED),
        Answer::Child => vec![
            Insert::row(&ADULTS)
                .value("sub", req.sub)
                .value("guardian", 0)
                .value("educator", 0)
                .value("blocked", 1)
                .value("notice", i64::from(notice))
                .value("confirmed_at", at(req.now))
                .value("consent_method", "")
                .value("consent_at", 0)
                .or_update(&["guardian", "educator", "blocked", "notice", "confirmed_at"])
                .into(),
            history("", req.sub, "adult_blocked", "", req.now),
        ],
        Answer::Adult => {
            let guardian = role == Role::Guardian || adult.is_some_and(|a| a.guardian != 0);
            let educator = role == Role::Educator || adult.is_some_and(|a| a.educator != 0);
            let role_name = match role {
                Role::Guardian => "guardian",
                Role::Educator => "educator",
            };
            vec![
                Insert::row(&ADULTS)
                    .value("sub", req.sub)
                    .value("guardian", i64::from(guardian))
                    .value("educator", i64::from(educator))
                    .value("blocked", 0)
                    .value("notice", i64::from(notice))
                    .value("confirmed_at", at(req.now))
                    .value("consent_method", "")
                    .value("consent_at", 0)
                    .or_update(&["guardian", "educator", "notice", "confirmed_at"])
                    .into(),
                history(
                    "",
                    req.sub,
                    "adult_confirmed",
                    &format!("{role_name} notice {notice}"),
                    req.now,
                ),
            ]
        }
    };
    if let Err(error) = db.write(&writes).await {
        return not_saved(&error);
    }
    if answer == Answer::Child {
        return ApiResponse::error(403, NOT_CONFIRMED);
    }
    answer_page(db, req.sub, open, None).await
}

async fn add_learner<D: Db>(db: &D, req: Request<'_>, nickname: &str, avatar: &str) -> Outcome {
    let nickname = check::nickname(nickname).map_err(|w| ApiResponse::error(400, w))?;
    let avatar = check::avatar(avatar).map_err(|w| ApiResponse::error(400, w))?;
    let mine = learner_ids(db, req.sub).await.map_err(|_| unreadable())?;
    if mine.len() >= MAX_LEARNERS {
        return Err(ApiResponse::error(
            400,
            "a guardian can look after up to 10 learners",
        ));
    }
    let id = check::learner_id(&req.random[..16]);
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
            Insert::row(&GUARDIANS)
                .value("learner_id", id.as_str())
                .value("guardian_sub", req.sub)
                .value("since", at(req.now))
                .into(),
            history(&id, req.sub, "learner_created", "", req.now),
        ],
        None,
    ))
}

/// Refuses unless `sub` is one of `learner`'s guardians, with the same
/// 404 as a learner who doesn't exist.
pub(crate) async fn must_guard<D: Db>(db: &D, sub: &str, learner: &str) -> Result<(), ApiResponse> {
    let mine = count(
        db,
        guardians_of(learner).filter("guardian_sub", Op::Eq, sub),
    )
    .await
    .map_err(|_| unreadable())?;
    if mine == 0 {
        Err(ApiResponse::error(404, "that isn't one of your learners"))
    } else {
        Ok(())
    }
}

fn new_code(req: Request<'_>, kind: &str, learner: &str, lasts: u64) -> (Write, Code) {
    let code = check::make_code(&req.random[16..]);
    let expires_at = req.now + lasts;
    let row = Insert::row(&CODES)
        .value("code_hash", check::hash(&code))
        .value("kind", kind)
        .value("learner_id", learner)
        .value("made_by", req.sub)
        .value("expires_at", at(expires_at))
        .into();
    (
        row,
        Code {
            kind: kind.to_owned(),
            code,
            expires_at,
        },
    )
}

async fn invite<D: Db>(db: &D, req: Request<'_>, learner: &str) -> Outcome {
    must_guard(db, req.sub, learner).await?;
    let guardians = count(db, guardians_of(learner))
        .await
        .map_err(|_| unreadable())?;
    if guardians >= MAX_GUARDIANS {
        return Err(ApiResponse::error(
            400,
            "a learner can have up to 2 guardians",
        ));
    }
    let (row, code) = new_code(req, "invite", learner, INVITE_SECONDS);
    Ok((
        vec![row, history(learner, req.sub, "invite_made", "", req.now)],
        Some(code),
    ))
}

/// The live code of `kind` typed as `typed`, if there is one.
pub(crate) async fn live_code<D: Db>(
    db: &D,
    typed: &str,
    kind: &str,
    now: u64,
) -> Result<Option<CodeRow>, ApiResponse> {
    let Some(code) = check::typed_code(typed) else {
        return Ok(None);
    };
    let rows: Vec<CodeRow> = db
        .all(
            &Select::all(&CODES)
                .columns(&["code_hash", "learner_id", "made_by", "expires_at"])
                .filter("code_hash", Op::Eq, check::hash(&code))
                .filter("kind", Op::Eq, kind)
                .filter("expires_at", Op::Gt, at(now))
                .limit(1),
        )
        .await
        .map_err(|_| unreadable())?;
    Ok(rows.into_iter().next())
}

/// What a code that opens nothing is told, signed in or not.
pub const WRONG_CODE: &str = "that code isn't right or has expired";

/// Wrong invite codes one account may type in [`WRONG_CODES_WINDOW`]
/// before the Worker stops checking them (threat SPK-T11). A code is 10
/// characters from 32, so 5 tries an hour leave a guesser nothing.
pub const WRONG_CODES: usize = 5;

/// The window [`WRONG_CODES`] counts over, in seconds.
pub const WRONG_CODES_WINDOW: u64 = 3600;

/// What the account is told once it has typed [`WRONG_CODES`] wrong codes.
pub const TOO_MANY_WRONG: &str =
    "that's 5 wrong codes in an hour; wait an hour, or ask the other guardian for a new code";

/// The history event for one wrong code; its detail is the try's number.
pub(crate) const WRONG_EVENT: &str = "invite_code_wrong";

/// How many wrong codes `sub` typed in the last [`WRONG_CODES_WINDOW`].
pub(crate) async fn wrong_codes<D: Db>(db: &D, sub: &str, now: u64) -> Result<usize, ApiResponse> {
    count(
        db,
        Select::all(&HISTORY)
            .filter("learner_id", Op::Eq, "")
            .filter("actor", Op::Eq, sub)
            .filter("event", Op::Eq, WRONG_EVENT)
            .filter("at", Op::Gt, at(now.saturating_sub(WRONG_CODES_WINDOW))),
    )
    .await
    .map_err(|_| unreadable())
}

async fn accept<D: Db>(db: &D, req: Request<'_>, typed: &str) -> Outcome {
    let wrong = wrong_codes(db, req.sub, req.now).await?;
    if wrong >= WRONG_CODES {
        return Err(ApiResponse::error(429, TOO_MANY_WRONG));
    }
    let invite = live_code(db, typed, "invite", req.now).await?;
    let claim = match invite {
        Some(_) => None,
        None => live_code(db, typed, crate::schools::CLAIM, req.now).await?,
    };
    let claiming = claim.is_some();
    let Some(code) = invite.or(claim) else {
        // Counted in the history before answering, so the next try sees it.
        let try_number = (wrong + 1).to_string();
        db.write(&[history("", req.sub, WRONG_EVENT, &try_number, req.now)])
            .await
            .map_err(|e| not_saved(&e))?;
        return Err(ApiResponse::error(404, WRONG_CODE));
    };
    let used = Delete::rows(&CODES)
        .filter("code_hash", Op::Eq, code.code_hash.as_str())
        .into();
    let learner = code.learner_id.as_str();
    if must_guard(db, req.sub, learner).await.is_ok() {
        return Ok((vec![used], None));
    }
    let guardians = count(db, guardians_of(learner))
        .await
        .map_err(|_| unreadable())?;
    if guardians >= MAX_GUARDIANS {
        return Err(ApiResponse::error(
            400,
            "a learner can have up to 2 guardians",
        ));
    }
    let mine = learner_ids(db, req.sub).await.map_err(|_| unreadable())?;
    if mine.len() >= MAX_LEARNERS {
        return Err(ApiResponse::error(
            400,
            "a guardian can look after up to 10 learners",
        ));
    }
    let mut writes = vec![
        Insert::row(&GUARDIANS)
            .value("learner_id", learner)
            .value("guardian_sub", req.sub)
            .value("since", at(req.now))
            .into(),
        used,
        history(learner, req.sub, "guardian_added", &code.made_by, req.now),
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
    Ok((writes, None))
}

#[cfg(test)]
mod tests;
