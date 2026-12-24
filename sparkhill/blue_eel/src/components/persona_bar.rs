//! Personas in Blue Eel ([`auth_sdk` decision 0007](../../../../auth_sdk/docs/decisions/0007-per-user-flags-and-personas.md)
//! item 5): the banner on every page while the account has a persona on,
//! with **Stop**, and the account menu's switcher. Both read the account
//! again afterwards ([`read_account`]), since Blue Eel keeps it in memory
//! on this page load only. Stopping the learner persona ends its timed
//! session as any session ends: Blue Eel signs out.
//!
//! Blue Eel has no analytics or telemetry (SPRK-006), so there is nothing
//! to mark synthetic (`x-jimhillr-synthetic`).

use crate::account::LEARNER_PERSONA;
use crate::components::learner_session::{SessionState, finish, read_account};
use crate::grown_ups::{GrownUpsPart, Part};
use auth_sdk_access_ui::ui::{PersonaSwitcher, PersonasAdmin, stop_persona};
use auth_sdk_access_ui::wire::flags::{PERSONAS_PATH, banner_text};
use design_system_dioxus::PersonaBanner;
use dioxus::prelude::*;

/// The Worker's Personas route, on Blue Eel's API.
#[must_use]
pub fn url() -> String {
    crate::experts::api_url(PERSONAS_PATH)
}

/// The signed-in account's ID token, kept across a persona for Delete my
/// account.
fn id_token(state: SessionState) -> Option<String> {
    (state.account)()?.id_token.map(|t| t.0)
}

/// Which persona is on, and until when; empty for none. The page starts
/// afresh when it changes (`main.rs`).
#[must_use]
pub fn on_now(state: SessionState) -> String {
    (state.account)()
        .and_then(|a| a.persona)
        .map_or_else(String::new, |p| format!("{}-{}", p.key, p.expires_at))
}

/// Reads the account again with `token` and opens its home: after a
/// persona starts or stops. It outlives the page that asked, which goes
/// when the persona changes.
pub fn refresh(state: SessionState, token: String) {
    let tokens = (token, id_token(state));
    let experts = try_use_context::<crate::experts::ExpertState>();
    let nav = navigator();
    dioxus::core::spawn_forever(async move {
        read_account(state, experts, Some(nav), tokens, None).await;
    });
}

/// The banner, while the signed-in account has a persona on.
#[component]
pub fn PersonaBar() -> Element {
    let on = (use_context::<SessionState>().account)().is_some_and(|a| a.persona.is_some());
    rsx! {
        if on {
            GrownUpsPart { part: Part::PersonaBanner }
        }
    }
}

/// [`PersonaBar`]'s banner and its **Stop**.
#[component]
pub fn Banner() -> Element {
    let state = use_context::<SessionState>();
    let experts = try_use_context::<crate::experts::ExpertState>();
    let nav = navigator();
    let Some(account) = (state.account)() else {
        return rsx! {};
    };
    let Some(persona) = account.persona.clone() else {
        return rsx! {};
    };
    let token = account.token.0.clone();
    let learner = persona.key == LEARNER_PERSONA;
    rsx! {
        PersonaBanner {
            text: banner_text(&persona.name, persona.expires_at),
            on_stop: move |()| {
                let token = token.clone();
                spawn(async move {
                    let _ = stop_persona(&url(), &token).await;
                    if learner {
                        finish(state, experts, None).await;
                    } else {
                        read_account(state, experts, Some(nav), (token, id_token(state)), None).await;
                    }
                });
            },
        }
    }
}

/// The switcher for the account menu, for the admin and testers.
#[component]
pub fn Switcher(token: String) -> Element {
    let state = use_context::<SessionState>();
    let again = token.clone();
    rsx! {
        PersonaSwitcher {
            url: url(),
            token,
            on_change: move |_| refresh(state, again.clone()),
        }
    }
}

/// The Personas page's choices (`pages/personas.rs`).
#[component]
pub fn PersonasPanel(token: String) -> Element {
    let state = use_context::<SessionState>();
    let again = token.clone();
    rsx! {
        PersonasAdmin {
            url: url(),
            token,
            on_change: move |_| refresh(state, again.clone()),
        }
    }
}
