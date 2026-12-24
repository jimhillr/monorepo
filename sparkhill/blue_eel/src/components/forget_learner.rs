//! **Forget this learner** on the Practice settings page: removes the
//! learner's name and practice from this device (`forget.rs`) after the
//! adult confirms.

use crate::forget;
use dioxus::document::eval;
use dioxus::prelude::*;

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
            class: "forget-learner",
            h2 { id: "forget-learner-title", class: "eel-heading eel-end-8", "Forget this learner" }
            p {
                class: "eel-plain eel-end-12",
                "Removes {learner}'s name and practice from this device: their progress, their place in the course and any expert's setup."
            }
            if asking() {
                p {
                    class: "eel-strong eel-end-12",
                    "Forget {learner} on this device? Their practice can't be brought back."
                }
                div {
                    class: "eel-row eel-gap-12",
                    button {
                        r#type: "button",
                        disabled: busy(),
                        class: "eel-button-danger eel-button-danger-2",
                        onclick: forget_now,
                        "Yes, forget {learner}"
                    }
                    button {
                        r#type: "button",
                        autofocus: true,
                        disabled: busy(),
                        class: "eel-button-edge",
                        onclick: move |_| asking.set(false),
                        "Keep {learner}"
                    }
                }
            } else {
                button {
                    r#type: "button",
                    class: "eel-button-edge eel-button-edge-danger",
                    onclick: move |_| asking.set(true),
                    "Forget {learner}"
                }
            }
        }
    }
}
