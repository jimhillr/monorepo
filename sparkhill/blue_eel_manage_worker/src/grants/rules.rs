//! The rules every grant meets: the current notice, a guardian, who may
//! receive one, and at most [`MAX_GRANTS`] a learner. The consent
//! `consent.toml` asks for is [`super::forms`]'s.

use super::{
    Access, AccessStore, DOMAIN_EXPERT, Db, Kind, MAX_GRANTS, Notice, adult_of, asks, grants_on,
    permissions, unreadable,
};
use crate::agreements::{newest, newest_for};
use crate::api::ApiResponse;

/// What a guardian is told when the expert hasn't accepted the expert
/// agreement as it is now.
pub const THEY_AGREE_FIRST: &str = "this expert has to accept Blue Eel's expert agreement first; ask them to sign in to Blue Eel, then try again";

/// Refuses unless `notice` is the committed learner notice's version.
pub(crate) fn current_notice(notice: u32) -> Result<(), ApiResponse> {
    let current = Notice::committed().map_or(0, |n| n.version);
    if notice == current {
        Ok(())
    } else {
        Err(ApiResponse::error(
            409,
            "the notice changed; read it again first",
        ))
    }
}

/// Refuses unless `sub` answered the adult question as a guardian and
/// agreed to the learner notice as it is now.
pub(crate) async fn guardian<D: Db>(db: &D, sub: &str) -> Result<(), ApiResponse> {
    let adult = adult_of(db, sub).await.map_err(|_| unreadable())?;
    match adult.filter(|a| a.guardian != 0 && a.blocked == 0) {
        Some(adult) => newest(&adult),
        None => Err(ApiResponse::error(
            403,
            "answer the adult question as a guardian first",
        )),
    }
}

/// Refuses unless `sub` may receive a grant of `kind` now: an expert who
/// may `tune`, isn't the admin and accepted the expert agreement, or an
/// educator who answered the adult question as one.
pub(crate) async fn may_receive<S: AccessStore, D: Db>(
    access: &Access<S>,
    db: &D,
    sub: &str,
    kind: Kind,
) -> Result<(), ApiResponse> {
    match kind {
        Kind::Expert => {
            let can = permissions(access, sub).await;
            if can.appoint || !can.tune {
                return Err(ApiResponse::error(
                    403,
                    "only an appointed Blue Eel expert can receive this",
                ));
            }
            match asks::agreed(access, db, sub).await {
                Ok(true) => Ok(()),
                Ok(false) => Err(ApiResponse::error(403, asks::AGREE_FIRST)),
                Err(_) => Err(unreadable()),
            }
        }
        Kind::Educator => {
            let adult = adult_of(db, sub).await.map_err(|_| unreadable())?;
            if adult.is_some_and(|a| a.educator != 0 && a.blocked == 0) {
                Ok(())
            } else {
                Err(ApiResponse::error(
                    403,
                    "answer the adult question as an educator first",
                ))
            }
        }
    }
}

/// Refuses unless `sub` may take on something new as `kind`: what
/// [`may_receive`] asks for and, for an educator, the learner notice as it
/// is now. Opening what is already shared needs only [`may_receive`].
pub(crate) async fn may_take<S: AccessStore, D: Db>(
    access: &Access<S>,
    db: &D,
    sub: &str,
    kind: Kind,
) -> Result<(), ApiResponse> {
    may_receive(access, db, sub, kind).await?;
    match kind {
        // They agreed to the expert agreement, checked above.
        Kind::Expert => Ok(()),
        Kind::Educator => newest_for(db, sub).await,
    }
}

/// Refuses unless `grantee` may receive a grant of `kind`, in words for the
/// guardian who gives it.
pub(crate) async fn can_be_given<S: AccessStore, D: Db>(
    access: &Access<S>,
    db: &D,
    grantee: &str,
    kind: Kind,
) -> Result<(), ApiResponse> {
    let checked = may_receive(access, db, grantee, kind).await;
    if kind == Kind::Expert
        && permissions(access, grantee).await.tune
        && checked.as_ref().is_err_and(|e| e.status == 403)
        && !asks::agreed(access, db, grantee)
            .await
            .map_err(|_| unreadable())?
    {
        return Err(ApiResponse::error(409, THEY_AGREE_FIRST));
    }
    checked
}

/// The appointed expert who signs in with `email`.
pub(crate) async fn expert_by_email<S: AccessStore>(
    access: &Access<S>,
    email: &str,
) -> Result<String, ApiResponse> {
    let email = super::check::email(email).map_err(|w| ApiResponse::error(400, w))?;
    let appointed = access
        .store()
        .appointments()
        .await
        .map_err(|_| unreadable())?;
    appointed
        .into_iter()
        .find(|a| {
            let kept = a.email.as_deref().unwrap_or_default();
            a.relation == DOMAIN_EXPERT && kept.trim().to_lowercase() == email
        })
        .map(|a| a.sub)
        .ok_or_else(|| {
            ApiResponse::error(
                404,
                "that email isn't one of Blue Eel's domain experts; check it with the expert",
            )
        })
}

/// Refuses when `learner` already has [`MAX_GRANTS`] live grants to
/// people other than `grantee`.
pub(crate) async fn room_for<D: Db>(
    db: &D,
    learner: &str,
    grantee: &str,
    now: u64,
) -> Result<(), ApiResponse> {
    let others = grants_on(db, learner, now)
        .await?
        .into_iter()
        .filter(|g| g.grantee_sub != grantee)
        .count();
    if others >= MAX_GRANTS {
        Err(ApiResponse::error(
            400,
            "a learner can be shared with up to 5 people",
        ))
    } else {
        Ok(())
    }
}
