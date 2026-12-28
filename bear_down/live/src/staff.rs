//! Bear Down's admins and per-user flags, for the pages it will show them
//! inside the one app (standards decision 0044; `auth_sdk` decisions 0006
//! and 0007). Fans need no account: nothing they use asks who they are.
//!
//! - **On the site's own origin**, each for a signed-in jimhillr account
//!   and nobody else: [`ME_PATH`] (what this account may do),
//!   [`REQUEST_PATH`] (ask the admin for access), [`OWNER_PATH`] (the owner's
//!   way back in when no admin can sign in), and for the admin only
//!   [`ACCESS_PATH`] and [`FLAGS_PATH`] (the shared People and access and
//!   Flags pages).
//! - **On the API host**, [`CALLER_FLAGS_PATH`]: the caller's own choices.
//!   With no sign-in, or one that fails the check, it answers the state for
//!   everyone, so it says nothing about anyone.
//!
//! Who someone is comes from their Auth0 token (`auth_sdk_token_check`);
//! what they may do comes from `../authz/` and Bear Down's own database
//! ([`TENANT`]). With no admin there, every admin route refuses everyone; the first one
//! is whoever signs in with the owner's email, the [`OWNER`] secret
//! ([`welcome`]).
//! Plain Rust, so `cargo test` checks it; `glue/staff.rs` connects it.

use auth_sdk_access_ui::server::{self, Reply};
use auth_sdk_authz::access::{Access, AccessStore, Bootstrap, Sql};
use auth_sdk_authz::flags::{FlagService, FlagStore, Flags, Personas, Resolved, api};
use auth_sdk_authz::levels::{APPOINT, Levels};
use auth_sdk_authz::{Error, Schema, flags};
use auth_sdk_token_check::{Rejection, User};

pub use auth_sdk_access_ui::wire::flags::FLAGS_PATH;
pub use auth_sdk_access_ui::wire::{OWNER_PATH, PATH as ACCESS_PATH, REQUEST_PATH};
pub use auth_sdk_authz::flags::api::PATH as CALLER_FLAGS_PATH;

/// What the signed-in account may do, for the page to show its links by.
pub const ME_PATH: &str = "/api/me";

/// Compiled in, so the Worker and the repo can't disagree.
pub const SCHEMA: &str = include_str!("../../authz/schema.zed");
/// The levels the admin can give, beside the library's own.
pub const LEVELS: &str = include_str!("../../authz/levels.toml");
/// The flags the admin can set.
pub const FLAGS: &str = include_str!("../../authz/flags.toml");

/// The prefix of Bear Down's access and flag tables.
pub const TENANT: &str = "bear_down";

/// The Worker secret with the owner's email. Unset, nobody becomes the first
/// admin.
pub const OWNER: &str = "AUTHZ_BOOTSTRAP_ADMIN";

/// The rate-limit binding in front of every route here, before a token is
/// read.
pub const LIMITER: &str = "STAFF_LIMITER";

/// The largest body a route here takes, in bytes: one action and its reason.
pub const MAX_BODY: usize = 4096;

/// What a caller hears when the database or the settings can't be read.
pub const UNREADABLE: &str = "access couldn't be read; try again in a minute";

/// A route on the site's own origin that needs a signed-in account.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Me,
    Request,
    Owner,
    Access,
    Flags,
}

impl Page {
    /// The page at `path`, if it is one.
    #[must_use]
    pub fn at(path: &str) -> Option<Self> {
        match path {
            ME_PATH => Some(Self::Me),
            REQUEST_PATH => Some(Self::Request),
            OWNER_PATH => Some(Self::Owner),
            ACCESS_PATH => Some(Self::Access),
            FLAGS_PATH => Some(Self::Flags),
            _ => None,
        }
    }
}

/// `migrations/0006_bear_down_staff.sql`: the access and flag
/// tables, and the triggers that keep Bear Down from losing its last admin.
/// The access tables are the first ones, which kept an email with each
/// level; [`labels_migration`] changes that.
///
/// # Errors
///
/// Never for [`TENANT`], which is a plain identifier.
pub fn migration() -> Result<String, Error> {
    let access = Sql::with_emails(TENANT)?;
    let (tables, keep_an_admin) = (access.migration(), access.admin_migration());
    let flags = flags::sql::Sql::new(TENANT)?.migration();
    Ok(format!("{tables}{keep_an_admin}{flags}"))
}

/// `migrations/0007_bear_down_staff_labels.sql`: no email is kept once a
/// request is answered (standards decision 0056). In one step, because
/// nobody could sign in before it, so the tables are empty.
///
/// # Errors
///
/// As [`migration`].
pub fn labels_migration() -> Result<String, Error> {
    Ok(Sql::new(TENANT)?.emails_to_labels())
}

/// Who may do what, over `store`: the admins are rows there, and nothing
/// about them is in the repo. `None` when the schema or levels don't
/// load (the audit's AUZ rules keep that off `main`).
#[must_use]
pub fn access<S: AccessStore>(store: S) -> Option<Access<S>> {
    let schema = Schema::parse(SCHEMA).ok()?;
    let levels = Levels::parse(LEVELS, &schema).ok()?;
    Access::in_app(schema, levels, store).ok()
}

/// Bear Down's flags over `store`. `None` when `flags.toml` doesn't parse
/// (the audit's PER-001).
#[must_use]
pub fn flag_service<S: FlagStore>(store: S) -> Option<FlagService<S>> {
    let declared = Flags::parse(FLAGS).ok()?;
    Some(FlagService::new(declared, Personas::default(), store))
}

/// A JSON refusal.
#[must_use]
pub fn error(status: u16, message: &str) -> Reply {
    Reply {
        status,
        body: serde_json::json!({ "error": message }).to_string(),
    }
}

/// The refusal for a token that didn't pass. Its reason never holds the
/// token.
#[must_use]
pub fn refused(rejection: Rejection) -> Reply {
    error(rejection.status(), rejection.reason())
}

/// A signed-in account, whose token the Worker has checked, and what the
/// [`OWNER`] secret holds.
#[derive(Debug, Clone, Copy)]
pub struct Caller<'a> {
    pub user: &'a User,
    pub owner: &'a str,
}

/// Makes the caller the first admin when Bear Down has none and their
/// verified email is the owner's; does nothing for anyone else. Call it before [`answer`], and log
/// [`Bootstrap::problem`].
///
/// # Errors
///
/// The [`UNREADABLE`] refusal, when the database can't be read; nobody is
/// an admin because of the call then.
pub async fn welcome<A: AccessStore>(
    access: &Access<A>,
    Caller { user, owner }: Caller<'_>,
    now: u64,
) -> Result<Bootstrap, Reply> {
    access
        .bootstrap(owner, &user.sub, user.email.as_deref(), now)
        .await
        .map_err(|_| error(503, UNREADABLE))
}

/// Answers `page` for the caller.
pub async fn answer<A: AccessStore, F: FlagStore>(
    page: Page,
    Caller { user, owner }: Caller<'_>,
    access: &Access<A>,
    flags: &FlagService<F>,
    method: &str,
    body: &str,
    now: u64,
) -> Reply {
    let sub = user.sub.as_str();
    match page {
        Page::Me if method == "GET" => me(user, access, now).await,
        Page::Me => error(405, "use GET"),
        Page::Request => {
            server::handle_request(access, sub, user.email.as_deref(), method, body, now).await
        }
        Page::Owner => {
            server::handle_owner(access, owner, sub, user.email.as_deref(), method, now).await
        }
        Page::Access => server::handle(access, sub, method, body, now).await,
        Page::Flags => server::handle_flags(access, flags, sub, method, body, now).await,
    }
}

/// `GET /api/me`: whether this account is an admin or a tester, and for an
/// admin how many people are asking for access and who became or stopped
/// being an admin lately.
async fn me<A: AccessStore>(user: &User, access: &Access<A>, now: u64) -> Reply {
    let sub = user.sub.as_str();
    if access.store().appointment(sub).await.is_err() {
        return error(503, UNREADABLE);
    }
    let body = serde_json::json!({
        "email": user.email,
        "appoint": matches!(access.check(sub, APPOINT).await, Ok(true)),
        "tester": access.is_tester(sub).await,
        "waiting": server::waiting(access, sub, now).await,
        "admin_changes": server::admin_changes(access, sub, now).await,
    });
    Reply {
        status: 200,
        body: body.to_string(),
    }
}

/// Why `user` may not read what only the admin may (`GET /api/traffic` and
/// `GET /api/problems`), or `None` for the admin.
pub async fn admin_only<A: AccessStore>(user: &User, access: &Access<A>) -> Option<Reply> {
    match access.check(&user.sub, APPOINT).await {
        Ok(true) => None,
        Ok(false) => Some(error(403, "only the admin can see this")),
        Err(_) => Some(error(503, UNREADABLE)),
    }
}

/// `GET /v1/flags` for `sub`, or for a signed-out caller. Without a store
/// every flag is its default.
pub async fn caller_flags<F: FlagStore>(
    flags: Option<&FlagService<F>>,
    sub: Option<&str>,
    now: u64,
) -> String {
    if let Some(flags) = flags {
        return api::body(&flags.resolve(sub, now).await);
    }
    let declared = Flags::parse(FLAGS).unwrap_or_default();
    api::body(&Resolved::defaults(&declared))
}

#[cfg(test)]
mod tests;
