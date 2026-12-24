//! Data (sparkhill decision 0007 item 2, decision 0006 item 7), a
//! guardian's view: everything kept about each learner, with export,
//! correct, pause and delete (`components/learner_data.rs`).

use crate::Route;
use crate::components::learner_session::SessionState;
use crate::components::page_head::{self, PageHead};
use crate::components::sign_in_here::SignInHere;
use crate::grown_ups::{GrownUpsPart, Part};
use dioxus::prelude::*;

#[component]
pub fn Data() -> Element {
    let state = use_context::<SessionState>();
    let token = (state.phase)().guardian_token().map(str::to_owned);
    rsx! {
        PageHead { head: page_head::DATA }
        div {
            style: "max-width: 560px; margin: 0 auto; color: #072A40; display: flex; flex-direction: column; gap: 14px;",
            h1 { id: "data-title", style: "margin: 0; color: #178CA4; font-size: 1.4rem;", "Data" }
            if let Some(token) = token {
                GrownUpsPart { part: Part::Data { token } }
            } else {
                SignInHere {
                    purpose: "Everything Blue Eel keeps about the learners you look after: see it, save a copy, correct it, pause it or delete it. Sign in to see yours.",
                    back: Route::Data {},
                }
            }
        }
    }
}
