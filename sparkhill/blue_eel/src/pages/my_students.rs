//! My students (sparkhill decision 0008 items 6 and 9), an educator's home:
//! the learners families share with them, and their programs
//! (`components/my_students.rs`).

use crate::Route;
use crate::components::learner_session::SessionState;
use crate::components::page_head::{self, PageHead};
use crate::components::sign_in_here::SignInHere;
use crate::grown_ups::{GrownUpsPart, Part};
use dioxus::prelude::*;

#[component]
pub fn MyStudents() -> Element {
    let state = use_context::<SessionState>();
    let token = (state.phase)().guardian_token().map(str::to_owned);
    rsx! {
        PageHead { head: page_head::MY_STUDENTS.head }
        div {
            class: "eel-page",
            h1 { id: "my-students-title", class: "eel-title", "My students" }
            if let Some(token) = token {
                GrownUpsPart { part: Part::MyStudents { token } }
            } else {
                SignInHere {
                    purpose: "A teacher's home: make programs of letters and words, try them, share them as a practice link, and invite families to share their learners. Sign in to see yours.",
                    back: Route::MyStudents {},
                }
            }
        }
    }
}
