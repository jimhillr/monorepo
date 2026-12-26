//! Blue Eel's per-user flags ([`auth_sdk` decision 0007](../../../auth_sdk/docs/decisions/0007-per-user-flags-and-personas.md),
//! phase 4; `../issues/flags-personas-4-blue-eel.md`), on
//! `auth_sdk_authz::flags`:
//!
//! - **The flags** are `../authz/flags.toml`, compiled in. Today one:
//!   [`LEARNER_SHARING`], which lets the admin turn sharing on for the
//!   experts (and themselves) to try while the `LEARNER_SHARING` switch in
//!   `wrangler.toml` stays off for everyone (Jim, 2026-12-20: "put things
//!   behind feature flags that experts can enable").
//! - **`/api/flags`** ([`FLAGS_PATH`]): the admin's Flags page (`/flags`) in
//!   Blue Eel, answered by `auth_sdk_access_ui::server::handle_flags`.
//!   Anyone without `appoint` gets a 403 before the body is read.
//! - **`GET /v1/flags`** ([`api::PATH`]): the caller's own choices, for
//!   Blue Eel's pages (rule API-009). A signed-in caller gets theirs; a
//!   caller with no token, or one that fails the check, gets the defaults
//!   for everyone, so it says nothing about anyone.
//! - **The tables** are `blue_eel_flag_*`, from
//!   `../migrations/0015_blue_eel_flags.sql` ([`migration`]).
//!
//! The personas are [`crate::persona`]: [`service`] carries them, so the
//! Personas page and `/v1/flags` know them.

use auth_sdk_authz::access::{Access, AccessStore};
use auth_sdk_authz::flags::{FlagService, FlagStore, Flags, api};

use crate::access::TENANT;
use crate::api::ApiResponse;

pub use auth_sdk_access_ui::wire::flags::FLAGS_PATH;

/// The flags, compiled in so the Worker and the repo can't disagree.
pub const FLAGS: &str = include_str!("../../authz/flags.toml");

/// Sharing a learner through a grant (sparkhill decision 0006 item 5).
pub const LEARNER_SHARING: &str = "learner_sharing";

/// Schools: an educator adding learners for a class under the school's
/// consent (sparkhill decision 0006 item 10, rights phase 6).
pub const SCHOOL_ACCOUNTS: &str = "school_accounts";

/// The runway bar, for someone previewing it (`design_system` decision
/// 0004): `GET /api/me` says so to them.
pub const RUNWAY_BAR: &str = "runway_bar";

/// The seasonal touch in the header (`design_system` decision 0006):
/// `GET /api/me` says so to whoever it is on for.
pub const SEASONAL_TOUCHES: &str = "seasonal_touches";

/// Blue Eel's flags over `store`, or `None` when `flags.toml` doesn't
/// parse (the audit's PER-001 keeps that off `main`), which leaves every
/// flag at its default.
#[must_use]
pub fn service<S: FlagStore>(store: S) -> Option<FlagService<S>> {
    let flags = Flags::parse(FLAGS).ok()?;
    Some(FlagService::new(flags, crate::persona::declared(), store))
}

/// The SQL that makes the flag tables, for the committed migration.
///
/// # Errors
///
/// Never for Blue Eel's tenant, which is a plain identifier.
pub fn migration() -> Result<String, auth_sdk_authz::Error> {
    Ok(auth_sdk_authz::flags::sql::Sql::new(TENANT)?.migration())
}

/// Whether sharing is open for `sub`: on for everyone by the
/// `LEARNER_SHARING` switch (`everyone`), or for them by the
/// [`LEARNER_SHARING`] flag. A store that can't be read, or no store,
/// leaves the flag at its default, off.
pub async fn sharing_on<S: FlagStore>(
    everyone: bool,
    flags: Option<&FlagService<S>>,
    sub: &str,
    now: u64,
) -> bool {
    if everyone {
        return true;
    }
    match flags {
        Some(flags) => flags.resolve(Some(sub), now).await.is_on(LEARNER_SHARING),
        None => false,
    }
}

/// `GET /v1/flags` for `sub` (`None` when signed out or the token failed):
/// [`api::body`] of their resolved choices. Without a store every flag is
/// its default.
pub async fn for_caller<S: FlagStore>(
    flags: Option<&FlagService<S>>,
    sub: Option<&str>,
    now: u64,
) -> ApiResponse {
    let body = match flags {
        Some(flags) => api::body(&flags.resolve(sub, now).await),
        None => match Flags::parse(FLAGS) {
            Ok(declared) => api::body(&auth_sdk_authz::flags::Resolved::defaults(&declared)),
            Err(_) => r#"{"flags":{},"persona":null}"#.to_owned(),
        },
    };
    ApiResponse { status: 200, body }
}

/// `/api/flags` for the signed-in `sub`: the admin's Flags page. A 503
/// when the flag store isn't there, never a quiet page with nothing on it.
pub async fn admin<A: AccessStore, S: FlagStore>(
    access: &Access<A>,
    flags: Option<&FlagService<S>>,
    sub: &str,
    method: &str,
    body: &str,
    now: u64,
) -> ApiResponse {
    let Some(flags) = flags else {
        return ApiResponse::error(503, "flags couldn't be read; try again in a minute");
    };
    auth_sdk_access_ui::server::handle_flags(access, flags, sub, method, body, now)
        .await
        .into()
}

/// Whether schools are open for `sub`: only by the [`SCHOOL_ACCOUNTS`]
/// flag the admin sets, until the legal review (HUM-EQXE) covers school
/// consent. A store that can't be read, or no store, leaves it off.
pub async fn schools_on<S: FlagStore>(flags: Option<&FlagService<S>>, sub: &str, now: u64) -> bool {
    match flags {
        Some(flags) => flags.resolve(Some(sub), now).await.is_on(SCHOOL_ACCOUNTS),
        None => false,
    }
}

#[cfg(test)]
mod tests;
