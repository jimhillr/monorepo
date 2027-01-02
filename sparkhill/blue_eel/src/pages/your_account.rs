//! Your account, for every role (`components/your_account.rs`): Save a copy
//! of everything, Delete my account with 90 days to undo it (risk decision
//! 0004), and Delete only my Blue Eel data.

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
        PageHead { head: page_head::YOUR_ACCOUNT.head }
        div {
            class: "your-account your-account-page",
            h1 { class: "eel-plain", "Your account" }
            // A learner who comes here with Back sees nothing of the adult's.
            if let Some(account) = (state.account)().filter(|_| !(state.phase)().locked()) {
                GrownUpsPart { part: Part::YourAccount { account: Box::new(account) } }
            } else {
                SignInHere {
                    purpose: "Save a copy of what Blue Eel keeps about you. Delete your account, with 90 days to change your mind, or only what Blue Eel keeps about you. Sign in first, so we know it's yours.",
                    back: Route::YourAccount {},
                }
            }
        }
    }
}
