//! Sign in (sparkhill decision 0007 item 3): where a guest's left bar and
//! the chip send a grown-up, in place of the Guardian sign-in that was at
//! the foot of the settings panel. A guardian signs in here; an expert or
//! the admin signs in on the experts' page.

use crate::Route;
use crate::components::learner_session::{SessionState, guardian_sign_in};
use crate::components::page_head::{self, PageHead};
use dioxus::prelude::*;

const CARD: &str = "border: 2px solid #0E7A80; border-radius: 8px; padding: 10px 12px 12px; display: flex; flex-direction: column; gap: 10px; color: #072A40;";
const BUTTON: &str = "background-color: #0E7A80; color: white; border: none; padding: 10px 14px; border-radius: 8px; font-size: 1rem; cursor: pointer; text-align: center; text-decoration: none; display: flex; align-items: center; justify-content: center; min-height: 44px; box-sizing: border-box;";

#[component]
pub fn SignIn() -> Element {
    let state = use_context::<SessionState>();
    let guardian = (state.available)() && !(state.phase)().locked();
    rsx! {
        PageHead { head: page_head::SIGN_IN }
        section {
            "aria-labelledby": "sign-in-title",
            style: "max-width: 560px; margin: 0 auto; color: #072A40; display: flex; flex-direction: column; gap: 14px;",
            h1 { id: "sign-in-title", style: "margin: 0; color: #178CA4; font-size: 1.4rem;", "Sign in" }
            p { style: "margin: 0;", "Learners never sign in: they practice on this device as guests, or in a session a guardian starts." }
            if guardian {
                section { class: "guardian-sign-in", "aria-label": "Guardian", style: CARD,
                    h2 { style: "margin: 0; color: #0E7A80; font-size: 1.1rem;", "Guardian" }
                    p { style: "margin: 0; font-size: 0.9rem;",
                        "Sign in with your jimhillr account to add your learners, share their practice with an expert, and start a session for a set time. Blue Eel signs you out when the time is up."
                    }
                    button { r#type: "button", style: BUTTON, onclick: move |_| guardian_sign_in(state.problem), "Guardian sign-in" }
                }
            }
            section { "aria-label": "Experts", style: CARD,
                h2 { style: "margin: 0; color: #0E7A80; font-size: 1.1rem;", "Experts" }
                p { style: "margin: 0; font-size: 0.9rem;", "For Blue Eel's domain experts and its admin." }
                Link { to: Route::Experts {}, style: BUTTON, "Expert sign-in" }
            }
            p { style: "margin: 0; font-size: 0.9rem;",
                Link { to: Route::Privacy {}, class: "text-link", "What Blue Eel keeps (privacy)" }
            }
        }
    }
}
