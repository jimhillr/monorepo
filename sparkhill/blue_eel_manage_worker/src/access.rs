//! What a signed-in adult may do in the management app, from Blue Eel's
//! public schema (`../authz/schema.zed`, sparkhill decision 0002) and the
//! relationships the Worker is given. Auth0 holds no Blue Eel role or
//! permission; it only says who someone is.
//!
//! Today the relationships are the `AUTHZ_RELATIONSHIPS` secret, which the
//! deploy opens from the admin's sealed grant in `../authz/grants/`. The
//! domain experts the admin appoints come next, from D1, with the People
//! and access page (`../issues/blue-eel-manage-3c-experts-page.md`).

use auth_sdk_authz::{Authorizer, Object, Relationship, Schema};

/// Blue Eel's access schema, compiled in so the Worker and the repo can't
/// disagree.
pub const SCHEMA: &str = include_str!("../../authz/schema.zed");

/// The one object the management app's permissions are on.
pub const RESOURCE: &str = "blue_eel:main";

/// What one person may do in the management app.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Permissions {
    /// Review the letters and set Blue Eel's defaults: the admin and the
    /// domain experts. Without it the app shows nothing.
    pub tune: bool,
    /// Appoint and remove domain experts: the admin only.
    pub appoint: bool,
}

/// The schema with the relationships that hold, or `None` when they didn't
/// load, so the Worker answers 503 rather than a quiet "no".
#[derive(Debug, Clone)]
pub struct Access(Option<Authorizer>);

impl Access {
    /// Load `relationships` against [`SCHEMA`]: one `SpiceDB` relationship
    /// a line, as `chores authz open` prints them. Empty grants nothing.
    #[must_use]
    pub fn load(relationships: &str) -> Access {
        let authorizer = Schema::parse(SCHEMA)
            .and_then(|schema| Authorizer::new(schema, Relationship::parse_lines(relationships)?));
        Access(authorizer.ok())
    }

    /// Whether the relationships loaded.
    #[must_use]
    pub fn is_loaded(&self) -> bool {
        self.0.is_some()
    }

    /// What the Auth0 user `sub` may do, or `None` when the relationships
    /// didn't load. A `sub` that isn't a valid object ID may do nothing.
    #[must_use]
    pub fn permissions(&self, sub: &str) -> Option<Permissions> {
        let authorizer = self.0.as_ref()?;
        let (Ok(user), Ok(resource)) = (Object::new("user", sub), RESOURCE.parse::<Object>())
        else {
            return Some(Permissions::default());
        };
        let holds = |permission| {
            authorizer
                .check(&user, permission, &resource)
                .unwrap_or(false)
        };
        Some(Permissions {
            tune: holds("tune"),
            appoint: holds("appoint"),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_schema_parses_and_names_both_permissions() {
        let access = Access::load("");
        assert!(access.is_loaded());
        assert_eq!(
            access.permissions("auth0|anyone"),
            Some(Permissions::default())
        );
    }

    #[test]
    fn the_admin_tunes_and_appoints_and_an_expert_only_tunes() {
        let access = Access::load(
            "blue_eel:main#admin@user:auth0|owner\nblue_eel:main#domain_expert@user:auth0|expert",
        );
        assert_eq!(
            access.permissions("auth0|owner"),
            Some(Permissions {
                tune: true,
                appoint: true
            })
        );
        assert_eq!(
            access.permissions("auth0|expert"),
            Some(Permissions {
                tune: true,
                appoint: false
            })
        );
        assert_eq!(
            access.permissions("auth0|stranger"),
            Some(Permissions::default())
        );
    }

    #[test]
    fn relationships_on_learners_grant_nothing_here() {
        let access = Access::load("learner:l1#guardian@user:auth0|parent");
        assert_eq!(
            access.permissions("auth0|parent"),
            Some(Permissions::default())
        );
    }

    #[test]
    fn a_bad_relationship_fails_the_whole_list() {
        for bad in [
            "not a relationship",
            "blue_eel:main#tune@user:auth0|owner",
            "blue_eel:main#owner@user:auth0|owner",
        ] {
            let access = Access::load(bad);
            assert!(!access.is_loaded(), "{bad}");
            assert_eq!(access.permissions("auth0|owner"), None);
        }
    }

    #[test]
    fn an_odd_subject_gets_nothing() {
        let access = Access::load("blue_eel:main#admin@user:auth0|owner");
        assert_eq!(access.permissions(""), Some(Permissions::default()));
        assert_eq!(
            access.permissions("auth0|owner\nblue_eel"),
            Some(Permissions::default())
        );
    }
}
