//! The Practice settings page (sparkhill decision 0007 item 3), reached
//! from the left bar: what the right Settings panel held, as a view of its
//! own. Never during a learner session (decision 0006 item 4).

use crate::LastPractice;
use crate::components::learner_session::SessionState;
use crate::components::page_head::{self, PageHead};
use crate::components::settings_form::SettingsForm;
use crate::pages::help;
use dioxus::prelude::*;
use feedback_dioxus::HelpLink;

#[component]
pub fn PracticeSettings() -> Element {
    let locked = try_use_context::<SessionState>().is_some_and(|s| (s.phase)().locked());
    let last = try_use_context::<LastPractice>();
    let on_saved = move |()| {
        let back = last.map_or(crate::Route::Home {}, |l| (l.0)());
        navigator().push(back);
    };
    rsx! {
        PageHead { head: page_head::SETTINGS }
        section {
            "aria-labelledby": "practice-settings-title",
            style: "max-width: 560px; margin: 0 auto; color: #072A40;",
            div { style: "display: flex; align-items: center; justify-content: space-between; gap: 8px; margin: 0 0 16px;",
                h1 { id: "practice-settings-title", style: "margin: 0; color: #178CA4; font-size: 1.4rem;", "Practice settings" }
                if !locked {
                    // The guide's section on these settings, in the app.
                    HelpLink { to: help::at(help::HOW_TO_SET_UP_A_LEARNER).to_string(), label: "Setting up a learner" }
                }
            }
            if locked {
                p { "A learner is practicing. The settings open once the session on this device ends." }
            } else {
                SettingsForm { on_saved }
            }
        }
    }
}
