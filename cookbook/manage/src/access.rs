//! Who may use the app. The app asks its own server, `GET /api/me` with the
//! curator's Auth0 access token; the server checks the token and the
//! `manage:cookbook` permission. The page only shows what the server said:
//! the server, not this code, is what keeps everyone else out.

use serde::Deserialize;

/// Where the app stands with the person using it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Access {
    /// The Auth0 application for this app isn't set up yet (no client ID).
    NotConfigured,
    /// Nobody is signed in.
    SignedOut,
    /// Signed in, and the server says they are a curator.
    Curator { name: String },
    /// Signed in, but the server says they may not use the app. `sub` is
    /// their Auth0 user ID, which a new curator sends Jim so the `infra`
    /// auth0 stack can give them the role.
    NotCurator { sub: String },
    /// Sign-in or the server failed; the words say what to do.
    Unavailable(String),
}

/// What `/api/me` answers a curator: their Auth0 user ID, which shows the
/// server checked this very token.
#[derive(Debug, Deserialize)]
struct Me {
    sub: String,
}

impl Access {
    /// What the server's answer to `GET /api/me` means, for the signed-in
    /// user `sub` called `name` (both from their ID token).
    #[must_use]
    pub fn from_me(status: u16, body: &str, sub: &str, name: &str) -> Access {
        match status {
            200 => match serde_json::from_str::<Me>(body) {
                // The token the server checked must be this user's.
                Ok(me) if me.sub == sub => Access::Curator { name: name.into() },
                _ => Access::Unavailable(UNEXPECTED.into()),
            },
            // The token was missing, expired or not ours: sign in again.
            401 => Access::SignedOut,
            403 => Access::NotCurator { sub: sub.into() },
            _ => Access::Unavailable(UNEXPECTED.into()),
        }
    }
}

const UNEXPECTED: &str =
    "The management app's server didn't answer as expected. Try again in a minute.";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_curator_is_named_by_the_server() {
        assert_eq!(
            Access::from_me(200, r#"{"sub":"auth0|1"}"#, "auth0|1", "Jim"),
            Access::Curator { name: "Jim".into() }
        );
    }

    #[test]
    fn forbidden_is_not_a_curator_and_unauthorized_signs_in_again() {
        assert_eq!(
            Access::from_me(403, "", "a", "A"),
            Access::NotCurator { sub: "a".into() }
        );
        assert_eq!(Access::from_me(401, "", "a", "A"), Access::SignedOut);
    }

    #[test]
    fn anything_else_never_lets_anyone_in() {
        for (status, body) in [
            (200, "not json"),
            (200, "{}"),
            (200, r#"{"sub":"someone-else"}"#),
            (500, ""),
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
}
