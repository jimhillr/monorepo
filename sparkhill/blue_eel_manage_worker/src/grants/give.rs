//! A guardian's side of grants: share, make a share link, approve a
//! follow link, ask from a learner session, approve, decline and renew.
//! Every one checks the caller is one of the learner's guardians first,
//! with the same 404 as a learner who doesn't exist.

use auth_sdk_authz::access::{Access, AccessStore};
use product_db::{Delete, Op, Update};

use super::forms::{has_form, wait_for_form};
use super::wire::{Kind, Scope};
use super::{
    Once, Outcome, Request, RequestFields, can_be_given, check, current_notice, event,
    expert_by_email, grant_id, guardian, link, live_grant, live_request, may_ask, new_link,
    request_row, room_for,
};
use crate::agreements::newest_for;
use crate::api::ApiResponse;
use crate::feedback::check::id as row_id;
use crate::feedback::store::FeedbackDb as Db;
use crate::guardians::consent::Consent;
use crate::guardians::{at, history, must_guard, unreadable};
use crate::retention::mail::{About, Notice, queue_for_guardians};
use crate::sessions;

use super::tables::{GRANTS, REQUESTS};

/// The guardian shares `learner` with the expert who signs in with
/// `email`, approving it as they do: the grant waits for the expert to
/// upload the consent form the guardian signs.
#[allow(clippy::too_many_arguments)]
pub(crate) async fn share<S: AccessStore, D: Db>(
    access: &Access<S>,
    db: &D,
    consent: &Consent,
    req: Request<'_>,
    learner: &str,
    email: &str,
    scopes: &[Scope],
    notice: u32,
) -> Outcome {
    guardian(db, req.sub).await?;
    must_guard(db, req.sub, learner).await?;
    current_notice(notice)?;
    let scopes = check::scopes(Kind::Expert, scopes).map_err(|w| ApiResponse::error(400, w))?;
    let expert = expert_by_email(access, email).await?;
    can_be_given(access, db, &expert, Kind::Expert).await?;
    may_ask(consent)?;
    room_for(db, learner, &expert, req.now).await?;
    let email = email.trim().to_lowercase();
    let row = RequestFields {
        learner,
        grantee: &expert,
        email: &email,
        kind: Kind::Expert,
        scopes: &scopes,
    };
    Ok((
        wait_for_form(row, req.sub, req.sub, event::APPROVED, req.now),
        Once::default(),
    ))
}

/// The guardian makes a share link for `learner`, approved now, that one
/// expert or educator of `kind` accepts within 14 days.
pub(crate) async fn share_link<D: Db>(
    db: &D,
    consent: &Consent,
    req: Request<'_>,
    learner: &str,
    kind: Kind,
    scopes: &[Scope],
    notice: u32,
) -> Outcome {
    guardian(db, req.sub).await?;
    must_guard(db, req.sub, learner).await?;
    current_notice(notice)?;
    let scopes = check::scopes(kind, scopes).map_err(|w| ApiResponse::error(400, w))?;
    may_ask(consent)?;
    let row = RequestFields {
        learner,
        grantee: "",
        email: "",
        kind,
        scopes: &scopes,
    };
    let (write, id, code) = new_link(req, "share", row);
    Ok((
        vec![
            write,
            history(learner, req.sub, event::LINK_MADE, &id, req.now),
        ],
        Once {
            code: Some(code),
            ..Once::default()
        },
    ))
}

/// The guardian approves an expert's or educator's follow link for
/// `learner`. The link works once.
pub(crate) async fn accept_follow<S: AccessStore, D: Db>(
    access: &Access<S>,
    db: &D,
    consent: &Consent,
    req: Request<'_>,
    code: &str,
    learner: &str,
    notice: u32,
) -> Outcome {
    guardian(db, req.sub).await?;
    let asked = link(db, req.sub, code, "follow", req.now).await?;
    must_guard(db, req.sub, learner).await?;
    current_notice(notice)?;
    let kind = check::kind(&asked.kind).ok_or_else(unreadable)?;
    can_be_given(access, db, &asked.grantee_sub, kind).await?;
    may_ask(consent)?;
    room_for(db, learner, &asked.grantee_sub, req.now).await?;
    let scopes = check::read(&asked.scopes);
    let row = RequestFields {
        learner,
        grantee: &asked.grantee_sub,
        email: &asked.email,
        kind,
        scopes: &scopes,
    };
    let mut writes = wait_for_form(row, req.sub, req.sub, event::APPROVED, req.now);
    writes.push(
        Delete::rows(&REQUESTS)
            .filter("request_id", Op::Eq, asked.request_id.as_str())
            .into(),
    );
    Ok((writes, Once::default()))
}

/// Blue Eel's Share panel during the guardian's learner session: a
/// request to share `learner` with the expert who signs in with `email`,
/// which the guardian approves or declines later in guardian mode
/// (decision 0005's tick box, now only a request).
pub(crate) async fn ask<S: AccessStore, D: Db>(
    access: &Access<S>,
    db: &D,
    req: Request<'_>,
    learner: &str,
    email: &str,
    scopes: &[Scope],
) -> Outcome {
    must_guard(db, req.sub, learner).await?;
    newest_for(db, req.sub).await?;
    let live = sessions::live(db, req.sub, learner, req.now)
        .await
        .map_err(|_| unreadable())?;
    if live.is_none() {
        return Err(ApiResponse::error(403, sessions::SESSION_OVER));
    }
    let scopes = check::scopes(Kind::Expert, scopes).map_err(|w| ApiResponse::error(400, w))?;
    let expert = expert_by_email(access, email).await?;
    if live_grant(db, &grant_id(learner, &expert), req.now)
        .await?
        .is_some()
    {
        return Ok((Vec::new(), Once::default()));
    }
    let email = email.trim().to_lowercase();
    let id = row_id(&["ask", learner, &expert, &req.now.to_string()]);
    let row = RequestFields {
        learner,
        grantee: &expert,
        email: &email,
        kind: Kind::Expert,
        scopes: &scopes,
    };
    // Every guardian, the one who asked too, is emailed that it waits
    // (decision 0006 item 8).
    let about = About {
        notice: Notice::Requested,
        learner,
        email: &email,
        until: 0,
    };
    let mut writes = queue_for_guardians(db, "", about, req.now)
        .await
        .map_err(|_| unreadable())?;
    writes.push(request_row(&id, "ask", row, req.sub, req.now));
    writes.push(history(learner, req.sub, event::REQUESTED, &id, req.now));
    Ok((writes, Once::default()))
}

/// The guardian approves the waiting request `id`.
pub(crate) async fn approve_request<S: AccessStore, D: Db>(
    access: &Access<S>,
    db: &D,
    consent: &Consent,
    req: Request<'_>,
    id: &str,
    notice: u32,
) -> Outcome {
    guardian(db, req.sub).await?;
    let asked = live_request(db, id, "ask", req.now)
        .await?
        .ok_or_else(|| ApiResponse::error(404, "that request has ended"))?;
    must_guard(db, req.sub, &asked.learner_id).await?;
    current_notice(notice)?;
    let kind = check::kind(&asked.kind).ok_or_else(unreadable)?;
    can_be_given(access, db, &asked.grantee_sub, kind).await?;
    may_ask(consent)?;
    room_for(db, &asked.learner_id, &asked.grantee_sub, req.now).await?;
    let scopes = check::read(&asked.scopes);
    let row = RequestFields {
        learner: &asked.learner_id,
        grantee: &asked.grantee_sub,
        email: &asked.email,
        kind,
        scopes: &scopes,
    };
    let mut writes = wait_for_form(row, req.sub, req.sub, event::APPROVED, req.now);
    writes.push(
        Delete::rows(&REQUESTS)
            .filter("request_id", Op::Eq, id)
            .into(),
    );
    Ok((writes, Once::default()))
}

/// The guardian declines the waiting request `id`.
pub(crate) async fn decline<D: Db>(db: &D, req: Request<'_>, id: &str) -> Outcome {
    let asked = live_request(db, id, "ask", req.now)
        .await?
        .ok_or_else(|| ApiResponse::error(404, "that request has ended"))?;
    must_guard(db, req.sub, &asked.learner_id).await?;
    Ok((
        vec![
            Delete::rows(&REQUESTS)
                .filter("request_id", Op::Eq, id)
                .into(),
            history(&asked.learner_id, req.sub, event::DECLINED, id, req.now),
        ],
        Once::default(),
    ))
}

/// The guardian renews the grant `id` for another term from now. Its
/// signed form covers each renewal the guardian approves, as the form
/// says, so it must still be kept.
pub(crate) async fn renew<S: AccessStore, D: Db>(
    access: &Access<S>,
    db: &D,
    consent: &Consent,
    req: Request<'_>,
    id: &str,
    notice: u32,
) -> Outcome {
    let grant = live_grant(db, id, req.now)
        .await?
        .ok_or_else(|| ApiResponse::error(404, "that grant has ended; share again instead"))?;
    must_guard(db, req.sub, &grant.learner_id).await?;
    newest_for(db, req.sub).await?;
    current_notice(notice)?;
    let kind = check::kind(&grant.kind).ok_or_else(unreadable)?;
    can_be_given(access, db, &grant.grantee_sub, kind).await?;
    may_ask(consent)?;
    // The form covers a renewal only while its words are the ones Blue Eel
    // gives out now.
    if !has_form(db, id).await? {
        return Err(ApiResponse::error(
            403,
            "this share has no signed consent form with today's words; stop it and share again",
        ));
    }
    let until = check::term(kind, req.now);
    // The other guardian is told (decision 0006 item 8).
    let about = About {
        notice: Notice::Renewed,
        learner: &grant.learner_id,
        email: &grant.email,
        until,
    };
    let mut writes = queue_for_guardians(db, req.sub, about, req.now)
        .await
        .map_err(|_| unreadable())?;
    writes.push(
        Update::rows(&GRANTS)
            .set("expires_at", at(until))
            .set("notice", i64::from(notice))
            .filter("grant_id", Op::Eq, id)
            .into(),
    );
    writes.push(history(
        &grant.learner_id,
        req.sub,
        event::RENEWED,
        id,
        req.now,
    ));
    Ok((writes, Once::default()))
}
