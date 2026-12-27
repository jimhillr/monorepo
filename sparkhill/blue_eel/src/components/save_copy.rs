//! **Save a copy** of everything Blue Eel keeps about the signed-in adult,
//! for a guardian, an educator and an expert alike (PRIV-205). The API
//! Worker builds the zip (`../blue_eel_manage_worker/src/closing/copy.rs`).

use crate::components::learner_data::{SAVE_FAILED, download_js, send};
use crate::guardian_mode::wire::{ExportFile, GuardianAction};
use dioxus::document::eval;
use dioxus::prelude::*;

/// A button named `label` that saves the zip for the adult with `token`,
/// and says what became of it.
#[component]
pub fn SaveCopy(token: String, label: String) -> Element {
    let mut busy = use_signal(|| false);
    let mut outcome = use_signal(|| None::<Result<String, String>>);
    let on_save = move |_| {
        let token = token.clone();
        spawn(async move {
            busy.set(true);
            outcome.set(None);
            outcome.set(Some(save(&token).await));
            busy.set(false);
        });
    };
    rsx! {
        div { class: "access access-account", aria_busy: if busy() { "true" } else { "false" },
            button { r#type: "button", disabled: busy(), onclick: on_save, "{label}" }
            match outcome() {
                Some(Ok(name)) => rsx! { p { role: "status", "Saved {name}." } },
                Some(Err(words)) => rsx! { p { class: "access-notice access-failed", role: "alert", "{words}" } },
                None => rsx! {},
            }
        }
    }
}

/// Saves the zip on this device: its file name, or why it couldn't.
async fn save(token: &str) -> Result<String, String> {
    let everything = GuardianAction::Export { learner: None };
    let file = send::<ExportFile>(token, Some(&everything)).await?;
    let done = eval(&download_js(&file)).join::<String>().await;
    if done.is_ok_and(|d| d == "saved") {
        Ok(file.file_name)
    } else {
        Err(SAVE_FAILED.to_owned())
    }
}
