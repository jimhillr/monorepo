//! Create a free account: the sign-in page (`pages/sign_in.rs`) for someone
//! who asked for a new account. It says what one adds, and its button opens
//! the sign-up form, where Sign in's opens the log-in form.

use crate::Route;
use crate::components::learner_session::{SessionState, create_account};
use crate::components::page_head::{self, PageHead};
use crate::pages::sign_in::{Adds, Privacy, SignedIn};
use dioxus::prelude::*;

#[component]
pub fn CreateAccount() -> Element {
    let state = use_context::<SessionState>();
    let locked = (state.phase)().locked();
    rsx! {
        PageHead { head: page_head::CREATE_ACCOUNT }
        section {
            class: "eel-page",
            "aria-labelledby": "create-account-title",
            h1 { id: "create-account-title", class: "eel-title", "Create a free account" }
            Adds {}
            if (state.account)().is_some() {
                SignedIn {}
            } else if !locked {
                button {
                    r#type: "button",
                    class: "eel-button eel-button-4",
                    onclick: move |_| create_account(state.problem),
                    "Create an account"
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
