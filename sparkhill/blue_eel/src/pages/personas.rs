//! The Personas page (`/personas`, `auth_sdk` decision 0007 item 5): the
//! admin and testers see Blue Eel as a guardian, a learner, a domain
//! expert or an educator, on the sample family only
//! (`../../authz/personas.toml`).

use crate::Route;
use crate::components::learner_session::SessionState;
use crate::components::page_head::{self, PageHead};
use crate::components::persona_bar::{refresh, url};
use crate::components::sign_in_here::SignInHere;
use auth_sdk_access_ui::ui::PersonasAdmin;
use dioxus::prelude::*;

/// What the page says to an account that may not use personas.
pub const NOT_FOR_YOU: &str =
    "Only Blue Eel's admin, and the testers the admin names on the Experts page, can use personas.";

#[component]
pub fn Personas() -> Element {
    let state = use_context::<SessionState>();
    let account = (state.account)();
    rsx! {
        PageHead { head: page_head::PERSONAS }
        div {
            style: "max-width: 720px; margin: 0 auto; color: #072A40;",
            match account {
                Some(account) if account.personas => {
                    let token = account.token.0.clone();
                    let again = token.clone();
                    rsx! {
                        PersonasAdmin {
                            url: url(),
                            token,
                            on_change: move |_| refresh(state, again.clone()),
                        }
                    }
                }
                Some(_) => rsx! {
                    h1 { style: "color: #178CA4; font-size: 1.4rem;", "Personas" }
                    p { {NOT_FOR_YOU} }
                },
                None => rsx! {
                    h1 { style: "color: #178CA4; font-size: 1.4rem;", "Personas" }
                    SignInHere {
                        purpose: "See Blue Eel as a guardian, a learner, an expert or an educator would, on sample data only. For Blue Eel's admin and testers. Sign in to pick one.",
                        back: Route::Personas {},
                    }
                },
            }
        }
    }
}
