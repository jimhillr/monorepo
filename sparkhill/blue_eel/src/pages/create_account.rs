//! Create a free account: the sign-in page (`pages/sign_in.rs`) for someone
//! who asked for a new account. It says what one adds, and its button opens
//! the sign-up form, where Sign in's opens the log-in form. It asks what
//! year they were born first and turns away anyone too young, before an
//! email is asked for anywhere (`components/age.rs`).

use crate::Route;
use crate::components::age::{AskAge, TurnedAway, use_age};
use crate::components::learner_session::{SessionState, create_account};
use crate::components::page_head::{self, PageHead};
use crate::pages::sign_in::{Adds, Privacy, SignedIn};
use dioxus::prelude::*;

#[component]
pub fn CreateAccount() -> Element {
    let state = use_context::<SessionState>();
    let locked = (state.phase)().locked();
    let age = use_age();
    rsx! {
        PageHead { head: page_head::CREATE_ACCOUNT.head }
        section {
            class: "eel-page",
            "aria-labelledby": "create-account-title",
            h1 { id: "create-account-title", class: "eel-title", "Create a free account" }
            if !age.turned_away() {
                Adds {}
            }
            if (state.account)().is_some() {
                SignedIn {}
            } else if age.turned_away() {
                TurnedAway {}
            } else if !locked {
                AskAge {
                    button: "Create an account",
                    on_pass: move |year| create_account(state.problem, year, &age.back()),
                }
                p { class: "eel-plain eel-small",
                    "It is a jimhillr account, for grown-ups. Learners never need one: they practice on this device as guests, or in a session a guardian starts."
                }
                p { class: "eel-plain eel-small",
                    "Already have one? "
                    Link { to: Route::SignIn {}, class: "text-link", "Sign in" }
                }
            }
            Privacy {}
        }
    }
}
