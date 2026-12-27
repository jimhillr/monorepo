//! What a signed-in adult may do in the management app, from Blue Eel's
//! public schema (`../authz/schema.zed`, sparkhill decision 0002), its
//! levels (`../authz/levels.toml`) and who holds them. Auth0 holds no Blue
//! Eel role or permission; it only says who someone is.
//!
//! Two sources, merged by `auth_sdk_authz`'s [`Access`] (`auth_sdk` decision
//! 0002):
//!
//! - **The admin**, from the `AUTHZ_RELATIONSHIPS` secret, which the deploy
//!   opens from the sealed grant in `../authz/grants/`. It holds only
//!   `blue_eel:main#admin@user:...` lines; anything else fails the whole
//!   list, so a mistaken secret answers 503 rather than letting anyone in.
//! - **The domain experts** the admin appoints on the Experts page, from
//!   Blue Eel's own `jimhillr-blue-eel` D1 database, one per product
//!   (Jim, 2026-12-13) ([`TENANT`], `../migrations/`). A row that can't be read
//!   counts as no row, so only the admin is left.

use auth_sdk_authz::access::{Access, AccessStore};
use auth_sdk_authz::levels::{APPOINT, Levels};
use auth_sdk_authz::{Relationship, Schema};

/// Blue Eel's access schema, compiled in so the Worker and the repo can't
/// disagree.
pub const SCHEMA: &str = include_str!("../../authz/schema.zed");

/// The levels the admin can give, compiled in for the same reason.
pub const LEVELS: &str = include_str!("../../authz/levels.toml");

/// The prefix of Blue Eel's access tables (`blue_eel_...`), so the names
/// say whose they are in any export.
pub const TENANT: &str = "blue_eel";

/// The permission to use the app at all: the admin and the domain experts.
pub const TUNE: &str = "tune";

/// What one person may do in the management app.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Permissions {
    /// Review the letters and set Blue Eel's defaults: the admin and the
    /// domain experts. Without it the app shows nothing.
    pub tune: bool,
    /// Appoint and remove domain experts: the admin only.
    pub appoint: bool,
}

/// Blue Eel's access over `store`, with the admin from `relationships`
/// (one `SpiceDB` relationship a line, as `chores authz open` prints them;
/// empty means no admin). `None` when the relationships, schema or levels
/// don't load, so the Worker answers 503 rather than a quiet "no".
#[must_use]
pub fn load<S: AccessStore>(relationships: &str, store: S) -> Option<Access<S>> {
    let schema = Schema::parse(SCHEMA).ok()?;
    let levels = Levels::parse(LEVELS, &schema).ok()?;
    let admins = Relationship::parse_lines(relationships).ok()?;
    Access::new(schema, levels, admins, store).ok()
}

/// Whether `relationships` names an admin and parses, for `/readyz`: an
/// empty secret lets nobody in, and one that doesn't parse answers 503.
#[must_use]
pub fn parses(relationships: &str) -> bool {
    !relationships.trim().is_empty() && Relationship::parse_lines(relationships).is_ok()
}

/// What the Auth0 user `sub` may do. A `sub` that isn't a valid object ID
/// may do nothing.
pub async fn permissions<S: AccessStore>(access: &Access<S>, sub: &str) -> Permissions {
    Permissions {
        tune: matches!(access.check(sub, TUNE).await, Ok(true)),
        appoint: matches!(access.check(sub, APPOINT).await, Ok(true)),
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use std::future::Future;
    use std::pin::pin;
    use std::task::{Context, Poll, Waker};

    use auth_sdk_authz::access::{MemoryStore, Sql};

    use super::*;

    pub const ADMIN: &str = "blue_eel:main#admin@user:auth0|owner";
    pub const NOW: u64 = 1_797_033_600;

    /// Runs a future on the memory store, which never waits.
    pub fn run<F: Future>(future: F) -> F::Output {
        let mut future = pin!(future);
        match future
            .as_mut()
            .poll(&mut Context::from_waker(Waker::noop()))
        {
            Poll::Ready(out) => out,
            Poll::Pending => panic!("the memory store never waits"),
        }
    }

    /// The admin, plus `auth0|expert` appointed through the store as the
    /// Experts page would.
    pub fn with_expert() -> Access<MemoryStore> {
        let access = load(ADMIN, MemoryStore::with_emails()).unwrap();
        run(access.ask("auth0|expert", "", "ana@example.com", NOW)).unwrap();
        run(access.appoint(
            "auth0|owner",
            "auth0|expert",
            "domain_expert",
            "",
            "approved their request",
            NOW,
        ))
        .unwrap();
        access
    }

    #[test]
    fn the_status_check_needs_an_admin_that_parses() {
        assert!(parses(ADMIN));
        assert!(!parses(""));
        assert!(!parses("not a relationship"));
    }

    #[test]
    fn the_schema_and_levels_load_and_with_no_admin_nobody_gets_in() {
        let access = load("", MemoryStore::with_emails()).unwrap();
        assert_eq!(
            run(permissions(&access, "auth0|anyone")),
            Permissions::default()
        );
    }

    #[test]
    fn the_admin_tunes_and_appoints_and_an_appointed_expert_only_tunes() {
        let access = with_expert();
        assert_eq!(
            run(permissions(&access, "auth0|owner")),
            Permissions {
                tune: true,
                appoint: true
            }
        );
        assert_eq!(
            run(permissions(&access, "auth0|expert")),
            Permissions {
                tune: true,
                appoint: false
            }
        );
        assert_eq!(
            run(permissions(&access, "auth0|stranger")),
            Permissions::default()
        );
    }

    #[test]
    fn when_the_store_fails_only_the_admin_is_left() {
        let access = with_expert();
        access.store().fail(true);
        assert!(run(permissions(&access, "auth0|owner")).appoint);
        assert_eq!(
            run(permissions(&access, "auth0|expert")),
            Permissions::default()
        );
    }

    #[test]
    fn the_secret_holds_only_the_admin() {
        for bad in [
            "not a relationship",
            "blue_eel:main#tune@user:auth0|owner",
            "blue_eel:main#owner@user:auth0|owner",
            // Experts come from the Experts page, never the secret.
            "blue_eel:main#domain_expert@user:auth0|expert",
            "learner:l1#guardian@user:auth0|parent",
        ] {
            assert!(load(bad, MemoryStore::with_emails()).is_none(), "{bad}");
        }
    }

    #[test]
    fn an_odd_subject_gets_nothing() {
        let access = load(ADMIN, MemoryStore::with_emails()).unwrap();
        assert_eq!(run(permissions(&access, "")), Permissions::default());
        assert_eq!(
            run(permissions(&access, "auth0|owner\nblue_eel")),
            Permissions::default()
        );
    }

    #[test]
    fn the_committed_migration_is_the_one_auth_sdk_writes() {
        assert_eq!(
            include_str!("../migrations/0001_blue_eel_access.sql"),
            Sql::with_emails(TENANT).unwrap().migration(),
            "regenerate migrations/0001_blue_eel_access.sql from Sql::with_emails(\"blue_eel\").migration()"
        );
    }
}
