//! Where the person at `/admin` stands, from the live Worker's answer to
//! "who am I" (`GET /api/me`, `../live/src/staff.rs`) or from a sign-in that
//! didn't finish.

use auth_sdk::provider::AuthError;
use auth_sdk_access_ui::wire::HistoryLine;
use auth_sdk_access_ui::wire::sign_in::{AUTH0_BLOCKED, Outcome, Refusals, outcome};
use serde::Deserialize;

/// The signed-in person's access token, for the pages that call the Worker.
/// Kept in memory only, and its `Debug` never shows it.
#[derive(Clone, PartialEq, Eq)]
pub struct Token(pub String);

impl std::fmt::Debug for Token {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Token(..)")
    }
}

/// What `GET /api/me` says about the account.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct Me {
    /// The email they signed in with, to show who they are here as.
    pub email: Option<String>,
    /// Whether they are an admin.
    pub appoint: bool,
    /// How many people are asking for access (0 unless an admin).
    #[serde(default)]
    pub waiting: usize,
    /// Who became or stopped being an admin lately (empty unless an admin).
    #[serde(default)]
    pub admin_changes: Vec<HistoryLine>,
}

/// Where the person stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Standing {
    /// Signing in or asking the Worker.
    Loading,
    SignedOut,
    /// The sign-in came back without an account.
    Stopped(Outcome),
    /// Signed in, and an admin.
    Admin {
        me: Me,
        token: Token,
    },
    /// Signed in, and not an admin.
    NoAccess {
        me: Me,
        token: Token,
    },
    /// Signed in, but the Worker didn't say who they are; the words say what
    /// to do.
    Unavailable(String),
}

impl Standing {
    #[must_use]
    pub fn signed_in(&self) -> bool {
        matches!(
            self,
            Self::Admin { .. } | Self::NoAccess { .. } | Self::Unavailable(_)
        )
    }

    /// The admin's token, for what only they may read.
    #[must_use]
    pub fn admin_token(&self) -> Option<Token> {
        match self {
            Self::Admin { token, .. } => Some(token.clone()),
            _ => None,
        }
    }

    /// What the Worker's answer to `GET /api/me` means for the holder of
    /// `token`.
    #[must_use]
    pub fn from_answer(status: u16, body: &str, token: Token) -> Self {
        match (status, serde_json::from_str::<Me>(body)) {
            (200, Ok(me)) if me.appoint => Self::Admin { me, token },
            (200, Ok(me)) => Self::NoAccess { me, token },
            (401, _) => Self::Unavailable(
                "Bear Down didn't accept this sign-in. Sign out, then sign in again.".into(),
            ),
            (429, _) => Self::Unavailable(
                "Too many tries in a row. Wait a minute, then reload the page.".into(),
            ),
            _ => Self::Unavailable(UNREADABLE.into()),
        }
    }
}

/// When the Worker's answer makes no sense or never comes.
pub const UNREADABLE: &str =
    "Bear Down couldn't check what you can do here. Try again in a minute.";

/// What the tenant's Post-Login Action says for an email that isn't
/// confirmed, word for word (a test below reads it in infra).
const NOT_YET_VERIFIED: &str = "Your jimhillr account's email isn't verified yet. Open the verification email we sent you (check spam), then sign in again.";

/// The refusals of a jimhillr account's sign-in.
const REFUSALS: Refusals = Refusals {
    unconfirmed: &[
        ("access_denied", NOT_YET_VERIFIED),
        ("access_denied", "email_not_confirmed"),
    ],
    blocked: &[AUTH0_BLOCKED],
};

/// How a sign-in that failed with `error` ended.
#[must_use]
pub fn stopped(error: &AuthError) -> Outcome {
    match error {
        AuthError::AuthorizationDenied(no) | AuthError::TokenRefused(no) => {
            let description = no.description.as_deref().unwrap_or_default();
            outcome(&REFUSALS, &no.code, description, false)
        }
        AuthError::CsrfValidationFailed | AuthError::MissingStateData(_) => Outcome::Elsewhere,
        AuthError::Unreachable(_)
        | AuthError::OidcDiscoveryFailed(_)
        | AuthError::HttpClientError(_) => Outcome::Unreachable,
        _ => Outcome::Other(None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use auth_sdk::provider::Refusal;

    fn token() -> Token {
        Token("t".into())
    }

    #[test]
    fn only_someone_the_worker_calls_an_admin_is_one() {
        let admin = r#"{"email":"a@example.com","appoint":true,"tester":true,"waiting":2,"admin_changes":[]}"#;
        assert!(matches!(
            Standing::from_answer(200, admin, token()),
            Standing::Admin { me, .. } if me.waiting == 2
        ));
        let nobody =
            r#"{"email":null,"appoint":false,"tester":false,"waiting":0,"admin_changes":[]}"#;
        assert!(matches!(
            Standing::from_answer(200, nobody, token()),
            Standing::NoAccess { .. }
        ));
        for (status, body) in [
            (200, "{}"),
            (200, "<html>"),
            (401, admin),
            (429, admin),
            (503, admin),
        ] {
            assert!(
                matches!(
                    Standing::from_answer(status, body, token()),
                    Standing::Unavailable(_)
                ),
                "{status} {body}"
            );
        }
    }

    #[test]
    fn a_sign_in_that_stopped_says_why() {
        let refusal = |code: &str, description: &str| Refusal {
            code: code.to_owned(),
            description: Some(description.to_owned()),
        };
        let denied = |code: &str, description: &str| {
            stopped(&AuthError::AuthorizationDenied(refusal(code, description)))
        };
        assert_eq!(denied("access_denied", "User cancelled"), Outcome::Left);
        assert_eq!(
            stopped(&AuthError::AuthorizationDenied("access_denied".into())),
            Outcome::Left
        );
        assert_eq!(
            denied("access_denied", NOT_YET_VERIFIED),
            Outcome::ConfirmEmail
        );
        assert_eq!(denied("unauthorized", "user is blocked"), Outcome::Blocked);
        assert_eq!(
            stopped(&AuthError::TokenRefused(refusal("invalid_grant", ""))),
            Outcome::Other(Some("invalid_grant".to_owned()))
        );
        assert_eq!(
            stopped(&AuthError::Unreachable(String::new())),
            Outcome::Unreachable
        );
        assert_eq!(
            stopped(&AuthError::CsrfValidationFailed),
            Outcome::Elsewhere
        );
        assert_eq!(
            stopped(&AuthError::OidcDiscoveryFailed(String::new())),
            Outcome::Unreachable
        );
        assert_eq!(stopped(&AuthError::Unknown), Outcome::Other(None));
    }

    /// Reworded in only one place, an unconfirmed email would read as
    /// "You left before signing in".
    #[test]
    fn the_sentence_is_the_one_the_action_sends() {
        let action = include_str!("../../../infra/src/stacks/auth0.rs");
        assert!(action.contains(&format!("\"{NOT_YET_VERIFIED}\"")));
    }

    #[test]
    fn the_token_never_shows_in_debug_output() {
        let standing = Standing::NoAccess {
            me: Me::default(),
            token: Token("secret-token".into()),
        };
        assert!(!format!("{standing:?}").contains("secret-token"));
    }
}
