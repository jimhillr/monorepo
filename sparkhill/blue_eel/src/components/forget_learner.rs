//! **Forget this learner** on the Practice settings page: removes the
//! learner's name and practice from this device (`forget.rs`) after the
//! adult confirms.

use crate::forget;
use dioxus::document::eval;
use dioxus::prelude::*;

const BUTTON_STYLE: &str =
    "min-height: 44px; padding: 10px 14px; border-radius: 8px; font-size: 1rem; cursor: pointer;";

#[component]
pub fn ForgetLearner(learner: String, on_forgot: EventHandler<String>) -> Element {
    let mut asking = use_signal(|| false);
    let mut busy = use_signal(|| false);

    let who = learner.clone();
    let forget_now = move |_| {
        let learner = who.clone();
        spawn(async move {
            busy.set(true);
            let _ = eval(&forget::forget_js(&learner)).join::<String>().await;
            busy.set(false);
            asking.set(false);
            on_forgot.call(learner);
        });
    };

    rsx! {
        section {
            "aria-labelledby": "forget-learner-title",
            style: "margin-top: 24px; padding-top: 16px; border-top: 1px solid #c9dde3;",
            h2 { id: "forget-learner-title", style: "margin: 0 0 8px; font-size: 1.1rem; color: #072A40;", "Forget this learner" }
            p {
                style: "margin: 0 0 12px;",
                "Removes {learner}'s name and practice from this device: their progress, their place in the course and any expert's setup."
            }
            if asking() {
                p {
                    style: "margin: 0 0 12px; font-weight: 600;",
                    "Forget {learner} on this device? Their practice can't be brought back."
                }
                div {
                    style: "display: flex; gap: 12px; flex-wrap: wrap;",
                    button {
                        r#type: "button",
                        disabled: busy(),
                        style: "{BUTTON_STYLE} background-color: #B3261E; color: white; border: none;",
                        onclick: forget_now,
                        "Yes, forget {learner}"
                    }
                    button {
                        r#type: "button",
                        autofocus: true,
                        disabled: busy(),
                        style: "{BUTTON_STYLE} background: white; color: #072A40; border: 2px solid #178CA4;",
                        onclick: move |_| asking.set(false),
                        "Keep {learner}"
                    }
                }
            } else {
                button {
                    r#type: "button",
                    style: "{BUTTON_STYLE} background: white; color: #B3261E; border: 2px solid #B3261E;",
                    onclick: move |_| asking.set(true),
                    "Forget {learner}"
                }
            }
        }
    }
}
