//! An expert's or educator's side of grants: make a follow link, accept
//! a guardian's share link, open a learner shared with them, and end a
//! grant. Revoking is the guardian's too.

use auth_sdk_authz::access::{Access, AccessStore};
use product_db::{Delete, Op, Write};

use super::forms::{self, wait_for_form};
use super::practice;
use super::tables::{FORMS, GRANTS, REQUESTS};
use super::wire::{Kind, Scope};
use super::{
    NOT_SHARED, Once, Outcome, Request, RequestFields, check, event, held, link, live_grant,
    live_request, may_ask, may_receive, may_take, name, new_link, room_for,
};
use crate::api::ApiResponse;
use crate::feedback::store::FeedbackDb as Db;
use crate::guardians::consent::Consent;
use crate::guardians::{history, must_guard, unreadable};
use crate::retention::mail::{About, Notice, queue_for_guardians};

/// An expert or educator makes a follow link asking for `scopes`, to hand
/// to one family, who approves it for one learner within 14 days. The
/// guardian sees their email and `typed`, the name to call them by, once
/// they approve.
pub(crate) async fn follow_link<S: AccessStore, D: Db>(
    access: &Access<S>,
    db: &D,
    req: Request<'_>,
    kind: Kind,
    scopes: &[Scope],
    typed: &str,
) -> Outcome {
    may_take(access, db, req.sub, kind).await?;
    let name = name(typed)?;
    let scopes = check::scopes(kind, scopes).map_err(|w| ApiResponse::error(400, w))?;
    let email = req.email.unwrap_or_default().trim().to_lowercase();
    let row = RequestFields {
        learner: "",
        grantee: req.sub,
        name: name.as_deref(),
        email: &email,
        kind,
        scopes: &scopes,
    };
    let (write, id, code) = new_link(req, "follow", row)?;
    Ok((
        vec![write, history("", req.sub, event::LINK_MADE, &id, req.now)],
        Once {
            code: Some(code),
            ..Once::default()
        },
    ))
}

/// The expert or educator accepts a guardian's share link. The guardian
/// who made it must still look after the learner, and the consent must
/// still allow it. The link works once, and the grant then waits for the
/// signed consent form ([`forms::confirm`]). The guardian sees their email
/// and `typed`, the name to call them by.
pub(crate) async fn accept_share<S: AccessStore, D: Db>(
    access: &Access<S>,
    db: &D,
    consent: &Consent,
    req: Request<'_>,
    code: &str,
    typed: &str,
) -> Outcome {
    let name = name(typed)?;
    let shared = link(db, req.sub, code, "share", req.now).await?;
    let kind = check::kind(&shared.kind).ok_or_else(unreadable)?;
    may_take(access, db, req.sub, kind).await?;
    let learner = shared.learner_id.as_str();
    must_guard(db, &shared.asked_by, learner)
        .await
        .map_err(|_| ApiResponse::error(404, crate::guardians::WRONG_CODE))?;
    may_ask(consent)?;
    room_for(db, learner, req.sub, req.now).await?;
    let email = req.email.unwrap_or_default().trim().to_lowercase();
    let scopes = check::read(&shared.scopes);
    let row = RequestFields {
        learner,
        grantee: req.sub,
        name: name.as_deref(),
        email: &email,
        kind,
        scopes: &scopes,
    };
    let mut writes = wait_for_form(row, &shared.asked_by, req.sub, event::ACCEPTED, req.now)?;
    writes.push(
        Delete::rows(&REQUESTS)
            .filter("request_id", Op::Eq, shared.request_id.as_str())
            .into(),
    );
    Ok((writes, Once::default()))
}

/// The grantee opens the learner the grant `id` shares, while it is live
/// and they may still receive it. Each open is a row in the learner's
/// history (decision 0006 item 9).
pub(crate) async fn open<S: AccessStore, D: Db>(
    access: &Access<S>,
    db: &D,
    req: Request<'_>,
    id: &str,
) -> Outcome {
    let grant = live_grant(db, id, req.now)
        .await?
        .filter(|g| g.grantee_sub == req.sub)
        .ok_or_else(|| ApiResponse::error(404, NOT_SHARED))?;
    let kind = check::kind(&grant.kind).ok_or_else(unreadable)?;
    may_receive(access, db, req.sub, kind)
        .await
        .map_err(|_| ApiResponse::error(404, NOT_SHARED))?;
    let shown = held(db, &grant)
        .await?
        .ok_or_else(|| ApiResponse::error(404, NOT_SHARED))?;
    let practice = practice::for_grant(db, id, &shown.scopes).await?;
    Ok((
        vec![history(
            &grant.learner_id,
            req.sub,
            event::OPENED,
            id,
            req.now,
        )],
        Once {
            opened: Some(shown),
            practice: Some(practice),
            ..Once::default()
        },
    ))
}

/// A guardian of the learner, or the grantee, ends the grant `id` at
/// once, with its signed form and the practice it kept, or a grant still
/// waiting for its form.
pub(crate) async fn revoke<D: Db>(db: &D, req: Request<'_>, id: &str) -> Outcome {
    let live = live_grant(db, id, req.now).await?;
    let (learner, grantee) = match &live {
        Some(grant) => (grant.learner_id.clone(), grant.grantee_sub.clone()),
        None => live_request(db, id, forms::VIA, req.now)
            .await?
            .map(|w| (w.learner_id, w.grantee_sub))
            .ok_or_else(|| ApiResponse::error(404, NOT_SHARED))?,
    };
    if grantee != req.sub {
        must_guard(db, req.sub, &learner)
            .await
            .map_err(|_| ApiResponse::error(404, NOT_SHARED))?;
    }
    // A live share's end is told to each guardian but the one who ended
    // it (decision 0006 item 8); a wait for a form never started one.
    let mut told = Vec::new();
    if let Some(grant) = &live {
        let about = About {
            notice: Notice::Ended,
            learner: &learner,
            who: grant.called(),
            until: 0,
        };
        told = queue_for_guardians(db, req.sub, about, req.now)
            .await
            .map_err(|_| unreadable())?;
    }
    let mut writes: Vec<Write> = vec![
        Delete::rows(&GRANTS).filter("grant_id", Op::Eq, id).into(),
        Delete::rows(&FORMS).filter("form_id", Op::Eq, id).into(),
        Delete::rows(&REQUESTS)
            .filter("request_id", Op::Eq, id)
            .filter("via", Op::Eq, forms::VIA)
            .into(),
    ];
    writes.extend(practice::delete_grant(id));
    writes.push(history(&learner, req.sub, event::REVOKED, id, req.now));
    writes.extend(told);
    Ok((writes, Once::default()))
}
