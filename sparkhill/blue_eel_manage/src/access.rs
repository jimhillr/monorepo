//! Who may use the app. The app asks its own server, `GET /api/me` with the
//! adult's Auth0 access token; the server checks the token, then Blue
//! Eel's access schema (`../authz/schema.zed`, sparkhill decision 0002).
//! The page only shows what the server said: the server, not this code, is
//! what keeps everyone else out.

use serde::Deserialize;

/// Where the app stands with the person using it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Access {
    /// The Auth0 application for this app isn't set up (no client ID).
    NotConfigured,
    /// Nobody is signed in.
    SignedOut,
    /// Signed in, and the server says they may review the letters
    /// (`tune`). `admin` is whether they may also appoint domain experts
    /// (`appoint`).
    Expert { name: String, admin: bool },
    /// Signed in, but nobody has appointed them. `sub` is their Auth0 user
    /// ID, which they send Jim so he can appoint them.
    NotAppointed { sub: String },
    /// Sign-in or the server failed; the words say what to do.
    Unavailable(String),
}

/// What `/api/me` answers someone who may use the app: their Auth0 user ID,
/// which shows the server checked this very token, and their permissions.
#[derive(Debug, Deserialize)]
struct Me {
    sub: String,
    tune: bool,
    #[serde(default)]
    appoint: bool,
}

impl Access {
    /// What the server's answer to `GET /api/me` means, for the signed-in
    /// user `sub` called `name` (both from their ID token).
    #[must_use]
    pub fn from_me(status: u16, body: &str, sub: &str, name: &str) -> Access {
        match status {
            200 => match serde_json::from_str::<Me>(body) {
                // The token the server checked must be this user's.
                Ok(me) if me.sub == sub && me.tune => Access::Expert {
                    name: name.into(),
                    admin: me.appoint,
                },
                _ => Access::Unavailable(UNEXPECTED.into()),
            },
            // The token was missing, expired or not ours: sign in again.
            401 => Access::SignedOut,
            403 => Access::NotAppointed { sub: sub.into() },
            _ => Access::Unavailable(UNEXPECTED.into()),
        }
    }

    /// Whether someone is signed in, so the page offers to sign out.
    #[must_use]
    pub fn signed_in(&self) -> bool {
        matches!(self, Access::Expert { .. } | Access::NotAppointed { .. })
    }
}

const UNEXPECTED: &str =
    "The management app's server didn't answer as expected. Try again in a minute.";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_expert_and_the_admin_are_named_by_the_server() {
        assert_eq!(
            Access::from_me(
                200,
                r#"{"sub":"auth0|1","tune":true,"appoint":false}"#,
                "auth0|1",
                "Ana"
            ),
            Access::Expert {
                name: "Ana".into(),
                admin: false
            }
        );
        assert_eq!(
            Access::from_me(
                200,
                r#"{"sub":"auth0|1","tune":true,"appoint":true}"#,
                "auth0|1",
                "Jim"
            ),
            Access::Expert {
                name: "Jim".into(),
                admin: true
            }
        );
    }

    #[test]
    fn forbidden_is_no_access_and_unauthorized_signs_in_again() {
        assert_eq!(
            Access::from_me(403, "", "a", "A"),
            Access::NotAppointed { sub: "a".into() }
        );
        assert_eq!(Access::from_me(401, "", "a", "A"), Access::SignedOut);
    }

    #[test]
    fn anything_else_never_lets_anyone_in() {
        for (status, body) in [
            (200, "not json"),
            (200, "{}"),
            (200, r#"{"sub":"someone-else","tune":true}"#),
            (200, r#"{"sub":"auth0|1","tune":false,"appoint":true}"#),
            (500, ""),
            (503, r#"{"error":"the access list could not be read"}"#),
            (404, ""),
        ] {
            assert!(
                matches!(
                    Access::from_me(status, body, "auth0|1", "Jim"),
                    Access::Unavailable(_)
                ),
                "{status} {body}"
            );
        }
    }

    #[test]
    fn only_signed_in_people_can_sign_out() {
        assert!(Access::NotAppointed { sub: "a".into() }.signed_in());
        assert!(
            Access::Expert {
                name: "A".into(),
                admin: false
            }
            .signed_in()
        );
        assert!(!Access::SignedOut.signed_in());
        assert!(!Access::NotConfigured.signed_in());
        assert!(!Access::Unavailable(String::new()).signed_in());
    }
}
