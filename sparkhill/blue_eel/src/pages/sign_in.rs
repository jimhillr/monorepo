//! Sign in (sparkhill decision 0007 item 3, decision 0008 item 3): one
//! button, **Sign in or create an account**, for every grown-up. Nobody
//! picks a role before signing in: afterwards the API Worker says which
//! roles the account holds (`crate::account`), and a new account is asked
//! what brings it here on the welcome page.

use crate::Route;
use crate::components::learner_session::{SessionState, sign_in};
use crate::components::page_head::{self, PageHead};
use dioxus::prelude::*;

const BUTTON: &str = "background-color: #0E7A80; color: white; border: none; padding: 12px 14px; border-radius: 8px; font-size: 1.05rem; cursor: pointer; text-align: center; text-decoration: none; display: flex; align-items: center; justify-content: center; min-height: 44px; box-sizing: border-box;";
const LIST: &str =
    "margin: 0; padding-left: 20px; display: flex; flex-direction: column; gap: 6px;";

/// What an account adds, one line per grown-up (decision 0008 item 2).
pub const ADDS: [(&str, &str); 3] = [
    (
        "Parents and guardians",
        "add your learners, start a timed session that keeps the tablet on practice, and choose who sees their progress.",
    ),
    (
        "Educators",
        "make a practice program for a class and share it as a link.",
    ),
    (
        "Reading and handwriting experts",
        "ask to join Blue Eel's experts and review the practice families share with you.",
    ),
];

#[component]
pub fn SignIn() -> Element {
    let state = use_context::<SessionState>();
    let locked = (state.phase)().locked();
    // Who is signed in on this page load, by their verified email if any.
    let signed_in = (state.account)().map(|a| a.name());
    rsx! {
        PageHead { head: page_head::SIGN_IN }
        section {
            "aria-labelledby": "sign-in-title",
            style: "max-width: 560px; margin: 0 auto; color: #072A40; display: flex; flex-direction: column; gap: 14px;",
            h1 { id: "sign-in-title", style: "margin: 0; color: #178CA4; font-size: 1.4rem;", "Sign in" }
            p { style: "margin: 0;",
                "Practice is free on this device with no account. An account adds more for grown-ups:"
            }
            ul { style: LIST,
                for (who, what) in ADDS {
                    li { strong { "{who}: " } "{what}" }
                }
            }
            if let Some(name) = signed_in {
                p { role: "status", style: "margin: 0;",
                    if name.is_empty() { "You're signed in." } else { "You're signed in as {name}." }
                }
                Link { to: Route::Welcome {}, style: BUTTON, "Add a role" }
            } else if !locked {
                button {
                    r#type: "button",
                    style: BUTTON,
                    onclick: move |_| sign_in(state.problem, "/"),
                    "Sign in or create an account"
                }
                p { style: "margin: 0; font-size: 0.9rem;",
                    "One sign-in for every grown-up, with your jimhillr account. Learners never sign in: they practice on this device as guests, or in a session a guardian starts."
                }
            }
            p { style: "margin: 0; font-size: 0.9rem;",
                Link { to: Route::Privacy {}, class: "text-link", "What Blue Eel keeps (privacy)" }
            }
        }
    }
}
