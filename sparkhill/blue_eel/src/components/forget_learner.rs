//! **Forget this learner** on the Practice settings page: removes the
//! learner's name and practice from this device (`forget.rs`) after the
//! adult confirms. A learner sharing with an expert stops sharing first,
//! and nothing is forgotten if that fails, so what was shared can still be
//! deleted.

use crate::{forget, share};
use dioxus::document::eval;
use dioxus::prelude::*;

const BUTTON_STYLE: &str =
    "min-height: 44px; padding: 10px 14px; border-radius: 8px; font-size: 1rem; cursor: pointer;";

#[component]
pub fn ForgetLearner(learner: String, on_forgot: EventHandler<String>) -> Element {
    let mut asking = use_signal(|| false);
    let mut busy = use_signal(|| false);
    let mut problem = use_signal(|| None::<String>);
    let mut sharing = use_signal(|| false);

    let reading = learner.clone();
    use_future(move || {
        let learner = reading.clone();
        async move {
            if let Ok(answer) = eval(&forget::sharing_js(&learner)).join::<String>().await {
                sharing.set(answer == "true");
            }
        }
    });

    let who = learner.clone();
    let forget_now = move |_| {
        let learner = who.clone();
        spawn(async move {
            busy.set(true);
            problem.set(None);
            if sharing() {
                let answer = eval(&share::grants_js(&learner, Some(share::STOP)))
                    .join::<String>()
                    .await
                    .unwrap_or_default();
                if let Err(words) = share::read(&answer) {
                    problem.set(Some(format!(
                        "Sharing couldn't be stopped, so nothing was forgotten. {words}"
                    )));
                    busy.set(false);
                    return;
                }
            }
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
                    if sharing() {
                        " Sharing with experts stops first, and everything shared is deleted."
                    }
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
            if let Some(words) = problem() {
                p { role: "alert", style: "margin: 12px 0 0; color: #B3261E;", "{words}" }
            }
        }
    }
}
