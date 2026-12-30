//! A role's page opened signed out (sparkhill decision 0008 item 9): what
//! the page is for and one **Sign in** button, which comes back to this
//! page. The same sign-in serves every grown-up; the account then says
//! which roles they hold. Someone new makes an account on a page of its own
//! (`pages/create_account.rs`), which asks their age first, and comes back
//! here too. A page a new account won't open doesn't offer to make one.

use crate::Route;
use crate::components::age::use_age;
use crate::components::learner_session::{SessionState, sign_in};
use dioxus::prelude::*;

/// `purpose` says what the page is for; Sign in comes back to `back`.
/// `anyone` is whether a new account can use the page.
#[component]
pub fn SignInHere(purpose: String, back: Route, #[props(default = true)] anyone: bool) -> Element {
    let state = use_context::<SessionState>();
    let age = use_age();
    if (state.phase)().locked() {
        return rsx! {};
    }
    let back = back.to_string();
    let new_comes_back = back.clone();
    rsx! {
        p { class: "sign-in-here eel-plain", "{purpose}" }
        button {
            r#type: "button",
            class: "eel-button eel-button-3",
            onclick: move |_| sign_in(state.problem, &back),
            "Sign in"
        }
        if anyone {
            p { class: "eel-note",
                "No account yet? "
                Link {
                    to: Route::CreateAccount {},
                    class: "text-link",
                    onclick: move |_| age.come_back_to(&new_comes_back),
                    "Create one, free"
                }
            }
        }
    }
}
