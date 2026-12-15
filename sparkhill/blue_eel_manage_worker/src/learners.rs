//! Learners who share with an expert (sparkhill decision 0005). Blue
//! Eel's learners have no account, so a learner is the random key Blue
//! Eel makes on their device the first time an adult shares; the Worker
//! keeps only its SHA-256 ([`check::learner_id`]).
//!
//! Nothing is shared by default. An adult on the learner's device types
//! an expert's email, ticks that they are the learner's parent, guardian
//! or teacher and agree to the plain list of what is shared, and taps
//! Share. The email must be one an appointed domain expert signs in with
//! (verified by Auth0); the grant stores that expert's `sub`, so a later
//! change of email doesn't move it to someone else. From then on Blue Eel
//! sends each finished tracing: the Worker counts tries and passes per
//! letter or word and keeps the newest [`wire::KEEP_PER_EXPRESSION`]
//! drawings of each. The expert sees them on the Learners page, by code,
//! never by name, and only while they are still appointed and the grant
//! stands.
//!
//! Removing an expert ends their access at once, and an expert can hide a
//! learner from their own list. When the last grant goes that way, or the
//! adult taps "Stop sharing", the learner's counts and drawings are
//! deleted. Every grant, removal, hide and stop is in an append-only
//! history. [`limit`] holds back floods of Blue Eel's calls.

pub mod check;
pub mod limit;
pub mod tables;
pub mod wire;

use auth_sdk_authz::access::{Access, AccessStore};
use product_db::{Delete, Insert, Op, Order, Select, Write};
use serde::Deserialize;

use crate::api::ApiResponse;
use crate::feedback::check::id as row_id;
use crate::feedback::store::FeedbackDb as Db;
use tables::{GRANTS, HISTORY, LETTERS, TRACINGS};
use wire::{
    GrantAction, KEEP_PER_EXPRESSION, Learner, LearnersAction, LearnersPage, LetterProgress,
    MAX_EXPERTS, MAX_LEARNERS, Recording, Shared, SharedTracing, SharedWith, Tracing, TracingsPage,
};

/// What every refusal to read says.
const UNREADABLE: &str = "sharing could not be read; try again in a minute";

/// The relation an expert must hold to receive a grant.
const DOMAIN_EXPERT: &str = "domain_expert";

#[derive(Debug, Deserialize)]
struct GrantRow {
    expert_sub: String,
    email: String,
    granted_at: i64,
}

#[derive(Debug, Deserialize)]
struct LearnerGrantRow {
    learner_id: String,
    granted_at: i64,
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
struct TracingRow {
    id: String,
    expression: String,
    at: i64,
    passed: i64,
    technique: String,
    lettering: String,
    recording: String,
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

/// The learner's grants, newest first.
async fn grants_of<D: Db>(db: &D, learner: &str) -> Result<Vec<GrantRow>, product_db::Error> {
    db.all(
        &Select::all(&GRANTS)
            .columns(&["expert_sub", "email", "granted_at"])
            .filter("learner_id", Op::Eq, learner)
            .order_by("granted_at", Order::Desc)
            .limit(u32::try_from(MAX_EXPERTS).unwrap_or(5) + 1),
    )
    .await
}

fn shared(learner: &str, grants: Vec<GrantRow>) -> ApiResponse {
    let page = Shared {
        code: check::code(learner),
        experts: grants
            .into_iter()
            .map(|g| SharedWith {
                email: g.email,
                granted_at: seconds(g.granted_at),
            })
            .collect(),
    };
    ApiResponse::json(200, &serde_json::json!(page))
}

fn history(learner: &str, expert_sub: &str, change: &str, now: u64) -> Write {
    Insert::row(&HISTORY)
        .value(
            "id",
            row_id(&[
                "learner-grant",
                learner,
                expert_sub,
                change,
                &now.to_string(),
            ]),
        )
        .value("at", at(now))
        .value("learner_id", learner)
        .value("expert_sub", expert_sub)
        .value("change", change)
        .into()
}

/// Deletes everything the learner shared: their counts and drawings.
fn delete_shared(learner: &str) -> [Write; 2] {
    [
        Delete::rows(&LETTERS)
            .filter("learner_id", Op::Eq, learner)
            .into(),
        Delete::rows(&TRACINGS)
            .filter("learner_id", Op::Eq, learner)
            .into(),
    ]
}

/// `GET` or `POST` [`wire::GRANTS_PATH`] for the learner `learner` (the
/// hash of their key, already checked).
pub async fn grants<D: Db, S: AccessStore>(
    db: &D,
    access: &Access<S>,
    learner: &str,
    method: &str,
    body: &str,
    now: u64,
) -> ApiResponse {
    let Ok(current) = grants_of(db, learner).await else {
        return unreadable();
    };
    if method != "POST" {
        return shared(learner, current);
    }
    let Ok(action) = serde_json::from_str::<GrantAction>(body) else {
        return ApiResponse::error(400, "that isn't a sharing action");
    };
    let writes = match action {
        GrantAction::Grant { email, agreed } => {
            if !agreed {
                return ApiResponse::error(
                    400,
                    "tick the box to say you look after this learner and agree to what is shared",
                );
            }
            let email = match check::email(&email) {
                Ok(email) => email,
                Err(words) => return ApiResponse::error(400, words),
            };
            if current.iter().any(|g| g.email == email) {
                return shared(learner, current);
            }
            if current.len() >= MAX_EXPERTS {
                return ApiResponse::error(400, "a learner can share with up to 5 experts");
            }
            let Ok(appointed) = access.store().appointments().await else {
                return unreadable();
            };
            let Some(expert) = appointed
                .into_iter()
                .find(|a| a.relation == DOMAIN_EXPERT && a.email.trim().to_lowercase() == email)
            else {
                return ApiResponse::error(
                    404,
                    "that email isn't one of Blue Eel's domain experts; check it with the expert",
                );
            };
            vec![
                Insert::row(&GRANTS)
                    .value("learner_id", learner)
                    .value("expert_sub", expert.sub.as_str())
                    .value("email", email)
                    .value("granted_at", at(now))
                    .into(),
                history(learner, &expert.sub, "granted", now),
            ]
        }
        GrantAction::Revoke { email } => {
            let email = email.trim().to_lowercase();
            let Some(gone) = current.iter().find(|g| g.email == email) else {
                return shared(learner, current);
            };
            let mut writes: Vec<Write> = vec![
                Delete::rows(&GRANTS)
                    .filter("learner_id", Op::Eq, learner)
                    .filter("expert_sub", Op::Eq, gone.expert_sub.as_str())
                    .into(),
                history(learner, &gone.expert_sub, "revoked", now),
            ];
            if current.len() == 1 {
                writes.extend(delete_shared(learner));
            }
            writes
        }
        GrantAction::Stop => {
            let mut writes: Vec<Write> = vec![
                Delete::rows(&GRANTS)
                    .filter("learner_id", Op::Eq, learner)
                    .into(),
                history(learner, "", "stopped", now),
            ];
            writes.extend(delete_shared(learner));
            writes
        }
    };
    if let Err(error) = db.write(&writes).await {
        return not_saved(&error);
    }
    match grants_of(db, learner).await {
        Ok(after) => shared(learner, after),
        Err(_) => unreadable(),
    }
}

/// `POST` [`wire::TRACINGS_PATH`]: one finished tracing from `learner`,
/// kept only while they share with someone. A 403 tells Blue Eel to stop
/// sending.
pub async fn tracing<D: Db>(db: &D, learner: &str, body: &str, now: u64) -> ApiResponse {
    let Ok(tracing) = serde_json::from_str::<Tracing>(body) else {
        return ApiResponse::error(400, "that isn't a tracing");
    };
    if let Err(words) = check::tracing(&tracing) {
        return ApiResponse::error(400, words);
    }
    let Ok(current) = grants_of(db, learner).await else {
        return unreadable();
    };
    if current.is_empty() {
        return ApiResponse::error(403, "this learner doesn't share with anyone");
    }
    let Ok(before) = db
        .all::<LetterRow>(
            &Select::all(&LETTERS)
                .filter("learner_id", Op::Eq, learner)
                .filter("expression", Op::Eq, tracing.expression.as_str())
                .limit(1),
        )
        .await
    else {
        return unreadable();
    };
    let Ok(kept) = db
        .all::<TracingRow>(
            &Select::all(&TRACINGS)
                .filter("learner_id", Op::Eq, learner)
                .filter("expression", Op::Eq, tracing.expression.as_str())
                .order_by("at", Order::Desc)
                .limit(50),
        )
        .await
    else {
        return unreadable();
    };
    let (tries, passes) = before.first().map_or((0, 0), |row| (row.tries, row.passes));
    let Ok(recording) = serde_json::to_string(&tracing.recording) else {
        return ApiResponse::error(400, "that isn't a tracing");
    };
    let id = row_id(&[
        "tracing",
        learner,
        &tracing.expression,
        &now.to_string(),
        &recording,
    ]);
    let mut writes: Vec<Write> = vec![
        Insert::row(&LETTERS)
            .value("learner_id", learner)
            .value("expression", tracing.expression.as_str())
            .value("level", tracing.level.as_str())
            .value("tries", tries + 1)
            .value("passes", passes + i64::from(tracing.passed))
            .value("last_at", at(now))
            .or_update(&["level", "tries", "passes", "last_at"])
            .into(),
        Insert::row(&TRACINGS)
            .value("id", id)
            .value("learner_id", learner)
            .value("expression", tracing.expression.as_str())
            .value("at", at(now))
            .value("passed", tracing.passed)
            .value("technique", tracing.technique.as_str())
            .value("lettering", tracing.lettering.as_str())
            .value("recording", recording)
            .into(),
    ];
    // Keep the newest few, counting the one just sent.
    for old in kept.iter().skip(KEEP_PER_EXPRESSION.saturating_sub(1)) {
        writes.push(
            Delete::rows(&TRACINGS)
                .filter("id", Op::Eq, old.id.as_str())
                .into(),
        );
    }
    match db.write(&writes).await {
        Ok(()) => ApiResponse::json(200, &serde_json::json!({ "kept": true })),
        Err(error) => not_saved(&error),
    }
}

/// `GET` or `POST` [`wire::LEARNERS_PATH`] for `expert` (their `sub`),
/// who the caller already checked may `tune`.
pub async fn for_expert<D: Db>(
    db: &D,
    expert: &str,
    method: &str,
    body: &str,
    now: u64,
) -> ApiResponse {
    if method == "POST" {
        return match serde_json::from_str(body) {
            Ok(LearnersAction::Tracings { learner }) => drawings(db, expert, &learner).await,
            Ok(LearnersAction::Hide { learner }) => hide(db, expert, &learner, now).await,
            Err(_) => ApiResponse::error(400, "that isn't a learners action"),
        };
    }
    listed(db, expert).await
}

/// The learners who share with `expert`, newest grant first.
async fn listed<D: Db>(db: &D, expert: &str) -> ApiResponse {
    let Ok(granted) = db
        .all::<LearnerGrantRow>(
            &Select::all(&GRANTS)
                .columns(&["learner_id", "granted_at"])
                .filter("expert_sub", Op::Eq, expert)
                .order_by("granted_at", Order::Desc)
                .limit(MAX_LEARNERS),
        )
        .await
    else {
        return unreadable();
    };
    let mut learners = Vec::with_capacity(granted.len());
    for grant in granted {
        let Ok(rows) = db
            .all::<LetterRow>(
                &Select::all(&LETTERS)
                    .columns(&["expression", "level", "tries", "passes", "last_at"])
                    .filter("learner_id", Op::Eq, grant.learner_id.as_str())
                    .order_by("last_at", Order::Desc)
                    .limit(500),
            )
            .await
        else {
            return unreadable();
        };
        learners.push(Learner {
            code: check::code(&grant.learner_id),
            id: grant.learner_id,
            granted_at: seconds(grant.granted_at),
            letters: rows
                .into_iter()
                .map(|r| LetterProgress {
                    expression: r.expression,
                    level: r.level,
                    tries: seconds(r.tries),
                    passes: seconds(r.passes),
                    last_at: seconds(r.last_at),
                })
                .collect(),
        });
    }
    ApiResponse::json(200, &serde_json::json!(LearnersPage { learners }))
}

/// Whether `learner` shares with `expert`, `None` when that couldn't be
/// read.
async fn shares_with<D: Db>(db: &D, expert: &str, learner: &str) -> Option<bool> {
    let grant = db
        .all::<LearnerGrantRow>(
            &Select::all(&GRANTS)
                .columns(&["learner_id", "granted_at"])
                .filter("learner_id", Op::Eq, learner)
                .filter("expert_sub", Op::Eq, expert)
                .limit(1),
        )
        .await
        .ok()?;
    Some(!grant.is_empty())
}

/// The expert drops `learner` from their own list (threat SPK-T9): an
/// unwanted learner, or one whose grown-up cleared the browser and can no
/// longer tap Remove. It ends this expert's grant only, with a `hidden`
/// row in the history; when it was the learner's last grant, their counts
/// and drawings are deleted, as when the grown-up removes the last
/// expert. Anyone the learner doesn't share with gets the same 404 as a
/// learner who doesn't exist. Answers with the expert's list as it is
/// now.
async fn hide<D: Db>(db: &D, expert: &str, learner: &str, now: u64) -> ApiResponse {
    match shares_with(db, expert, learner).await {
        None => return unreadable(),
        Some(false) => return ApiResponse::error(404, "that learner doesn't share with you"),
        Some(true) => {}
    }
    let Ok(current) = grants_of(db, learner).await else {
        return unreadable();
    };
    let mut writes: Vec<Write> = vec![
        Delete::rows(&GRANTS)
            .filter("learner_id", Op::Eq, learner)
            .filter("expert_sub", Op::Eq, expert)
            .into(),
        history(learner, expert, "hidden", now),
    ];
    if current.iter().all(|g| g.expert_sub == expert) {
        writes.extend(delete_shared(learner));
    }
    if let Err(error) = db.write(&writes).await {
        return not_saved(&error);
    }
    listed(db, expert).await
}

/// One learner's drawings, only if they share with `expert`. Anyone else
/// gets the same 404 as a learner who doesn't exist.
async fn drawings<D: Db>(db: &D, expert: &str, learner: &str) -> ApiResponse {
    match shares_with(db, expert, learner).await {
        None => return unreadable(),
        Some(false) => return ApiResponse::error(404, "that learner doesn't share with you"),
        Some(true) => {}
    }
    let Ok(rows) = db
        .all::<TracingRow>(
            &Select::all(&TRACINGS)
                .filter("learner_id", Op::Eq, learner)
                .order_by("at", Order::Desc)
                .limit(600),
        )
        .await
    else {
        return unreadable();
    };
    let tracings = rows
        .into_iter()
        .filter_map(|r| {
            Some(SharedTracing {
                recording: serde_json::from_str::<Recording>(&r.recording).ok()?,
                expression: r.expression,
                at: seconds(r.at),
                passed: r.passed != 0,
                technique: r.technique,
                lettering: r.lettering,
            })
        })
        .collect();
    ApiResponse::json(
        200,
        &serde_json::json!(TracingsPage {
            learner: learner.to_owned(),
            tracings,
        }),
    )
}

#[cfg(test)]
mod tests;
