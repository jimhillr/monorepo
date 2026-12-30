//! **Forget this learner** on the Practice settings page: removes the
//! learner's name and practice from this device (`forget.rs`) after the
//! adult confirms.

use crate::forget;
use crate::progress::DEFAULT_LEARNER;
use dioxus::document::eval;
use dioxus::prelude::*;

/// What the section forgets, in words: `learner` by name, or the practice of
/// someone who never typed one, whose key (`progress::DEFAULT_LEARNER`) reads
/// as a name nobody chose.
fn shown(learner: &str) -> &str {
    if learner == DEFAULT_LEARNER {
        "this device's practice"
    } else {
        learner
    }
}

/// What the page says once `learner` is forgotten.
#[must_use]
pub fn forgotten(learner: &str) -> String {
    if learner == DEFAULT_LEARNER {
        "This device's practice was forgotten.".to_owned()
    } else {
        format!("{learner} was forgotten on this device.")
    }
}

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

    let shown = shown(&learner);
    let (removes, asks) = if learner == DEFAULT_LEARNER {
        (
            "Removes this device's practice: the progress, the place in the course and any expert's setup.".to_owned(),
            "Forget this device's practice? It can't be brought back.".to_owned(),
        )
    } else {
        (
            format!(
                "Removes {learner}'s name and practice from this device: their progress, their place in the course and any expert's setup."
            ),
            format!("Forget {learner} on this device? Their practice can't be brought back."),
        )
    };
    rsx! {
        section {
            "aria-labelledby": "forget-learner-title",
            class: "forget-learner",
            h2 { id: "forget-learner-title", class: "eel-heading eel-end-8", "Forget this learner" }
            p {
                class: "eel-plain eel-end-12",
                "{removes}"
            }
            if asking() {
                p {
                    class: "eel-strong eel-end-12",
                    "{asks}"
                }
                div {
                    class: "eel-row eel-gap-12",
                    button {
                        r#type: "button",
                        disabled: busy(),
                        class: "eel-button-danger eel-button-danger-2",
                        onclick: forget_now,
                        "Yes, forget {shown}"
                    }
                    button {
                        r#type: "button",
                        autofocus: true,
                        disabled: busy(),
                        class: "eel-button-edge",
                        onclick: move |_| asking.set(false),
                        "Keep {shown}"
                    }
                }
            } else {
                button {
                    r#type: "button",
                    class: "eel-button-edge eel-button-edge-danger",
                    onclick: move |_| asking.set(true),
                    "Forget {shown}"
                }
            }
        }
    }
}
