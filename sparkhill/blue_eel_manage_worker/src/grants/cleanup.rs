//! Grants on the guardian's Data page, in the delete batch and after the
//! admin removes an expert (decision 0006 items 5 and 7).

use super::{
    DataGrant, Db, Delete, GRANT_COLUMNS, GRANTS, GrantRow, Op, Order, REQUESTS, Select, Write,
    check, event, history, seconds, unreadable,
};
use crate::api::ApiResponse;

/// Every grant on `learner`, for their Data page and export, expired ones
/// too until rights phase 4's cron deletes them.
///
/// # Errors
///
/// A 503 when unreadable.
pub async fn for_data<D: Db>(db: &D, learner: &str) -> Result<Vec<DataGrant>, ApiResponse> {
    let rows: Vec<GrantRow> = db
        .all(
            &Select::all(&GRANTS)
                .columns(&GRANT_COLUMNS)
                .filter("learner_id", Op::Eq, learner)
                .order_by("approved_at", Order::Asc)
                .limit(50),
        )
        .await
        .map_err(|_| unreadable())?;
    Ok(rows
        .into_iter()
        .map(|g| DataGrant {
            kind: g.kind,
            scopes: check::read(&g.scopes)
                .into_iter()
                .map(|s| check::kept(&[s]))
                .collect(),
            expires_at: seconds(g.expires_at),
            id: g.grant_id,
            email: g.email,
            approved_at: seconds(g.approved_at),
        })
        .collect())
}

/// Every grant and request on `learner`, for the delete batch. Nothing
/// else is kept only for a grant yet: practice kept on the server joins
/// here when it is built.
#[must_use]
pub fn delete_for_learner(learner: &str) -> Vec<Write> {
    vec![
        Delete::rows(&GRANTS)
            .filter("learner_id", Op::Eq, learner)
            .into(),
        Delete::rows(&REQUESTS)
            .filter("learner_id", Op::Eq, learner)
            .into(),
    ]
}

/// The grants `guardian` approved and the requests and links they made
/// for `learner`, when they leave a learner who stays with another
/// guardian.
#[must_use]
pub fn delete_left(learner: &str, guardian: &str) -> Vec<Write> {
    vec![
        Delete::rows(&GRANTS)
            .filter("learner_id", Op::Eq, learner)
            .filter("approved_by", Op::Eq, guardian)
            .into(),
        Delete::rows(&REQUESTS)
            .filter("learner_id", Op::Eq, learner)
            .filter("asked_by", Op::Eq, guardian)
            .into(),
    ]
}

/// The grants `sub` holds and the requests and links naming them or made
/// by them, when their account is deleted.
#[must_use]
pub fn delete_held(sub: &str) -> Vec<Write> {
    vec![
        Delete::rows(&GRANTS)
            .filter("grantee_sub", Op::Eq, sub)
            .into(),
        Delete::rows(&REQUESTS)
            .filter("grantee_sub", Op::Eq, sub)
            .into(),
        Delete::rows(&REQUESTS)
            .filter("asked_by", Op::Eq, sub)
            .into(),
    ]
}

/// After the admin removed `expert` on the Experts page: every grant they
/// hold ends in one batch, with a history row per learner by Blue Eel
/// (decision 0006 item 5). Their access already stopped, because an
/// expert receives and opens a grant only while they may `tune`; this
/// takes the rows away too. Best effort: what is left still answers
/// nothing, and rights phase 4's cron deletes it.
pub async fn end_for_removed<D: Db>(db: &D, expert: &str, now: u64) {
    let Ok(rows) = db
        .all::<GrantRow>(
            &Select::all(&GRANTS)
                .columns(&GRANT_COLUMNS)
                .filter("grantee_sub", Op::Eq, expert)
                .filter("kind", Op::Eq, "expert")
                .limit(200),
        )
        .await
    else {
        return;
    };
    let mut writes: Vec<Write> = rows
        .iter()
        .map(|g| history(&g.learner_id, "", event::REVOKED, &g.grant_id, now))
        .collect();
    writes.push(
        Delete::rows(&GRANTS)
            .filter("grantee_sub", Op::Eq, expert)
            .filter("kind", Op::Eq, "expert")
            .into(),
    );
    writes.push(
        Delete::rows(&REQUESTS)
            .filter("grantee_sub", Op::Eq, expert)
            .filter("kind", Op::Eq, "expert")
            .into(),
    );
    let _ = db.write(&writes).await;
}
