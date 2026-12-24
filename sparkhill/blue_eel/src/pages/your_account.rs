//! Your account, for every role (`components/your_account.rs`): Delete my
//! account with 90 days to undo it (risk decision 0004), and Delete only my
//! Blue Eel data.

use crate::Route;
use crate::components::learner_session::SessionState;
use crate::components::page_head::{self, PageHead};
use crate::components::sign_in_here::SignInHere;
use crate::grown_ups::{GrownUpsPart, Part};
use dioxus::prelude::*;

#[component]
pub fn YourAccount() -> Element {
    let state = use_context::<SessionState>();
    rsx! {
        PageHead { head: page_head::YOUR_ACCOUNT }
        div {
            class: "your-account",
            style: "max-width: 560px; margin: 0 auto; display: flex; flex-direction: column; gap: 14px;",
            h1 { style: "margin: 0; font-size: 1.4rem;", "Your account" }
            if let Some(account) = (state.account)() {
                GrownUpsPart { part: Part::YourAccount { account } }
            } else {
                SignInHere {
                    purpose: "Delete your account, with 90 days to change your mind, or only what Blue Eel keeps about you. Sign in first, so we know it's yours.",
                    back: Route::YourAccount {},
                }
            }
        }
    }
}
