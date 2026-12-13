//! Who may use the app. The app asks its own server, `GET /api/me` with the
//! adult's Auth0 access token; the server checks the token, then Blue
//! Eel's access schema (`../authz/schema.zed`, sparkhill decision 0002).
//! The page only shows what the server said: the server, not this code, is
//! what keeps everyone else out.

use serde::Deserialize;

/// The signed-in adult's access token for the app's API, kept in memory
/// only, for the Experts page and the "no access" page to call the server
/// with. Its `Debug` never shows it.
#[derive(Clone, PartialEq, Eq)]
pub struct Token(pub String);

impl std::fmt::Debug for Token {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Token(..)")
    }
}

/// Where the app stands with the person using it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Access {
    /// The Auth0 application for this app isn't set up (no client ID).
    NotConfigured,
    /// Nobody is signed in.
    SignedOut,
    /// Signed in, and the server says they may review the letters
    /// (`tune`). `admin` is whether they may also appoint domain experts
    /// (`appoint`), and `waiting` how many people are asking for access
    /// (the admin only; 0 for an expert).
    Expert {
        name: String,
        admin: bool,
        waiting: usize,
        token: Token,
    },
    /// Signed in, but nobody has appointed them: the "no access" page, where
    /// they can ask the admin for access. `email` is the verified email
    /// from their ID token, only to show them who they would ask as.
    NotAppointed { email: Option<String>, token: Token },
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
    /// The admin only: how many people are asking for access.
    #[serde(default)]
    waiting: usize,
}

/// Who the ID token says is signed in, and their access token.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SignedIn {
    /// Their Auth0 user ID.
    pub sub: String,
    /// What the page calls them.
    pub name: String,
    /// Their email, when Auth0 says it is verified.
    pub email: Option<String>,
    pub token: Token,
}

impl Access {
    /// What the server's answer to `GET /api/me` means for `who`.
    #[must_use]
    pub fn from_me(status: u16, body: &str, who: SignedIn) -> Access {
        match status {
            200 => match serde_json::from_str::<Me>(body) {
                // The token the server checked must be this user's.
                Ok(me) if me.sub == who.sub && me.tune => Access::Expert {
                    name: who.name,
                    admin: me.appoint,
                    waiting: if me.appoint { me.waiting } else { 0 },
                    token: who.token,
                },
                _ => Access::Unavailable(UNEXPECTED.into()),
            },
            // Tokens live only in memory, so the app asks only right after
            // a sign-in: a refusal now is the server rejecting a fresh
            // token, and showing the sign-in page again would loop.
            401 => Access::Unavailable(REJECTED.into()),
            403 => Access::NotAppointed {
                email: who.email,
                token: who.token,
            },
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

const REJECTED: &str = "The management app's server didn't accept this sign-in. Tell Jim, so he can check the sign-in settings.";

impl Access {
    /// Auth0 refused the sign-in: `detail` is its `error` and
    /// `error_description`, such as `access_denied: ...`. It came in the
    /// address bar, so anyone could have written it: it is shown only as
    /// quoted text, cut short, and never as a link or markup.
    #[must_use]
    pub fn refused(detail: &str) -> Access {
        let detail: String = detail
            .chars()
            .filter(|c| !c.is_control())
            .take(REFUSAL_LIMIT)
            .collect();
        Access::Unavailable(format!(
            "Sign-in didn't finish. Auth0 said: \u{201c}{detail}\u{201d}. Tell Jim what it said."
        ))
    }
}

/// The most of Auth0's refusal the page shows.
const REFUSAL_LIMIT: usize = 160;

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub fn token() -> Token {
        Token("t".into())
    }

    fn who(sub: &str, name: &str) -> SignedIn {
        SignedIn {
            sub: sub.into(),
            name: name.into(),
            email: Some("ana@example.com".into()),
            token: token(),
        }
    }

    #[test]
    fn an_expert_and_the_admin_are_named_by_the_server() {
        assert_eq!(
            Access::from_me(
                200,
                r#"{"sub":"auth0|1","tune":true,"appoint":false}"#,
                who("auth0|1", "Ana")
            ),
            Access::Expert {
                name: "Ana".into(),
                admin: false,
                waiting: 0,
                token: token(),
            }
        );
        assert_eq!(
            Access::from_me(
                200,
                r#"{"sub":"auth0|1","tune":true,"appoint":true,"waiting":2}"#,
                who("auth0|1", "Jim")
            ),
            Access::Expert {
                name: "Jim".into(),
                admin: true,
                waiting: 2,
                token: token(),
            }
        );
    }

    #[test]
    fn only_the_admin_sees_a_waiting_count() {
        let Access::Expert { waiting, .. } = Access::from_me(
            200,
            r#"{"sub":"auth0|1","tune":true,"appoint":false,"waiting":3}"#,
            who("auth0|1", "Ana"),
        ) else {
            panic!("an expert");
        };
        assert_eq!(waiting, 0);
    }

    #[test]
    fn forbidden_is_the_no_access_page_and_unauthorized_never_loops_to_sign_in() {
        assert_eq!(
            Access::from_me(403, "", who("a", "A")),
            Access::NotAppointed {
                email: Some("ana@example.com".into()),
                token: token(),
            }
        );
        assert_eq!(
            Access::from_me(401, "", who("a", "A")),
            Access::Unavailable(REJECTED.into())
        );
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
                    Access::from_me(status, body, who("auth0|1", "Jim")),
                    Access::Unavailable(_)
                ),
                "{status} {body}"
            );
        }
    }

    #[test]
    fn the_token_never_shows_in_debug_output() {
        let access = Access::from_me(403, "", who("a", "A"));
        assert!(!format!("{access:?}").contains("\"t\""));
    }

    #[test]
    fn a_refusal_says_what_auth0_said_cut_short() {
        let Access::Unavailable(words) = Access::refused("access_denied: no MFA factor") else {
            panic!("a refusal is never signed in");
        };
        assert!(words.contains("\u{201c}access_denied: no MFA factor\u{201d}"));
        let Access::Unavailable(long) = Access::refused(&format!("x\n{}", "y".repeat(500))) else {
            panic!("a refusal is never signed in");
        };
        assert!(!long.contains('\n'));
        assert!(long.len() < REFUSAL_LIMIT + 100);
    }

    #[test]
    fn only_signed_in_people_can_sign_out() {
        assert!(
            Access::NotAppointed {
                email: None,
                token: token()
            }
            .signed_in()
        );
        assert!(
            Access::Expert {
                name: "A".into(),
                admin: false,
                waiting: 0,
                token: token(),
            }
            .signed_in()
        );
        assert!(!Access::SignedOut.signed_in());
        assert!(!Access::NotConfigured.signed_in());
        assert!(!Access::Unavailable(String::new()).signed_in());
    }
}
