//! My class (sparkhill decision 0008 items 6 and 9), an educator's home:
//! their programs and the families who share with them
//! (`components/my_class.rs`).

use crate::Route;
use crate::components::learner_session::SessionState;
use crate::components::page_head::{self, PageHead};
use crate::components::sign_in_here::SignInHere;
use crate::grown_ups::{GrownUpsPart, Part};
use dioxus::prelude::*;

#[component]
pub fn MyClass() -> Element {
    let state = use_context::<SessionState>();
    let token = (state.phase)().guardian_token().map(str::to_owned);
    rsx! {
        PageHead { head: page_head::MY_CLASS }
        div {
            style: "max-width: 560px; margin: 0 auto; color: #072A40; display: flex; flex-direction: column; gap: 14px;",
            h1 { id: "my-class-title", style: "margin: 0; color: #178CA4; font-size: 1.4rem;", "My class" }
            if let Some(token) = token {
                GrownUpsPart { part: Part::MyClass { token } }
            } else {
                SignInHere {
                    purpose: "A teacher's home: make programs of letters and words, try them, share them as a practice link, and invite families to share their learners. Sign in to see yours.",
                    back: Route::MyClass {},
                }
            }
        }
    }
}
