//! The grants route's gates, before [`super::handle`]: the
//! `GUARDIAN_SIGN_UP` switch and whether sharing is on for the caller
//! (`LEARNER_SHARING`, or their `learner_sharing` flag), the token, the
//! access list and the database. Kept here so `api.rs` only names them.

use auth_sdk_authz::access::{Access, AccessStore};
use auth_sdk_token_check::{Rejection, User};

use super::{Request, SHARING_OFF};
use crate::api::{ApiResponse, Call};
use crate::feedback::store::FeedbackDb as Db;
use crate::guardians::consent::Consent;
use crate::lookup::Lookup;

/// `GET` or `POST` [`super::wire::GRANTS_PATH`]: a 503 while either
/// switch is off, whoever asks, then the token's rejection, then the
/// grants page. `on` is both switches; `random` 32 bytes from
/// `crypto.getRandomValues`.
#[allow(clippy::too_many_arguments)] // Each is one thing the Worker opened.
pub async fn answer_grants<S: AccessStore, D: Db, L: Lookup>(
    call: Call<'_>,
    user: Result<User, Rejection>,
    access: Option<&Access<S>>,
    consent: Option<&Consent>,
    db: Option<&D>,
    lookup: &L,
    on: bool,
    random: &[u8; 32],
) -> ApiResponse {
    if !on {
        return ApiResponse::error(503, SHARING_OFF);
    }
    let user = match user {
        Ok(user) => user,
        Err(rejection) => return ApiResponse::refused(rejection),
    };
    let (Some(access), Some(consent), Some(db)) = (access, consent, db) else {
        return ApiResponse::error(503, "sharing could not be read; try again in a minute");
    };
    let request = Request {
        sub: &user.sub,
        email: user.email.as_deref(),
        method: call.method,
        body: call.body,
        now: call.now,
        random,
    };
    super::handle(access, db, lookup, consent, request).await
}
