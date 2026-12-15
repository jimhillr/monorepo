//! My learners (sparkhill decision 0007 item 2), a guardian's view: guardian
//! mode's learners, adding one and a second guardian
//! (`components/my_learners.rs`, decision 0006 item 13), once in the
//! session picker.

use crate::components::learner_session::{SessionState, guardian_sign_in};
use crate::components::my_learners::MyLearners as Learners;
use crate::components::page_head::{self, PageHead};
use dioxus::prelude::*;

const BUTTON: &str = "background-color: #0E7A80; color: white; border: none; padding: 12px; border-radius: 8px; font-size: 1.1rem; cursor: pointer;";

#[component]
pub fn MyLearners() -> Element {
    let state = use_context::<SessionState>();
    let token = (state.phase)().guardian_token().map(str::to_owned);
    rsx! {
        PageHead { head: page_head::MY_LEARNERS }
        // The view's own region is My learners' panel, named by its label.
        div {
            style: "max-width: 560px; margin: 0 auto; color: #072A40; display: flex; flex-direction: column; gap: 14px;",
            h1 { id: "my-learners-title", style: "margin: 0; color: #178CA4; font-size: 1.4rem;", "My learners" }
            if let Some(token) = token {
                Learners { token }
            } else {
                SignInFirst {}
            }
        }
    }
}

/// What a guardian's view says before the guardian has signed in.
#[component]
pub fn SignInFirst() -> Element {
    let state = use_context::<SessionState>();
    rsx! {
        p { style: "margin: 0;", "Sign in as a guardian to see your learners." }
        if (state.available)() && !(state.phase)().locked() {
            button { r#type: "button", style: BUTTON, onclick: move |_| guardian_sign_in(state.problem), "Guardian sign-in" }
        }
    }
}
