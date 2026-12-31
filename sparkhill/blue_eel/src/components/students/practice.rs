//! **Start practice** for one student on the educator's own tablet
//! (sparkhill decision 0006 item 10): how long, then straight to the
//! learner's practice, on the program the educator set for them.

use super::{Begin, Desk};
use crate::grants::wire::Held;
use crate::learner_session::Learner;
use crate::pages::start_session::default_length;
use dioxus::prelude::*;

/// How long a session may be, in minutes, as the Worker's `LENGTHS`
/// (`../blue_eel_manage_worker/src/sessions/wire.rs`).
const LENGTHS: [u16; 4] = [15, 30, 45, 60];

/// Starting `held`'s practice, unless their guardian paused them.
#[component]
pub fn StartPractice(held: Held, desk: Desk) -> Element {
    let mut minutes = use_signal(|| default_length(&LENGTHS));
    let name = held.nickname.clone();
    if held.paused {
        return rsx! {
            p { class: "eel-note", "{name}'s guardian paused them, so they can't practice until the guardian resumes them." }
        };
    }
    let learner = Learner {
        id: held.learner.clone(),
        nickname: held.nickname.clone(),
        avatar: held.avatar.clone(),
    };
    rsx! {
        details { class: "student-practice",
            summary { class: "eel-summary", "Practice with {name}" }
            form { "aria-label": "Practice with {name}", class: "eel-stack",
                onsubmit: move |e: FormEvent| {
                    e.prevent_default();
                    desk.on_start.call(Begin { learner: learner.clone(), minutes: minutes() });
                },
                p { class: "eel-plain",
                    "This tablet opens on {name}'s practice and shows nothing of yours. When the time is up, Blue Eel signs you out."
                }
                fieldset { class: "eel-group eel-row eel-row-center",
                    legend { class: "eel-legend eel-legend-8", "How long?" }
                    for m in LENGTHS {
                        label { key: "{m}", class: "eel-choice",
                            input {
                                r#type: "radio",
                                name: "minutes-{held.id}",
                                value: "{m}",
                                aria_label: "{m} minutes",
                                checked: minutes() == m,
                                onchange: move |_| minutes.set(m),
                            }
                            "{m} minutes"
                        }
                    }
                }
                button { r#type: "submit", class: "eel-button", disabled: desk.busy, "Start {name}'s practice" }
            }
        }
    }
}
