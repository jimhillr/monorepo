//! What a signed-in adult may do in the management app, from Blue Eel's
//! public schema (`../authz/schema.zed`, sparkhill decision 0002), its
//! levels (`../authz/levels.toml`) and who holds them. Auth0 holds no Blue
//! Eel role or permission; it only says who someone is.
//!
//! Everyone's level is a row in Blue Eel's own `jimhillr-blue-eel` D1
//! database, one per product (Jim, 2026-12-13) ([`TENANT`],
//! `../migrations/`), read by `auth_sdk_authz`'s [`Access`]:
//!
//! - **The admins** (`auth_sdk` decision 0006). The first row is Jim's,
//!   made by [`seed`] from the `AUTHZ_RELATIONSHIPS` secret, which the
//!   deploy opens from the sealed grant in `../authz/grants/`. From then on
//!   nothing reads that secret's admin, and an admin makes the next one on
//!   the Experts page. The database refuses to lose the last one
//!   (`../migrations/0037_blue_eel_admin_in_app.sql`).
//! - **The domain experts** an admin appoints there. Only one who accepted
//!   the expert agreement can be made an admin ([`crate::asks::may_be_admin`]).
//!
//! A row that can't be read counts as no row, the admins' too.

mod no_emails;

use std::collections::BTreeSet;

use auth_sdk_authz::access::{Access, AccessError, AccessStore, StoreError};
use auth_sdk_authz::levels::{ADMIN, APPOINT, Levels};
use auth_sdk_authz::{Relationship, Schema};

pub use no_emails::NoEmails;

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

/// Whether there is an admin, as `has_admin`, 1 or 0: for `/readyz`, which
/// never says who.
pub const HAS_ADMIN: &str =
    "SELECT EXISTS (SELECT 1 FROM blue_eel_appointments WHERE relation = 'admin') AS has_admin";

/// What one person may do in the management app.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Permissions {
    /// Review the letters and set Blue Eel's defaults: the admin and the
    /// domain experts. Without it the app shows nothing.
    pub tune: bool,
    /// Appoint and remove domain experts: the admin only.
    pub appoint: bool,
}

/// Blue Eel's access over `store`, whose admins are rows there. `None` when
/// the schema or levels don't load, so the Worker answers 503 rather than a
/// quiet "no".
#[must_use]
pub fn open<S: AccessStore>(store: S) -> Option<Access<S>> {
    let schema = Schema::parse(SCHEMA).ok()?;
    let levels = Levels::parse(LEVELS, &schema).ok()?;
    Access::in_app(schema, levels, store).ok()
}

/// Makes the admin in `relationships` (one `SpiceDB` relationship a line,
/// as `chores authz open` prints them) Blue Eel's first admin row, and says
/// whether it did. Does nothing once there is an admin, or with none named.
///
/// # Errors
///
/// [`AccessError::BadSubject`] when `relationships` holds anything but
/// Blue Eel's admin, or [`AccessError::Store`]. Nobody is an admin because
/// of the call then.
pub async fn seed<S: AccessStore>(
    access: &Access<S>,
    relationships: &str,
    now: u64,
) -> Result<bool, AccessError> {
    let sealed = Relationship::parse_lines(relationships).map_err(AccessError::BadSubject)?;
    access.seed_from_sealed(&sealed, now).await
}

/// The admins' account IDs.
///
/// # Errors
///
/// The store's: nobody can say who is one then.
pub async fn admins<S: AccessStore>(access: &Access<S>) -> Result<BTreeSet<String>, StoreError> {
    let rows = access.store().appointments().await?;
    let admins = rows.into_iter().filter(|row| row.relation == ADMIN);
    Ok(admins.map(|row| row.sub).collect())
}

#[cfg(test)]
pub(crate) use tests::load;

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
    use auth_sdk_authz::levels::ADMIN as ADMIN_LEVEL;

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

    /// Blue Eel's access as it is once the Worker has served one request
    /// with `relationships` as its secret.
    pub fn load<S: AccessStore>(relationships: &str, store: S) -> Option<Access<S>> {
        let access = open(store)?;
        run(seed(&access, relationships, NOW)).ok()?;
        Some(access)
    }

    /// The admin, plus `auth0|expert` appointed through the store as the
    /// Experts page would.
    pub fn with_expert() -> Access<MemoryStore> {
        let access = load(ADMIN, MemoryStore::new()).unwrap();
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
    fn the_secret_makes_the_first_admin_once_and_is_ignored_after() {
        let access = open(MemoryStore::new()).unwrap();
        assert!(run(admins(&access)).unwrap().is_empty());
        assert!(!run(seed(&access, "", NOW)).unwrap());
        assert!(run(seed(&access, ADMIN, NOW)).unwrap());
        assert!(!run(seed(&access, ADMIN, NOW)).unwrap());
        let other = "blue_eel:main#admin@user:auth0|other";
        assert!(!run(seed(&access, other, NOW)).unwrap());
        let owner = BTreeSet::from(["auth0|owner".to_owned()]);
        assert_eq!(run(admins(&access)).unwrap(), owner);
        let history = run(access.history("auth0|owner")).unwrap();
        assert_eq!(history.len(), 1);
        assert_eq!(history[0].reason, "bootstrap");
        assert_eq!(run(access.store().appointments()).unwrap()[0].email, None);
    }

    #[test]
    fn the_schema_and_levels_load_and_with_no_admin_nobody_gets_in() {
        let access = load("", MemoryStore::new()).unwrap();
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
    fn when_the_store_fails_nobody_gets_in() {
        let access = with_expert();
        access.store().fail(true);
        for sub in ["auth0|owner", "auth0|expert"] {
            assert_eq!(run(permissions(&access, sub)), Permissions::default());
        }
        assert!(run(admins(&access)).is_err());
        assert!(run(seed(&access, ADMIN, NOW)).is_err());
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
            assert!(load(bad, MemoryStore::new()).is_none(), "{bad}");
        }
    }

    #[test]
    fn the_status_check_sees_an_admin_and_no_other_level() {
        let db = crate::feedback::tests::Sqlite::new();
        let add = |sub: &str, relation: &str| {
            db.batch(&format!(
                "INSERT INTO blue_eel_appointments (sub, relation, email, appointed_by, appointed_at)
                 VALUES ('{sub}', '{relation}', '', 'x', 1)"
            ));
        };
        add("auth0|expert", "domain_expert");
        assert_eq!(db.query_i64(HAS_ADMIN), 0);
        add("auth0|owner", ADMIN_LEVEL);
        assert_eq!(db.query_i64(HAS_ADMIN), 1);
    }

    #[test]
    fn a_wrong_secret_makes_nobody_an_admin_and_locks_nobody_out() {
        let access = with_expert();
        assert!(run(seed(&access, "not a relationship", NOW)).is_err());
        assert!(run(permissions(&access, "auth0|owner")).appoint);
        assert_eq!(run(admins(&access)).unwrap().len(), 1);
    }

    #[test]
    fn an_odd_subject_gets_nothing() {
        let access = load(ADMIN, MemoryStore::new()).unwrap();
        assert_eq!(run(permissions(&access, "")), Permissions::default());
        assert_eq!(
            run(permissions(&access, "auth0|owner\nblue_eel")),
            Permissions::default()
        );
    }

    /// Standards decision 0056, step 2: a table with the email column still
    /// there gets nobody's.
    #[test]
    fn an_appointment_holds_no_email() {
        let access = load(ADMIN, NoEmails(MemoryStore::moving())).unwrap();
        run(access.ask("auth0|expert", "Ana", "ana@example.com", NOW)).unwrap();
        // The open request still says who is asking.
        let asked = run(access.store().requests()).unwrap();
        assert_eq!(asked[0].email, "ana@example.com");
        let (owner, expert) = ("auth0|owner", "auth0|expert");
        run(access.appoint(owner, expert, "domain_expert", "Ana", "asked", NOW)).unwrap();
        let kept = run(access.store().0.appointment(expert)).unwrap().unwrap();
        assert_eq!((kept.label.as_deref(), kept.email), (Some("Ana"), None));
    }

    #[test]
    fn the_committed_migration_is_the_one_auth_sdk_writes() {
        assert_eq!(
            include_str!("../migrations/0001_blue_eel_access.sql"),
            Sql::with_emails(TENANT).unwrap().migration(),
            "regenerate migrations/0001_blue_eel_access.sql from Sql::with_emails(\"blue_eel\").migration()"
        );
        assert_eq!(
            include_str!("../migrations/0037_blue_eel_admin_in_app.sql"),
            Sql::with_emails(TENANT).unwrap().admin_migration(),
            "regenerate migrations/0037_blue_eel_admin_in_app.sql from Sql::with_emails(\"blue_eel\").admin_migration()"
        );
    }
}
