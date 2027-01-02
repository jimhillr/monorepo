//! Grants on the guardian's Data page, in the delete batch and after the
//! admin removes an expert (decision 0006 items 5 and 7).

use super::tables::FORMS;
use super::{
    DataGrant, Db, Delete, GRANT_COLUMNS, GRANTS, GrantRow, Op, Order, REQUESTS, Select, Write,
    check, event, forms, history, practice, seconds, unreadable,
};
use crate::api::ApiResponse;
use crate::guardians::wire::DataForm;

/// Every grant on `learner`, for their Data page and export, expired ones
/// too until the daily sweep
/// (`crate::retention`) deletes them.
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
            label: g.label,
            email: String::new(),
            approved_at: seconds(g.approved_at),
        })
        .collect())
}

/// Every signed consent form kept for `learner`, for their Data page and
/// export: what it is and when it was confirmed, never the form.
///
/// # Errors
///
/// A 503 when unreadable.
pub async fn forms_for_data<D: Db>(db: &D, learner: &str) -> Result<Vec<DataForm>, ApiResponse> {
    Ok(forms::kept_for(db, learner)
        .await?
        .into_iter()
        .map(|f| DataForm {
            grant: f.form_id,
            method: f.method,
            confirmed_at: seconds(f.confirmed_at),
            content_type: f.content_type,
            bytes: u64::try_from(f.bytes).unwrap_or(0),
            sha256: f.sha256,
            wording: u32::try_from(f.wording).unwrap_or(0),
        })
        .collect())
}

/// Every grant, request and signed form on `learner`, and the practice
/// their grants kept, for the delete batch.
#[must_use]
pub fn delete_for_learner(learner: &str) -> Vec<Write> {
    let mut writes = vec![
        Delete::rows(&GRANTS)
            .filter("learner_id", Op::Eq, learner)
            .into(),
        Delete::rows(&REQUESTS)
            .filter("learner_id", Op::Eq, learner)
            .into(),
        Delete::rows(&FORMS)
            .filter("learner_id", Op::Eq, learner)
            .into(),
    ];
    writes.extend(practice::delete_where(&[("learner_id", learner)]));
    writes
}

/// The grants `guardian` approved, with their signed forms and the
/// practice they kept, and the requests, links and waits they made for
/// `learner`, when they leave a learner who stays with another guardian.
#[must_use]
pub fn delete_left(learner: &str, guardian: &str) -> Vec<Write> {
    let mut writes = vec![
        Delete::rows(&GRANTS)
            .filter("learner_id", Op::Eq, learner)
            .filter("approved_by", Op::Eq, guardian)
            .into(),
        Delete::rows(&REQUESTS)
            .filter("learner_id", Op::Eq, learner)
            .filter("asked_by", Op::Eq, guardian)
            .into(),
        Delete::rows(&FORMS)
            .filter("learner_id", Op::Eq, learner)
            .filter("guardian_sub", Op::Eq, guardian)
            .into(),
    ];
    writes.extend(practice::delete_where(&[
        ("learner_id", learner),
        ("guardian_sub", guardian),
    ]));
    writes
}

/// The grants `sub` holds with their signed forms and the practice they
/// kept, and the requests, links and waits naming them or made by them,
/// when their account is deleted.
#[must_use]
pub fn delete_held(sub: &str) -> Vec<Write> {
    let mut writes = vec![
        Delete::rows(&GRANTS)
            .filter("grantee_sub", Op::Eq, sub)
            .into(),
        Delete::rows(&REQUESTS)
            .filter("grantee_sub", Op::Eq, sub)
            .into(),
        Delete::rows(&REQUESTS)
            .filter("asked_by", Op::Eq, sub)
            .into(),
        Delete::rows(&FORMS)
            .filter("grantee_sub", Op::Eq, sub)
            .into(),
    ];
    writes.extend(practice::delete_where(&[("grantee_sub", sub)]));
    writes
}

/// After the admin removed `expert` on the Experts page: every grant they
/// hold ends in one batch, with a history row per learner by Blue Eel
/// (decision 0006 item 5). Their access already stopped, because an
/// expert receives and opens a grant only while they may `tune`; this
/// takes the rows away too. Best effort: what is left still answers
/// nothing, and the daily sweep (`crate::retention`)
/// deletes it.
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
    let mut writes: Vec<Write> = Vec::new();
    for g in &rows {
        writes.push(history(&g.learner_id, "", event::REVOKED, &g.grant_id, now));
        writes.push(
            Delete::rows(&FORMS)
                .filter("form_id", Op::Eq, g.grant_id.as_str())
                .into(),
        );
        writes.extend(practice::delete_grant(&g.grant_id));
    }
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
