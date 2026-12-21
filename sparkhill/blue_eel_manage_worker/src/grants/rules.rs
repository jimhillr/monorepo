//! The rules every grant meets: the current notice, a guardian, the
//! consent `consent.toml` asks for, who may receive one, and at most
//! [`MAX_GRANTS`] a learner.

use super::{
    ADULTS, Access, AccessStore, Consent, DOMAIN_EXPERT, Db, Kind, MAX_GRANTS, MethodRow,
    NO_CONSENT, Notice, Op, Select, adult_of, asks, grants_on, learner_row, permissions,
    unreadable,
};
use crate::api::ApiResponse;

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

/// Refuses unless `sub` answered the adult question as a guardian.
pub(crate) async fn guardian<D: Db>(db: &D, sub: &str) -> Result<(), ApiResponse> {
    let adult = adult_of(db, sub).await.map_err(|_| unreadable())?;
    if adult.is_some_and(|a| a.guardian != 0 && a.blocked == 0) {
        Ok(())
    } else {
        Err(ApiResponse::error(
            403,
            "answer the adult question as a guardian first",
        ))
    }
}

/// Refuses unless `learner` may be shared under `consent`: their consent
/// level is 2 (share) and `guardian`'s consent method meets it (decision
/// 0006 item 3).
pub(crate) async fn may_share<D: Db>(
    db: &D,
    consent: &Consent,
    guardian: &str,
    learner: &str,
) -> Result<(), ApiResponse> {
    let level = learner_row(db, learner)
        .await?
        .map_or(0, |l| l.consent_level);
    let methods: Vec<MethodRow> = db
        .all(
            &Select::all(&ADULTS)
                .columns(&["consent_method"])
                .filter("sub", Op::Eq, guardian)
                .limit(1),
        )
        .await
        .map_err(|_| unreadable())?;
    let method = methods
        .into_iter()
        .next()
        .map_or_default(|m| m.consent_method);
    if level >= 2 && consent.allows(2, &method) {
        Ok(())
    } else {
        Err(ApiResponse::error(403, NO_CONSENT))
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

/// The appointed expert who signs in with `email`.
pub(crate) async fn expert_by_email<S: AccessStore>(
    access: &Access<S>,
    email: &str,
) -> Result<String, ApiResponse> {
    let email = crate::learners::check::email(email).map_err(|w| ApiResponse::error(400, w))?;
    let appointed = access
        .store()
        .appointments()
        .await
        .map_err(|_| unreadable())?;
    appointed
        .into_iter()
        .find(|a| a.relation == DOMAIN_EXPERT && a.email.trim().to_lowercase() == email)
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
