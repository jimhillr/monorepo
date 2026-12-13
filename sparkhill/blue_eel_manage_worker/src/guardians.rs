//! Guardians and the learners they own (sparkhill decision 0006, phase 1;
//! plan `../docs/plans/2026-12-guardian-learner-expert-rights.md`).
//!
//! A learner is a profile a guardian creates, never an account. Every
//! adult answers a neutral adult question first (their year of birth,
//! never kept); only a confirmed guardian with a verified email adds
//! learners, pairs devices with a one-time code shown as a QR code, and
//! invites one more guardian with equal rights. A device keeps the learner
//! key decision 0005 made, and the Worker keeps only its SHA-256, so a
//! device that already shared is claimed by pairing it, with nothing lost.
//! Every change is in an append-only history.
//!
//! All of it is off: the Worker answers 503 while `GUARDIAN_SIGN_UP` is
//! off, and sign-up opens only where `../authz/consent.toml` lists the
//! request's country after the lawyer review (HUM-EQXE). Nothing here
//! keeps a learner's practice; that waits for later phases.

pub mod check;
pub mod consent;
pub mod route;
pub mod tables;
pub mod wire;

use product_db::{Delete, Insert, Op, Select, Update, Write};
use serde::Deserialize;

use crate::api::ApiResponse;
use crate::feedback::check::id as row_id;
use crate::feedback::store::FeedbackDb as Db;
use check::{Answer, NOT_CONFIRMED};
use consent::Consent;
use tables::{ADULTS, CODES, DEVICES, GUARDIANS, HISTORY, LEARNERS};
use wire::{
    Code, Device, GuardianAction, GuardianPage, INVITE_SECONDS, LearnerProfile, MAX_DEVICES,
    MAX_GUARDIANS, MAX_LEARNERS, PAIR_SECONDS, PairRequest, Paired, Role,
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
struct AdultRow {
    guardian: i64,
    educator: i64,
    blocked: i64,
    confirmed_at: i64,
}

#[derive(Debug, Deserialize)]
struct LearnerIdRow {
    learner_id: String,
}

#[derive(Debug, Deserialize)]
struct LearnerRow {
    nickname: String,
    avatar: String,
    consent_level: i64,
}

#[derive(Debug, Deserialize)]
struct DeviceRow {
    key_hash: String,
    learner_id: String,
    name: String,
    paired_at: i64,
    last_seen_day: i64,
}

#[derive(Debug, Deserialize)]
struct CodeRow {
    code_hash: String,
    learner_id: String,
    made_by: String,
    device_name: String,
}

#[derive(Debug, Deserialize)]
struct Count {
    n: i64,
}

fn seconds(at: i64) -> u64 {
    u64::try_from(at).unwrap_or(0)
}

fn at(now: u64) -> i64 {
    i64::try_from(now).unwrap_or(i64::MAX)
}

fn unreadable() -> ApiResponse {
    ApiResponse::error(503, UNREADABLE)
}

fn not_saved(error: &product_db::Error) -> ApiResponse {
    match error {
        product_db::Error::OverBudget { .. } => ApiResponse::error(
            503,
            "Blue Eel has saved all it can for today; try again tomorrow",
        ),
        _ => ApiResponse::error(503, "nothing was saved; try again in a minute"),
    }
}

/// The short ID a device is shown and unpaired by.
fn short(key_hash: &str) -> String {
    key_hash.chars().take(8).collect()
}

/// One history row. `detail` is never personal data.
fn history(learner: &str, actor: &str, event: &str, detail: &str, now: u64) -> Write {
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

async fn count<D: Db>(db: &D, query: Select) -> Result<usize, product_db::Error> {
    let rows: Vec<Count> = db.all(&query.count()).await?;
    Ok(rows
        .first()
        .map_or(0, |r| usize::try_from(r.n).unwrap_or(usize::MAX)))
}

async fn adult_of<D: Db>(db: &D, sub: &str) -> Result<Option<AdultRow>, product_db::Error> {
    let rows: Vec<AdultRow> = db
        .all(
            &Select::all(&ADULTS)
                .columns(&["guardian", "educator", "blocked", "confirmed_at"])
                .filter("sub", Op::Eq, sub)
                .limit(1),
        )
        .await?;
    Ok(rows.into_iter().next())
}

async fn learner_ids<D: Db>(db: &D, sub: &str) -> Result<Vec<String>, product_db::Error> {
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

async fn devices_of<D: Db>(db: &D, learner: &str) -> Result<Vec<DeviceRow>, product_db::Error> {
    db.all(
        &Select::all(&DEVICES)
            .filter("learner_id", Op::Eq, learner)
            .order_by("paired_at", product_db::Order::Asc)
            .limit(u32::try_from(MAX_DEVICES).unwrap_or(5) + 1),
    )
    .await
}

fn guardians_of(learner: &str) -> Select {
    Select::all(&GUARDIANS).filter("learner_id", Op::Eq, learner)
}

/// The Guardian page for `sub`, with a code just made.
async fn page<D: Db>(
    db: &D,
    sub: &str,
    open: bool,
    code: Option<Code>,
) -> Result<GuardianPage, product_db::Error> {
    let adult = adult_of(db, sub).await?.and_then(|a| {
        (a.blocked == 0).then(|| wire::Adult {
            guardian: a.guardian != 0,
            educator: a.educator != 0,
            confirmed_at: seconds(a.confirmed_at),
        })
    });
    let mut learners = Vec::new();
    for id in learner_ids(db, sub).await? {
        let rows: Vec<LearnerRow> = db
            .all(
                &Select::all(&LEARNERS)
                    .columns(&["nickname", "avatar", "consent_level"])
                    .filter("learner_id", Op::Eq, id.as_str())
                    .limit(1),
            )
            .await?;
        let Some(row) = rows.into_iter().next() else {
            continue;
        };
        let guardians = count(db, guardians_of(&id)).await?;
        let devices = devices_of(db, &id)
            .await?
            .into_iter()
            .map(|d| Device {
                id: short(&d.key_hash),
                name: d.name,
                paired_at: seconds(d.paired_at),
                last_seen_day: seconds(d.last_seen_day),
            })
            .collect();
        learners.push(LearnerProfile {
            id,
            nickname: row.nickname,
            avatar: row.avatar,
            consent_level: u8::try_from(row.consent_level).unwrap_or(0),
            guardians: u8::try_from(guardians).unwrap_or(u8::MAX),
            devices,
        });
    }
    let (notice, notice_items) = consent::Notice::committed().map_or((0, Vec::new()), |n| {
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
    if adult.as_ref().is_none_or(|a| a.guardian == 0) {
        return ApiResponse::error(403, "answer the adult question as a guardian first");
    }
    let outcome = match action {
        GuardianAction::ConfirmAdult { .. } => return unreadable(),
        GuardianAction::AddLearner { nickname, avatar } => {
            if !open {
                return ApiResponse::error(403, NOT_OPEN_HERE);
            }
            add_learner(db, req, &nickname, &avatar).await
        }
        GuardianAction::PairDevice { learner, device } => {
            pair_code(db, req, &learner, &device).await
        }
        GuardianAction::Unpair { learner, device } => unpair(db, req, &learner, &device).await,
        GuardianAction::InviteGuardian { learner } => invite(db, req, &learner).await,
        GuardianAction::AcceptInvite { code } => {
            if !open {
                return ApiResponse::error(403, NOT_OPEN_HERE);
            }
            accept(db, req, &code).await
        }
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

async fn confirm_adult<D: Db>(
    db: &D,
    req: Request<'_>,
    open: bool,
    adult: Option<&AdultRow>,
    role: Role,
    birth_year: u16,
    notice: u32,
) -> ApiResponse {
    if !open {
        return ApiResponse::error(403, NOT_OPEN_HERE);
    }
    let current = consent::Notice::committed().map_or(0, |n| n.version);
    if notice != current {
        return ApiResponse::error(409, "the notice changed; read it again first");
    }
    let writes = match check::answer(birth_year, req.now) {
        Answer::Unsure => return ApiResponse::error(403, NOT_CONFIRMED),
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
    let blocked = matches!(check::answer(birth_year, req.now), Answer::Child);
    if let Err(error) = db.write(&writes).await {
        return not_saved(&error);
    }
    if blocked {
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
async fn must_guard<D: Db>(db: &D, sub: &str, learner: &str) -> Result<(), ApiResponse> {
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

fn new_code(
    req: Request<'_>,
    kind: &str,
    learner: &str,
    device: &str,
    lasts: u64,
) -> (Write, Code) {
    let code = check::make_code(&req.random[16..]);
    let expires_at = req.now + lasts;
    let row = Insert::row(&CODES)
        .value("code_hash", check::hash(&code))
        .value("kind", kind)
        .value("learner_id", learner)
        .value("made_by", req.sub)
        .value("device_name", device)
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

async fn pair_code<D: Db>(db: &D, req: Request<'_>, learner: &str, device: &str) -> Outcome {
    must_guard(db, req.sub, learner).await?;
    let device = check::device_name(device).map_err(|w| ApiResponse::error(400, w))?;
    let paired = devices_of(db, learner).await.map_err(|_| unreadable())?;
    if paired.len() >= MAX_DEVICES {
        return Err(ApiResponse::error(
            400,
            "a learner can have up to 5 paired devices; unpair one first",
        ));
    }
    let (row, code) = new_code(req, "pair", learner, &device, PAIR_SECONDS);
    Ok((
        vec![
            row,
            history(learner, req.sub, "pair_code_made", "", req.now),
        ],
        Some(code),
    ))
}

async fn unpair<D: Db>(db: &D, req: Request<'_>, learner: &str, device: &str) -> Outcome {
    must_guard(db, req.sub, learner).await?;
    let paired = devices_of(db, learner).await.map_err(|_| unreadable())?;
    let Some(gone) = paired
        .iter()
        .find(|d| device.len() == 8 && d.key_hash.starts_with(device))
    else {
        return Err(ApiResponse::error(
            404,
            "that device isn't paired to this learner",
        ));
    };
    Ok((
        vec![
            Delete::rows(&DEVICES)
                .filter("key_hash", Op::Eq, gone.key_hash.as_str())
                .into(),
            history(
                learner,
                req.sub,
                "device_unpaired",
                &short(&gone.key_hash),
                req.now,
            ),
        ],
        None,
    ))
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
    let (row, code) = new_code(req, "invite", learner, "", INVITE_SECONDS);
    Ok((
        vec![row, history(learner, req.sub, "invite_made", "", req.now)],
        Some(code),
    ))
}

/// The live code of `kind` typed as `typed`, if there is one.
async fn live_code<D: Db>(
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
                .columns(&["code_hash", "learner_id", "made_by", "device_name"])
                .filter("code_hash", Op::Eq, check::hash(&code))
                .filter("kind", Op::Eq, kind)
                .filter("expires_at", Op::Gt, at(now))
                .limit(1),
        )
        .await
        .map_err(|_| unreadable())?;
    Ok(rows.into_iter().next())
}

const WRONG_CODE: &str = "that code isn't right or has expired";

async fn accept<D: Db>(db: &D, req: Request<'_>, typed: &str) -> Outcome {
    let Some(code) = live_code(db, typed, "invite", req.now).await? else {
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
    Ok((
        vec![
            Insert::row(&GUARDIANS)
                .value("learner_id", learner)
                .value("guardian_sub", req.sub)
                .value("since", at(req.now))
                .into(),
            used,
            history(learner, req.sub, "guardian_added", &code.made_by, req.now),
        ],
        None,
    ))
}

/// `GET` or `POST` [`wire::PAIR_PATH`] from Blue Eel with the device's
/// learner key, already hashed (`key_hash`), while `GUARDIAN_SIGN_UP` is
/// on. `POST` pairs with a code a guardian made; `GET` answers the
/// learner the device is paired to, and notes the day it was seen.
pub async fn device<D: Db>(
    db: &D,
    key_hash: &str,
    method: &str,
    body: &str,
    now: u64,
) -> ApiResponse {
    let rows: Result<Vec<DeviceRow>, _> = db
        .all(
            &Select::all(&DEVICES)
                .filter("key_hash", Op::Eq, key_hash)
                .limit(1),
        )
        .await;
    let Ok(rows) = rows else {
        return unreadable();
    };
    let current = rows.into_iter().next();
    let today = i64::try_from(now / 86_400).unwrap_or(0);
    if method != "POST" {
        let Some(device) = current else {
            return ApiResponse::error(404, "this device isn't paired to a learner");
        };
        if device.last_seen_day != today {
            // A failed note of the day only leaves the old one.
            let _ = db
                .write(&[Update::rows(&DEVICES)
                    .set("last_seen_day", today)
                    .filter("key_hash", Op::Eq, key_hash)
                    .into()])
                .await;
        }
        return paired(db, &device.learner_id).await;
    }
    let Ok(request) = serde_json::from_str::<PairRequest>(body) else {
        return ApiResponse::error(400, "that isn't a pairing code");
    };
    let code = match live_code(db, &request.code, "pair", now).await {
        Ok(Some(code)) => code,
        Ok(None) => return ApiResponse::error(404, WRONG_CODE),
        Err(refusal) => return refusal,
    };
    let used: Write = Delete::rows(&CODES)
        .filter("code_hash", Op::Eq, code.code_hash.as_str())
        .into();
    if let Some(device) = current {
        if device.learner_id == code.learner_id {
            let _ = db.write(&[used]).await;
            return paired(db, &device.learner_id).await;
        }
        return ApiResponse::error(
            409,
            "this device is paired to another learner; their guardian unpairs it first",
        );
    }
    let Ok(paired_now) = devices_of(db, &code.learner_id).await else {
        return unreadable();
    };
    if paired_now.len() >= MAX_DEVICES {
        return ApiResponse::error(400, "this learner already has 5 paired devices");
    }
    let writes = [
        Insert::row(&DEVICES)
            .value("key_hash", key_hash)
            .value("learner_id", code.learner_id.as_str())
            .value("name", code.device_name.as_str())
            .value("paired_by", code.made_by.as_str())
            .value("paired_at", at(now))
            .value("last_seen_day", today)
            .into(),
        used,
        history(
            &code.learner_id,
            &code.made_by,
            "device_paired",
            &short(key_hash),
            now,
        ),
    ];
    if let Err(error) = db.write(&writes).await {
        return not_saved(&error);
    }
    paired(db, &code.learner_id).await
}

async fn paired<D: Db>(db: &D, learner: &str) -> ApiResponse {
    let rows: Result<Vec<LearnerRow>, _> = db
        .all(
            &Select::all(&LEARNERS)
                .columns(&["nickname", "avatar", "consent_level"])
                .filter("learner_id", Op::Eq, learner)
                .limit(1),
        )
        .await;
    match rows.map(|r| r.into_iter().next()) {
        Ok(Some(row)) => ApiResponse::json(
            200,
            &serde_json::json!(Paired {
                nickname: row.nickname,
                avatar: row.avatar,
            }),
        ),
        Ok(None) => ApiResponse::error(404, "this device isn't paired to a learner"),
        Err(_) => unreadable(),
    }
}

#[cfg(test)]
mod tests;
