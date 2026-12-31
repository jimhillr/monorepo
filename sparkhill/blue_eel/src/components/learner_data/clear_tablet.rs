//! **Clear from this tablet**, on a learner's Data page and beside a
//! learner shared with an educator, on My students (`components/students.rs`):
//! removes what this browser keeps for the learner (`forget.rs`) without
//! deleting them, after the guardian or teacher confirms. Nothing is sent.

use crate::forget;
use dioxus::document::eval;
use dioxus::prelude::*;

/// What clearing said it did: `removed` is how many keys went.
fn done_words(nickname: &str, removed: &str) -> String {
    match removed.parse::<usize>() {
        Ok(n) if n > 0 => format!("{nickname}'s practice is cleared from this tablet."),
        _ => format!("This tablet keeps nothing for {nickname}."),
    }
}

/// The button and its question, for the learner with ID `id`.
#[component]
pub fn ClearTablet(id: String, nickname: String, busy: bool) -> Element {
    let mut asking = use_signal(|| false);
    let mut done = use_signal(|| None::<String>);
    let name = nickname.clone();
    let clear = move |_| {
        let (id, name) = (id.clone(), name.clone());
        spawn(async move {
            let removed = eval(&forget::clear_js(&id))
                .join::<String>()
                .await
                .unwrap_or_default();
            asking.set(false);
            done.set(Some(done_words(&name, &removed)));
        });
    };
    rsx! {
        if let Some(words) = done() {
            p { role: "status", class: "eel-note", "{words}" }
        }
        if asking() {
            p { role: "alert", class: "eel-strong",
                "Clear {nickname} from this tablet? Their progress, place, expert's setup and last session's choices here can't be brought back. {nickname} stays on your list, and other tablets keep what they have."
            }
            div { class: "eel-row",
                button { r#type: "button", class: "eel-button-danger", disabled: busy, onclick: clear, "Yes, clear {nickname}" }
                button { r#type: "button", class: "eel-button-quiet", onclick: move |_| asking.set(false), "Keep it" }
            }
        } else {
            button {
                r#type: "button",
                class: "eel-button-quiet",
                disabled: busy,
                onclick: move |_| {
                    done.set(None);
                    asking.set(true);
                },
                "Clear {nickname} from this tablet…"
            }
        }
    }
}
