//! What a person reads when a sign-in didn't finish (decision 0009 items 1
//! to 3): one of six outcomes, whoever runs the sign-in.
//!
//! What a provider sends for a blocked account or an email it hasn't
//! confirmed is its own, so the app says ([`Refusals`]).
//!
//! Only the code the provider sent picks the outcome. Its `error_description`
//! comes back in the page's address, so anybody could write one into a
//! link: it is compared with the few sentences the app knows and never shown,
//! returned or printed.

use serde::Deserialize;

/// The refusals that mean more than their code: each is an `error` and the
/// exact `error_description` beside it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Refusals {
    /// The account's email isn't confirmed yet.
    pub unconfirmed: &'static [(&'static str, &'static str)],
    /// The account is blocked.
    pub blocked: &'static [(&'static str, &'static str)],
}

/// What Auth0 sends for a blocked account, for [`Refusals::blocked`].
pub const AUTH0_BLOCKED: (&str, &str) = ("unauthorized", "user is blocked");

/// The longest code shown. A provider's are one or two dozen characters.
const LONGEST_CODE: usize = 40;

/// How a sign-in ended without an account, as the app saw it.
#[derive(Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Ended {
    /// The `error` the provider sent, on the way back or to the finishing request.
    pub code: String,
    /// The `error_description` beside it. Only ever compared.
    pub description: String,
    /// The finishing request threw: no answer came at all.
    pub threw: bool,
    /// The `state` that came back isn't the one this tab sent.
    pub elsewhere: bool,
}

/// Leaves the description out, so no log can show it.
impl std::fmt::Debug for Ended {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Ended")
            .field("code", &self.code)
            .field("threw", &self.threw)
            .field("elsewhere", &self.elsewhere)
            .finish_non_exhaustive()
    }
}

/// Why nobody is signed in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// The account's email isn't confirmed yet.
    ConfirmEmail,
    /// The account is blocked, such as one being erased.
    Blocked,
    /// They pressed Back or closed the page.
    Left,
    /// The sign-in began in another tab or on another device.
    Elsewhere,
    /// The network dropped while finishing.
    Unreachable,
    /// Anything else, with the code to tell us when it is one.
    Other(Option<String>),
}

/// `code` when it has the shape of a provider's: words of small letters
/// and digits joined by `_`, never a sentence or a web address.
fn shown_code(code: &str) -> Option<String> {
    let shaped = (1..=LONGEST_CODE).contains(&code.len())
        && code
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_');
    shaped.then(|| code.to_owned())
}

/// The outcome, by the app's `refusals`, for the `error` code, its `error_description` and whether
/// the finishing request threw. A `state` that doesn't match is
/// [`Outcome::Elsewhere`], whatever these say ([`Ended::outcome`]).
#[must_use]
pub fn outcome(refusals: &Refusals, code: &str, description: &str, threw: bool) -> Outcome {
    if threw {
        return Outcome::Unreachable;
    }
    let sent = (code, description);
    if refusals.unconfirmed.contains(&sent) {
        Outcome::ConfirmEmail
    } else if refusals.blocked.contains(&sent) {
        Outcome::Blocked
    } else if code == "access_denied" {
        Outcome::Left
    } else {
        Outcome::Other(shown_code(code))
    }
}

impl Ended {
    /// What to tell the person, by the app's `refusals`.
    #[must_use]
    pub fn outcome(&self, refusals: &Refusals) -> Outcome {
        if self.elsewhere {
            Outcome::Elsewhere
        } else {
            outcome(refusals, &self.code, &self.description, self.threw)
        }
    }
}

/// The second button of [`Outcome::Other`].
pub const GET_HELP: &str = "Get help";

impl Outcome {
    /// The label above the heading.
    #[must_use]
    pub fn label(&self) -> &'static str {
        match self {
            Self::ConfirmEmail => "Not signed in yet",
            _ => "Not signed in",
        }
    }

    #[must_use]
    pub fn heading(&self) -> &'static str {
        match self {
            Self::ConfirmEmail => "Confirm your email to carry on",
            Self::Blocked => "This account can't sign in",
            Self::Left => "You left before signing in",
            Self::Elsewhere => "That sign-in started somewhere else",
            Self::Unreachable => "We couldn't reach sign-in",
            Self::Other(_) => "Sign-in didn't finish",
        }
    }

    /// What it says under the heading. After [`Outcome::Other`]'s comes its
    /// code. `None` for [`Outcome::Blocked`]: only the app knows why it blocks
    /// accounts and who to ask.
    #[must_use]
    pub fn says(&self) -> Option<&'static str> {
        Some(match self {
            Self::ConfirmEmail => {
                "We sent a link to the address you signed up with. Open it, then sign in again. It may be in spam."
            }
            Self::Blocked => return None,
            Self::Left => "Nothing changed.",
            Self::Elsewhere => "Start it again from this page.",
            Self::Unreachable => {
                "Check the connection and try again. Nothing changed on your account."
            }
            Self::Other(Some(_)) => {
                "Nothing changed on your account. Try again, and if it keeps happening tell us this code:"
            }
            Self::Other(None) => {
                "Nothing changed on your account. Try again, and if it keeps happening tell us."
            }
        })
    }

    /// The main button. It signs in, except [`Outcome::Blocked`]'s, which
    /// goes back to the app.
    #[must_use]
    pub fn button(&self) -> &'static str {
        match self {
            Self::ConfirmEmail => "Sign in again",
            Self::Blocked => "Back to the app",
            Self::Left | Self::Elsewhere => "Sign in",
            Self::Unreachable | Self::Other(_) => "Try again",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const REFUSALS: Refusals = Refusals {
        unconfirmed: &[("access_denied", "confirm your email")],
        blocked: &[AUTH0_BLOCKED],
    };

    fn refused(code: &str, description: &str) -> Outcome {
        outcome(&REFUSALS, code, description, false)
    }

    #[test]
    fn an_unconfirmed_email_is_told_to_confirm_it() {
        let outcome = refused("access_denied", "confirm your email");
        assert_eq!(outcome, Outcome::ConfirmEmail);
        assert_eq!(outcome.heading(), "Confirm your email to carry on");
        assert_eq!(outcome.button(), "Sign in again");
    }

    #[test]
    fn a_blocked_account_is_told_so_and_not_to_check_the_connection() {
        let outcome = refused("unauthorized", "user is blocked");
        assert_eq!(outcome, Outcome::Blocked);
        assert_eq!(outcome.heading(), "This account can't sign in");
        // The app says why: this crate doesn't know.
        assert_eq!(outcome.says(), None);
        // Only the exact sentence: any other `unauthorized` isn't a block.
        for other in ["", "User is blocked.", "user is blocked, call 555"] {
            assert_eq!(
                refused("unauthorized", other),
                Outcome::Other(Some("unauthorized".into()))
            );
        }
    }

    #[test]
    fn leaving_before_finishing_changed_nothing() {
        let outcome = refused("access_denied", "User did not authorize the request");
        assert_eq!(outcome, Outcome::Left);
        assert_eq!(outcome.says(), Some("Nothing changed."));
    }

    #[test]
    fn a_state_that_does_not_match_started_somewhere_else() {
        // Whatever else came with it: a link can say anything.
        let ended = Ended {
            code: "unauthorized".into(),
            description: "user is blocked".into(),
            elsewhere: true,
            ..Ended::default()
        };
        let outcome = ended.outcome(&REFUSALS);
        assert_eq!(outcome, Outcome::Elsewhere);
        assert_eq!(outcome.button(), "Sign in");
    }

    #[test]
    fn only_a_request_that_threw_blames_the_connection() {
        assert_eq!(outcome(&REFUSALS, "", "", true), Outcome::Unreachable);
        for code in ["", "access_denied", "unauthorized", "server_error"] {
            let says = refused(code, "").says().unwrap_or_default();
            assert!(!says.contains("connection"), "{code}");
        }
    }

    #[test]
    fn anything_else_shows_the_providers_short_code() {
        for code in ["server_error", "invalid_grant", "http_502"] {
            assert_eq!(refused(code, "x"), Outcome::Other(Some(code.into())));
        }
        for not_a_code in ["", "Call 555 0100", "https://evil.example", "<b>"] {
            assert_eq!(refused(not_a_code, "x"), Outcome::Other(None));
        }
        assert_eq!(refused(&"a".repeat(41), ""), Outcome::Other(None));
    }

    #[test]
    fn the_description_is_never_kept_or_printed() {
        let ended: Ended = serde_json::from_str(
            r#"{"code":"server_error","description":"Call 555 0100","threw":false}"#,
        )
        .unwrap_or_default();
        let printed = format!("{ended:?} {:?}", ended.outcome(&REFUSALS));
        assert!(printed.contains("server_error"));
        assert!(!printed.contains("555"), "{printed}");
    }
}
