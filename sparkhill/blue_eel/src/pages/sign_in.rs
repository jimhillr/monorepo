//! Sign in (sparkhill decision 0007 item 3, decision 0008 item 3): one
//! button, **Sign in**, for every grown-up. Nobody
//! picks a role before signing in: afterwards the API Worker says which
//! roles the account holds (`crate::account`), and a new account is asked
//! what brings it here on the welcome page. Create a free account has a
//! page of its own (`pages/create_account.rs`), made of the same parts,
//! which asks the person's age first.

use crate::Route;
use crate::components::learner_session::{SessionState, sign_in};
use crate::components::page_head::{self, PageHead};
use dioxus::prelude::*;

/// What an account adds, one line per grown-up (decision 0008 item 2).
pub const ADDS: [(&str, &str); 3] = [
    (
        "Parents and guardians",
        "add your learners, start a timed session that keeps the tablet on practice, and choose who sees their progress.",
    ),
    (
        "Educators",
        "make a practice program for your students and share it as a link.",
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
    rsx! {
        PageHead { head: page_head::SIGN_IN.head }
        section {
            class: "eel-page",
            "aria-labelledby": "sign-in-title",
            h1 { id: "sign-in-title", class: "eel-title", "Sign in" }
            Adds {}
            if (state.account)().is_some() {
                SignedIn {}
            } else if !locked {
                button {
                    r#type: "button",
                    class: "eel-button eel-button-4",
                    onclick: move |_| sign_in(state.problem, "/"),
                    "Sign in"
                }
                p { class: "eel-plain eel-small",
                    "One sign-in for every grown-up, with your jimhillr account. Learners never sign in: they practice on this device as guests, or in a session a guardian starts."
                }
                p { class: "eel-plain eel-small",
                    "No account yet? "
                    Link { to: Route::CreateAccount {}, class: "text-link", "Create one, free" }
                }
            }
            Privacy {}
        }
    }
}

/// What an account adds, for each grown-up.
#[component]
pub fn Adds() -> Element {
    rsx! {
        p { class: "eel-plain",
            "Practice is free on this device with no account. An account adds more for grown-ups:"
        }
        ul { class: "eel-plain eel-indent eel-stack eel-gap-6",
            for (who, what) in ADDS {
                li { strong { "{who}: " } "{what}" }
            }
        }
    }
}

/// Who is signed in on this page load, by their verified email if any.
#[component]
pub fn SignedIn() -> Element {
    let state = use_context::<SessionState>();
    let name = (state.account)().map(|a| a.name()).unwrap_or_default();
    rsx! {
        p { role: "status", class: "eel-plain",
            if name.is_empty() { "You're signed in." } else { "You're signed in as {name}." }
        }
        Link { to: Route::Welcome {}, class: "eel-button eel-button-4", "Add a role" }
    }
}

#[component]
pub fn Privacy() -> Element {
    rsx! {
        p { class: "eel-plain eel-small",
            Link { to: Route::Privacy {}, class: "text-link", "What Blue Eel keeps (privacy)" }
        }
    }
}
