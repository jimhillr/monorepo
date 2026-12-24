//! My learners (sparkhill decision 0007 item 2), a guardian's view: guardian
//! mode's learners, adding one and a second guardian
//! (`components/my_learners.rs`, decision 0006 item 13), once in the
//! session picker.

use crate::Route;
use crate::components::learner_session::SessionState;
use crate::components::page_head::{self, PageHead};
use crate::components::sign_in_here::SignInHere;
use crate::grown_ups::{GrownUpsPart, Part};
use dioxus::prelude::*;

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
                GrownUpsPart { part: Part::MyLearners { token } }
            } else {
                SignInHere {
                    purpose: "A guardian's home: add your learners with a nickname and a picture, invite a second guardian, and start a timed session from here. Sign in to see yours.",
                    back: Route::MyLearners {},
                }
            }
        }
    }
}
