//! A role's page opened signed out (sparkhill decision 0008 item 9): what
//! the page is for and one **Sign in** button, which comes back to this
//! page. The same sign-in serves every grown-up and makes an account for
//! someone new; the account then says which roles they hold.

use crate::Route;
use crate::components::learner_session::{SessionState, sign_in};
use dioxus::prelude::*;

const BUTTON: &str = "background-color: #0E7A80; color: white; border: none; padding: 12px; border-radius: 8px; font-size: 1.1rem; cursor: pointer; min-height: 44px;";

/// `purpose` says what the page is for; Sign in comes back to `back`.
#[component]
pub fn SignInHere(purpose: String, back: Route) -> Element {
    let state = use_context::<SessionState>();
    if (state.phase)().locked() {
        return rsx! {};
    }
    let back = back.to_string();
    rsx! {
        p { class: "sign-in-here", style: "margin: 0;", "{purpose}" }
        button {
            r#type: "button",
            style: BUTTON,
            onclick: move |_| sign_in(state.problem, &back),
            "Sign in"
        }
        p { style: "margin: 0; font-size: 0.9rem; color: #3D5A6C;",
            "No account yet? The same button makes one, free."
        }
    }
}
