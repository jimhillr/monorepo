//! A sign-in that didn't finish (`auth_sdk` decision 0009 item 1): the
//! shared card that says what happened, in place of the page the sign-in
//! came back to, with Blue Eel's own ways on. It stays in the main
//! download, not in the grown-ups' part: one of the things it says is that
//! the connection dropped. What a jimhillr account's refusals look like and
//! why one is blocked is said here, not in `auth_sdk`, which is for any
//! sign-in provider (Jim, 2026-12-24). A learner in a session never sees it
//! (`learner_session::Boot::stopped`).

use crate::Route;
use crate::components::learner_session::{SessionState, sign_in};
use crate::learner_session::Stopped;
use auth_sdk_access_ui::ui::SignInStopped as Card;
use auth_sdk_access_ui::wire::sign_in::{AUTH0_BLOCKED, Outcome, Refusals};
use dioxus::prelude::*;

/// What the tenant's Post-Login Action says for an email that isn't
/// confirmed: `NOT_YET_VERIFIED` in `infra/src/stacks/auth0.rs`, word for
/// word (a test below reads it there).
const NOT_YET_VERIFIED: &str = "Your jimhillr account's email isn't verified yet. Open the verification email we sent you (check spam), then sign in again.";

/// The refusals of a jimhillr account's sign-in. `email_not_confirmed` is
/// what the Action will send in place of its sentence
/// (`infra/issues/first-sign-in-5-action-lets-unconfirmed-in.md`).
pub const REFUSALS: Refusals = Refusals {
    unconfirmed: &[
        ("access_denied", NOT_YET_VERIFIED),
        ("access_denied", "email_not_confirmed"),
    ],
    blocked: &[AUTH0_BLOCKED],
};

#[component]
pub fn SignInStopped(stopped: Stopped) -> Element {
    let state = use_context::<SessionState>();
    let mut showing = state.stopped;
    let nav = navigator();
    let Stopped { outcome, back } = stopped;
    // The card of a blocked account goes back to the app itself.
    let leaves = outcome == Outcome::Blocked;
    rsx! {
        Card {
            outcome,
            on_sign_in: move |()| sign_in(state.problem, &back),
            on_leave: move |()| showing.set(None),
            on_help: move |()| {
                nav.push(Route::AskForHelp {});
            },
            blocked: rsx! {
                "If you asked us to erase it, that is under way and can't be undone. In a few hours you can make a new account with the same address. If you didn't ask, write to "
                a { href: "mailto:privacy@jimhillr.com", "privacy@jimhillr.com" }
                "."
            },
            if !leaves {
                button {
                    r#type: "button",
                    onclick: move |_| showing.set(None),
                    "Carry on as a guest"
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use auth_sdk_access_ui::wire::sign_in::outcome;

    #[test]
    fn an_unconfirmed_email_is_known_by_either_refusal() {
        for description in [NOT_YET_VERIFIED, "email_not_confirmed"] {
            assert_eq!(
                outcome(&REFUSALS, "access_denied", description, false),
                Outcome::ConfirmEmail
            );
        }
    }

    /// Reworded in only one place, an unconfirmed email would read as
    /// "You left before signing in" again.
    #[test]
    fn the_sentence_is_the_one_the_action_sends() {
        let action = include_str!("../../../../infra/src/stacks/auth0.rs");
        assert!(action.contains(&format!("\"{NOT_YET_VERIFIED}\"")));
    }
}
