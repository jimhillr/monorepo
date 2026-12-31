//! Guardian-approved grants (sparkhill decision 0006 item 5, rights
//! phase 3; plan `../docs/plans/2026-12-guardian-learner-expert-rights.md`).
//!
//! A grant shares one learner with one expert or educator, for the scopes
//! a guardian approved (`progress`, `drawings`, and `programs` and
//! `sessions` for educators), until it expires: an expert's after 90 days, an
//! educator's at the next 31 July, never more than 12 months on. Either
//! side asks:
//!
//! - **A guardian shares** by typing an appointed expert's email
//!   ([`wire::GrantsAction::Share`]), or makes a share link an expert or
//!   educator accepts on `/join` ([`wire::GrantsAction::ShareLink`]).
//! - **An expert or educator asks** with a follow link they hand to a
//!   family ([`wire::GrantsAction::FollowLink`]), which a guardian
//!   approves for one learner on `/join`.
//! - **Blue Eel's Share panel** asks during the guardian's learner session
//!   ([`wire::GrantsAction::Ask`]), with the guardian's own token and the
//!   learner's ID, never a device key; the guardian approves or declines
//!   it later in guardian mode.
//!
//! Nothing is shared before a guardian approves, and not even then: an
//! approval checks `../authz/consent.toml` lets a signed consent form
//! reach level 2 (item 3), names the learner notice version, and makes
//! the grant wait until the expert or educator uploads the form the
//! guardian signed ([`forms`], Jim 2026-12-21). Only that confirmation
//! makes a grant live, and only a live grant keeps the learner's practice
//! from then on ([`practice`]). A request, link or wait nobody answers
//! ends after 14 days. A guardian renews a grant, and a guardian, the
//! grantee, or the admin removing an expert ends it at once ([`end_for_removed`]). An expert
//! receives and opens a grant only while they still `tune` and have
//! accepted the expert agreement; the admin never receives one. Each
//! time a grantee opens a learner is a row in the learner's history.
//!
//! The Worker answers 503 unless `GUARDIAN_SIGN_UP` is on and sharing is
//! on for the caller: `LEARNER_SHARING` is on, or the admin turned the
//! `learner_sharing` flag on for them ([`crate::flags::sharing_on`],
//! [`route::answer_grants`]). A learner's
//! grants join the guardian's Data page, the delete batch and the restore
//! replay ([`for_data`], [`delete_for_learner`], [`delete_left`],
//! [`delete_held`], `restore/replay-deletes.sql`).

pub mod check;
pub mod cleanup;
pub mod forms;
pub mod give;
pub mod practice;
pub mod route;
mod rules;
pub mod tables;
pub mod take;
pub mod wire;

use std::collections::HashMap;

use auth_sdk_authz::access::{Access, AccessStore};
use product_db::{Delete, Insert, Op, Order, Select, Write, requests};
use serde::Deserialize;

use crate::access::permissions;
use crate::api::ApiResponse;
use crate::asks;
use crate::feedback::store::FeedbackDb as Db;
use crate::guardians::consent::{Consent, Notice};
use crate::guardians::tables::LEARNERS;
use crate::guardians::wire::DataGrant;
use crate::guardians::{TOO_MANY_WRONG, WRONG_CODES};
use crate::guardians::{
    WRONG_CODE, WRONG_EVENT, adult_of, at, history, learner_ids, not_saved, seconds, unreadable,
    wrong_codes,
};
use crate::lookup::Lookup;
use tables::{GRANTS, REQUESTS};
use wire::{
    Given, GrantCode, GrantsAction, GrantsPage, Held, Kind, MAX_GRANTS, Scope, SignsInWith, Waiting,
};

pub use cleanup::{
    delete_for_learner, delete_held, delete_left, end_for_removed, for_data, forms_for_data,
};
pub(crate) use forms::may_ask;
pub(crate) use rules::{
    can_be_given, current_notice, expert_by_email, guardian, may_receive, may_take, room_for,
};

/// The history events grants write. Each detail is a grant's or a
/// request's ID, but [`event::FORM_CONFIRMED`]'s, the form's
/// [`forms::Record`]. `restore/replay-deletes.sql` reads
/// [`event::REVOKED`] and [`event::DECLINED`].
pub mod event {
    pub const REQUESTED: &str = "grant_requested";
    pub const LINK_MADE: &str = "grant_link_made";
    pub const APPROVED: &str = "grant_approved";
    pub const ACCEPTED: &str = "grant_accepted";
    pub const DECLINED: &str = "grant_declined";
    pub const RENEWED: &str = "grant_renewed";
    pub const REVOKED: &str = "grant_revoked";
    pub const OPENED: &str = "grant_opened";
    /// The expert or educator confirmed the guardian signed the consent
    /// form, and uploaded it: the grant went live.
    pub const FORM_CONFIRMED: &str = "grant_form_confirmed";
    /// A guardian looked up the email the grantee signs in with now.
    pub const EMAIL_SHOWN: &str = "grant_email_shown";
}

/// What the route says while sharing is switched off.
pub const SHARING_OFF: &str = "sharing a learner isn't open yet";

/// What a grant someone may not see answers, as one that doesn't exist.
pub const NOT_SHARED: &str = "that learner isn't shared with you";

/// What an approval says while `consent.toml` names no way to consent to
/// sharing (level 2).
pub const NO_CONSENT: &str =
    "sharing a learner isn't open: Blue Eel's consent rules name no way to consent to it yet";

/// What a name or label Blue Eel doesn't keep answers.
pub const BAD_NAME: &str = "use a short name with no @, such as \"Ana, school therapist\"; Blue Eel doesn't keep emails there";

/// The relation an expert holds (`../authz/schema.zed`).
const DOMAIN_EXPERT: &str = "domain_expert";

/// One signed-in adult's request to [`wire::GRANTS_PATH`].
#[derive(Debug, Clone, Copy)]
pub struct Request<'a> {
    /// Their Auth0 `sub`.
    pub sub: &'a str,
    /// Their verified email, `None` when the token carried none.
    pub email: Option<&'a str>,
    /// Upper case.
    pub method: &'a str,
    pub body: &'a str,
    /// Seconds since the Unix epoch.
    pub now: u64,
    /// 32 random bytes from the Worker's `crypto.getRandomValues`.
    pub random: &'a [u8; 32],
}

/// One grant as kept.
#[derive(Debug, Clone, Deserialize)]
pub(crate) struct GrantRow {
    pub(crate) grant_id: String,
    pub(crate) learner_id: String,
    pub(crate) grantee_sub: String,
    pub(crate) label: Option<String>,
    pub(crate) email: String,
    pub(crate) kind: String,
    pub(crate) scopes: String,
    pub(crate) approved_at: i64,
    pub(crate) expires_at: i64,
}

impl GrantRow {
    /// What a guardian is told the grantee is called.
    pub(crate) fn called(&self) -> &str {
        called(self.label.as_deref(), &self.email)
    }
}

/// A label, or for someone who has none yet, the email Blue Eel still
/// keeps (`sparkhill/issues/blue-eel-emails-2-stop.md`).
pub(crate) fn called<'a>(label: Option<&'a str>, email: &'a str) -> &'a str {
    label.filter(|l| !l.is_empty()).unwrap_or(email)
}

/// One request or link as kept.
#[derive(Debug, Clone, Deserialize)]
pub(crate) struct RequestRow {
    pub(crate) request_id: String,
    pub(crate) learner_id: String,
    pub(crate) grantee_sub: String,
    pub(crate) name: Option<String>,
    pub(crate) email: String,
    pub(crate) kind: String,
    pub(crate) scopes: String,
    pub(crate) asked_by: String,
    pub(crate) made_at: i64,
    pub(crate) expires_at: i64,
}

#[derive(Debug, Deserialize)]
struct LearnerRow {
    learner_id: String,
    nickname: String,
    avatar: String,
    paused: i64,
}

/// What an action writes and what the page shows once, or why it was
/// refused.
pub(crate) type Outcome = Result<(Vec<Write>, Once), ApiResponse>;

/// What the page shows only in answer to the action that made it.
#[derive(Debug, Default)]
pub(crate) struct Once {
    pub(crate) code: Option<GrantCode>,
    pub(crate) opened: Option<Held>,
    pub(crate) practice: Option<crate::progress::Practice>,
    pub(crate) signs_in_with: Option<SignsInWith>,
}

/// A grant's ID: the SHA-256 of its learner and grantee, so each pair has
/// one row and the ID names neither.
#[must_use]
pub fn grant_id(learner: &str, grantee: &str) -> String {
    crate::guardians::check::hash(&format!("grant {learner} {grantee}"))
}

const GRANT_COLUMNS: [&str; 10] = [
    "grant_id",
    "learner_id",
    "grantee_sub",
    "label",
    "email",
    "kind",
    "scopes",
    "approved_by",
    "approved_at",
    "expires_at",
];

const REQUEST_COLUMNS: [&str; 10] = [
    "request_id",
    "learner_id",
    "grantee_sub",
    "name",
    "email",
    "kind",
    "scopes",
    "asked_by",
    "made_at",
    "expires_at",
];

fn kind_of(kept: &str) -> Kind {
    check::kind(kept).unwrap_or(Kind::Expert)
}

/// The grant `id`, live at `now`.
pub(crate) async fn live_grant<D: Db>(
    db: &D,
    id: &str,
    now: u64,
) -> Result<Option<GrantRow>, ApiResponse> {
    let rows: Vec<GrantRow> = db
        .all(
            &Select::all(&GRANTS)
                .columns(&GRANT_COLUMNS)
                .filter("grant_id", Op::Eq, id)
                .filter("expires_at", Op::Gt, at(now))
                .limit(1),
        )
        .await
        .map_err(|_| unreadable())?;
    Ok(rows.into_iter().next())
}

/// The request `id` that came `via`, still waiting at `now`.
pub(crate) async fn live_request<D: Db>(
    db: &D,
    id: &str,
    via: &str,
    now: u64,
) -> Result<Option<RequestRow>, ApiResponse> {
    let rows: Vec<RequestRow> = db
        .all(
            &Select::all(&REQUESTS)
                .columns(&REQUEST_COLUMNS)
                .filter("request_id", Op::Eq, id)
                .filter("via", Op::Eq, via)
                .filter("expires_at", Op::Gt, at(now))
                .limit(1),
        )
        .await
        .map_err(|_| unreadable())?;
    Ok(rows.into_iter().next())
}

/// How many wrong codes `sub` typed in the last hour, if they may try
/// another: the signed-in limit second guardians' invites have (threat
/// SPK-T11), five wrong codes an hour, then a 429.
pub(crate) async fn may_try<D: Db>(db: &D, sub: &str, now: u64) -> Result<usize, ApiResponse> {
    let wrong = wrong_codes(db, sub, now).await?;
    if wrong >= WRONG_CODES {
        return Err(ApiResponse::error(429, TOO_MANY_WRONG));
    }
    Ok(wrong)
}

/// The refusal of a code that opens nothing, counted after `wrong` others.
pub(crate) async fn wrong_code<D: Db>(db: &D, sub: &str, wrong: usize, now: u64) -> ApiResponse {
    let try_number = (wrong + 1).to_string();
    match db
        .write(&[history("", sub, WRONG_EVENT, &try_number, now)])
        .await
    {
        Ok(()) => ApiResponse::error(404, WRONG_CODE),
        Err(error) => not_saved(&error),
    }
}

/// The link `typed` opens, made `via` (`follow` or `share`), within
/// [`may_try`]'s limit.
pub(crate) async fn link<D: Db>(
    db: &D,
    sub: &str,
    typed: &str,
    via: &str,
    now: u64,
) -> Result<RequestRow, ApiResponse> {
    let wrong = may_try(db, sub, now).await?;
    let found = match crate::guardians::check::typed_code(typed) {
        Some(code) => live_request(db, &crate::guardians::check::hash(&code), via, now).await?,
        None => None,
    };
    match found {
        Some(found) => Ok(found),
        None => Err(wrong_code(db, sub, wrong, now).await),
    }
}

/// A new link's request row and the code to show once.
pub(crate) fn new_link(
    req: Request<'_>,
    via: &str,
    row: RequestFields<'_>,
) -> Result<(Write, String, GrantCode), ApiResponse> {
    let code = crate::guardians::check::make_code(&req.random[16..]);
    let id = crate::guardians::check::hash(&code);
    let expires_at = req.now + wire::REQUEST_SECONDS;
    let kind = if via == "share" {
        crate::guardians::wire::InvitationKind::ShareLearner
    } else {
        crate::guardians::wire::InvitationKind::FollowLearner
    };
    let write = request_row(&id, via, row, req.sub, req.now)?;
    Ok((
        write,
        id,
        GrantCode {
            kind,
            code,
            expires_at,
        },
    ))
}

/// The fields of a request row that differ by how it came.
#[derive(Debug, Clone, Copy)]
pub(crate) struct RequestFields<'a> {
    pub(crate) learner: &'a str,
    pub(crate) grantee: &'a str,
    /// The name the grantee gave, or the label a guardian did.
    pub(crate) name: Option<&'a str>,
    pub(crate) email: &'a str,
    pub(crate) kind: Kind,
    pub(crate) scopes: &'a [Scope],
}

/// Opens the request `id`, for [`wire::REQUEST_SECONDS`].
pub(crate) fn request_row(
    id: &str,
    via: &str,
    row: RequestFields<'_>,
    asked_by: &str,
    now: u64,
) -> Result<Write, ApiResponse> {
    let request = Insert::row(&REQUESTS)
        .value("request_id", id)
        .value("via", via)
        .value("learner_id", row.learner)
        .value("grantee_sub", row.grantee)
        .value("name", row.name)
        .value("email", row.email)
        .value("kind", check::kind_name(row.kind))
        .value("scopes", check::kept(row.scopes))
        .value("asked_by", asked_by)
        .value("made_at", at(now));
    let ends_at = now + wire::REQUEST_SECONDS;
    requests::open(request, now * 1000, ends_at * 1000).map_err(|e| not_saved(&e))
}

/// `typed` as the name or label to keep, or `None` for an empty one.
pub(crate) fn name(typed: &str) -> Result<Option<String>, ApiResponse> {
    auth_sdk_authz::access::name(typed).map_err(|_| ApiResponse::error(400, BAD_NAME))
}

/// A grant approved (or approved again) at `now`, with its history row,
/// whose detail is `detail`.
pub(crate) fn approve(
    row: RequestFields<'_>,
    approved_by: &str,
    actor: &str,
    event_name: &str,
    detail: &str,
    now: u64,
) -> Vec<Write> {
    let id = grant_id(row.learner, row.grantee);
    let notice = Notice::committed().map_or(0, |n| n.version);
    vec![
        Insert::row(&GRANTS)
            .value("grant_id", id.as_str())
            .value("learner_id", row.learner)
            .value("grantee_sub", row.grantee)
            .value("label", row.name)
            .value("email", row.email)
            .value("kind", check::kind_name(row.kind))
            .value("scopes", check::kept(row.scopes))
            .value("approved_by", approved_by)
            .value("approved_at", at(now))
            .value("expires_at", at(check::term(row.kind, now)))
            .value("notice", i64::from(notice))
            .or_update(&[
                "label",
                "email",
                "kind",
                "scopes",
                "approved_by",
                "approved_at",
                "expires_at",
                "notice",
            ])
            .into(),
        history(row.learner, actor, event_name, detail, now),
    ]
}

/// `learner`'s grants live at `now`, newest first.
async fn grants_on<D: Db>(db: &D, learner: &str, now: u64) -> Result<Vec<GrantRow>, ApiResponse> {
    db.all(
        &Select::all(&GRANTS)
            .columns(&GRANT_COLUMNS)
            .filter("learner_id", Op::Eq, learner)
            .filter("expires_at", Op::Gt, at(now))
            .order_by("approved_at", Order::Desc)
            .limit(50),
    )
    .await
    .map_err(|_| unreadable())
}

/// Each of `learners` that is still there, by ID: a query for each lot of
/// them, not one a learner.
async fn learner_rows<D: Db>(
    db: &D,
    learners: &[&str],
) -> Result<HashMap<String, LearnerRow>, ApiResponse> {
    let rows: Vec<LearnerRow> = db
        .all_of(
            &Select::all(&LEARNERS).columns(&["learner_id", "nickname", "avatar", "paused"]),
            "learner_id",
            learners,
        )
        .await
        .map_err(|_| unreadable())?;
    Ok(rows
        .into_iter()
        .map(|row| (row.learner_id.clone(), row))
        .collect())
}

/// What a grantee sees of the grant `row` on `learner`.
fn held_grant(row: &GrantRow, learner: &LearnerRow) -> Held {
    Held {
        id: row.grant_id.clone(),
        learner: row.learner_id.clone(),
        nickname: learner.nickname.clone(),
        avatar: learner.avatar.clone(),
        kind: kind_of(&row.kind),
        scopes: check::read(&row.scopes),
        expires_at: seconds(row.expires_at),
        paused: learner.paused != 0,
        waiting_for_form: false,
    }
}

/// What a grantee sees of the wait `row` for a signed form on `learner`.
fn held_wait(row: &RequestRow, learner: &LearnerRow) -> Held {
    Held {
        id: row.request_id.clone(),
        learner: row.learner_id.clone(),
        nickname: learner.nickname.clone(),
        avatar: learner.avatar.clone(),
        kind: kind_of(&row.kind),
        scopes: check::read(&row.scopes),
        expires_at: seconds(row.expires_at),
        paused: learner.paused != 0,
        waiting_for_form: true,
    }
}

/// What a grantee sees of the grant `row`, unless its learner is gone.
pub(crate) async fn held<D: Db>(db: &D, row: &GrantRow) -> Result<Option<Held>, ApiResponse> {
    let learners = learner_rows(db, &[&row.learner_id]).await?;
    Ok(learners
        .get(&row.learner_id)
        .map(|learner| held_grant(row, learner)))
}

/// The grants on `learner` waiting for their signed form at `now`, oldest
/// first.
async fn waits_on<D: Db>(db: &D, learner: &str, now: u64) -> Result<Vec<RequestRow>, ApiResponse> {
    db.all(
        &Select::all(&REQUESTS)
            .columns(&REQUEST_COLUMNS)
            .filter("learner_id", Op::Eq, learner)
            .filter("via", Op::Eq, forms::VIA)
            .filter("expires_at", Op::Gt, at(now))
            .order_by("made_at", Order::Asc)
            .limit(50),
    )
    .await
    .map_err(|_| unreadable())
}

/// Everything shared with `sub` at `now`, as they see it: the grants
/// waiting for them to confirm the signed form, oldest first, then the live
/// ones, newest first.
async fn held_by<D: Db>(db: &D, sub: &str, now: u64) -> Result<Vec<Held>, ApiResponse> {
    let waits: Vec<RequestRow> = db
        .all(
            &Select::all(&REQUESTS)
                .columns(&REQUEST_COLUMNS)
                .filter("grantee_sub", Op::Eq, sub)
                .filter("via", Op::Eq, forms::VIA)
                .filter("expires_at", Op::Gt, at(now))
                .order_by("made_at", Order::Asc)
                .limit(200),
        )
        .await
        .map_err(|_| unreadable())?;
    let grants: Vec<GrantRow> = db
        .all(
            &Select::all(&GRANTS)
                .columns(&GRANT_COLUMNS)
                .filter("grantee_sub", Op::Eq, sub)
                .filter("expires_at", Op::Gt, at(now))
                .order_by("approved_at", Order::Desc)
                .limit(200),
        )
        .await
        .map_err(|_| unreadable())?;
    let ids: Vec<&str> = waits
        .iter()
        .map(|w| w.learner_id.as_str())
        .chain(grants.iter().map(|g| g.learner_id.as_str()))
        .collect();
    let learners = learner_rows(db, &ids).await?;
    let waits = waits
        .iter()
        .filter_map(|w| Some(held_wait(w, learners.get(&w.learner_id)?)));
    let grants = grants
        .iter()
        .filter_map(|g| Some(held_grant(g, learners.get(&g.learner_id)?)));
    Ok(waits.chain(grants).collect())
}

/// How many requests wait for the guardian `sub` at `now`, for `/api/me`'s
/// `waiting` (sparkhill decision 0008 item 9): the Share panel's asks on
/// their learners that no guardian has answered and that haven't ended.
///
/// # Errors
///
/// A database error, when the store can't be read.
pub async fn waiting_for<D: Db>(db: &D, sub: &str, now: u64) -> Result<usize, product_db::Error> {
    let mut total = 0;
    for learner in learner_ids(db, sub).await? {
        total += crate::guardians::count(
            db,
            Select::all(&REQUESTS)
                .filter("learner_id", Op::Eq, learner.as_str())
                .filter("via", Op::Eq, "ask")
                .filter("expires_at", Op::Gt, at(now)),
        )
        .await?;
    }
    Ok(total)
}

/// The grants page for `sub` at `now`.
async fn page<D: Db>(db: &D, sub: &str, now: u64, once: Once) -> Result<GrantsPage, ApiResponse> {
    let mut waiting = Vec::new();
    let mut given = Vec::new();
    let mine = learner_ids(db, sub).await.map_err(|_| unreadable())?;
    let ids: Vec<&str> = mine.iter().map(String::as_str).collect();
    let learners = learner_rows(db, &ids).await?;
    for learner in mine {
        let Some(row) = learners.get(&learner) else {
            continue;
        };
        let asks: Vec<RequestRow> = db
            .all(
                &Select::all(&REQUESTS)
                    .columns(&REQUEST_COLUMNS)
                    .filter("learner_id", Op::Eq, learner.as_str())
                    .filter("via", Op::Eq, "ask")
                    .filter("expires_at", Op::Gt, at(now))
                    .order_by("made_at", Order::Asc)
                    .limit(50),
            )
            .await
            .map_err(|_| unreadable())?;
        waiting.extend(asks.into_iter().map(|r| Waiting {
            id: r.request_id,
            learner: learner.clone(),
            nickname: row.nickname.clone(),
            email: r.email,
            kind: kind_of(&r.kind),
            scopes: check::read(&r.scopes),
            expires_at: seconds(r.expires_at),
        }));
        given.extend(
            waits_on(db, &learner, now)
                .await?
                .into_iter()
                .map(|w| Given {
                    id: w.request_id,
                    learner: learner.clone(),
                    nickname: row.nickname.clone(),
                    label: w.name,
                    email: w.email,
                    kind: kind_of(&w.kind),
                    scopes: check::read(&w.scopes),
                    approved_at: seconds(w.made_at),
                    expires_at: seconds(w.expires_at),
                    waiting_for_form: true,
                }),
        );
        given.extend(
            grants_on(db, &learner, now)
                .await?
                .into_iter()
                .map(|g| Given {
                    id: g.grant_id,
                    learner: learner.clone(),
                    nickname: row.nickname.clone(),
                    label: g.label,
                    email: g.email,
                    kind: kind_of(&g.kind),
                    scopes: check::read(&g.scopes),
                    approved_at: seconds(g.approved_at),
                    expires_at: seconds(g.expires_at),
                    waiting_for_form: false,
                }),
        );
    }
    Ok(GrantsPage {
        notice: Notice::committed().map_or(0, |n| n.version),
        waiting,
        given,
        held: held_by(db, sub, now).await?,
        code: once.code,
        opened: once.opened,
        practice: once.practice,
        signs_in_with: once.signs_in_with,
    })
}

/// `GET` or `POST` [`wire::GRANTS_PATH`] for a signed-in adult, while
/// sharing is on. `consent` is `consent.toml`, and `lookup` the account
/// service.
pub async fn handle<S: AccessStore, D: Db, L: Lookup>(
    access: &Access<S>,
    db: &D,
    lookup: &L,
    consent: &Consent,
    req: Request<'_>,
) -> ApiResponse {
    if req.email.is_none() {
        return ApiResponse::error(
            403,
            "sign in with an email your jimhillr account has verified first",
        );
    }
    if req.method == "POST" {
        let Ok(action) = serde_json::from_str::<GrantsAction>(req.body) else {
            return ApiResponse::error(400, "that isn't a sharing action");
        };
        match adult_of(db, req.sub).await {
            Err(_) => return unreadable(),
            Ok(Some(a)) if a.blocked != 0 => {
                return ApiResponse::error(403, crate::guardians::check::NOT_CONFIRMED);
            }
            Ok(_) => {}
        }
        let outcome = match action {
            GrantsAction::Share {
                learner,
                email,
                label,
                scopes,
                notice,
            } => {
                let to = give::To {
                    learner: &learner,
                    email: &email,
                    label: &label,
                };
                give::share(access, db, lookup, consent, req, to, &scopes, notice).await
            }
            GrantsAction::ShareLink {
                learner,
                kind,
                scopes,
                notice,
            } => give::share_link(db, consent, req, &learner, kind, &scopes, notice).await,
            GrantsAction::AcceptFollow {
                code,
                learner,
                label,
                notice,
            } => {
                let link = give::Follow {
                    code: &code,
                    learner: &learner,
                    label: &label,
                };
                give::accept_follow(access, db, consent, req, link, notice).await
            }
            GrantsAction::Ask {
                learner,
                email,
                scopes,
            } => give::ask(access, db, lookup, req, &learner, &email, &scopes).await,
            GrantsAction::Approve {
                request,
                label,
                notice,
            } => give::approve_request(access, db, consent, req, &request, &label, notice).await,
            GrantsAction::SetLabel { grant, label } => {
                give::set_label(db, req, &grant, &label).await
            }
            GrantsAction::ShowEmail { grant } => give::show_email(db, lookup, req, &grant).await,
            GrantsAction::Decline { request } => give::decline(db, req, &request).await,
            GrantsAction::Renew { grant, notice } => {
                give::renew(access, db, consent, req, &grant, notice).await
            }
            GrantsAction::FollowLink { kind, scopes, name } => {
                take::follow_link(access, db, req, kind, &scopes, &name).await
            }
            GrantsAction::AcceptShare { code, name } => {
                take::accept_share(access, db, consent, req, &code, &name).await
            }
            GrantsAction::Open { grant } => take::open(access, db, req, &grant).await,
            GrantsAction::Revoke { grant } => take::revoke(db, req, &grant).await,
            GrantsAction::ConfirmConsent { grant, form } => {
                forms::confirm(access, db, consent, req, &grant, &form).await
            }
        };
        let (writes, once) = match outcome {
            Ok(done) => done,
            Err(refusal) => return refusal,
        };
        if let Err(error) = db.write(&writes).await {
            return not_saved(&error);
        }
        return answer_page(db, req.sub, req.now, once).await;
    }
    answer_page(db, req.sub, req.now, Once::default()).await
}

async fn answer_page<D: Db>(db: &D, sub: &str, now: u64, once: Once) -> ApiResponse {
    match page(db, sub, now, once).await {
        Ok(page) => ApiResponse::json(200, &serde_json::json!(page)),
        Err(refusal) => refusal,
    }
}

#[cfg(test)]
mod tests;
