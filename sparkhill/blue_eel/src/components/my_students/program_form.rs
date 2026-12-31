//! **Make a program** (sparkhill decision 0008 item 6): a name, the
//! letters and words, and the technique, or the same form filled in to
//! change one. The Worker checks every field again
//! (`../blue_eel_manage_worker/src/programs/check.rs`).

use crate::programs::typed;
use crate::programs::wire::{MAX_PRACTICE, Program, ProgramsAction};
use dioxus::prelude::*;

/// The techniques a program may name, with the form's words for each.
pub const TECHNIQUES: [(&str, &str); 4] = [
    ("", "The learner's own"),
    ("Tracing", "Tracing"),
    ("Pattern", "Pattern"),
    ("Freeform", "Freeform"),
];

/// The form, empty to make a program, or filled in from `editing` to
/// change it. `title` heads it. A program made for one `learner` is set for
/// them at once.
#[component]
pub fn ProgramForm(
    title: String,
    editing: Option<Program>,
    #[props(default)] learner: Option<String>,
    busy: bool,
    on_action: EventHandler<ProgramsAction>,
    on_cancel: Option<EventHandler<()>>,
) -> Element {
    let start = editing.clone();
    let mut name = use_signal(|| start.as_ref().map(|p| p.name.clone()).unwrap_or_default());
    let mut words = use_signal(|| {
        start
            .as_ref()
            .map(|p| p.practice.join(", "))
            .unwrap_or_default()
    });
    let mut technique = use_signal(|| {
        start
            .as_ref()
            .map(|p| p.technique.clone())
            .unwrap_or_default()
    });
    let id = editing.as_ref().map(|p| p.id.clone());
    let button = if editing.is_some() {
        "Save the program"
    } else {
        "Make the program"
    };
    rsx! {
        form {
            class: "program-form eel-card",
            "aria-label": "{title}",
            onsubmit: move |e: FormEvent| {
                e.prevent_default();
                let practice = typed(&words());
                let action = match id.clone() {
                    Some(program) => ProgramsAction::Change { program, name: name(), practice, technique: technique() },
                    None => ProgramsAction::Make { name: name(), practice, technique: technique(), learner: learner.clone() },
                };
                on_action.call(action);
            },
            h3 { class: "eel-heading eel-heading-2", "{title}" }
            label { class: "eel-field",
                "Name"
                input {
                    r#type: "text",
                    name: "program-name",
                    maxlength: 40,
                    autocomplete: "off",
                    placeholder: "Week 1 letters",
                    class: "eel-input",
                    value: "{name}",
                    oninput: move |e| name.set(e.value()),
                }
            }
            label { class: "eel-field",
                "Letters and words"
                input {
                    r#type: "text",
                    name: "program-practice",
                    autocomplete: "off",
                    autocapitalize: "none",
                    spellcheck: "false",
                    placeholder: "b, d, p, bed",
                    class: "eel-input",
                    value: "{words}",
                    oninput: move |e| words.set(e.value()),
                }
            }
            p { class: "eel-note", "Separate them with commas or spaces: small letters, capitals or whole words, up to {MAX_PRACTICE}." }
            label { class: "eel-field",
                "Technique"
                select {
                    name: "program-technique",
                    class: "eel-input",
                    onchange: move |e| technique.set(e.value()),
                    for (value, words) in TECHNIQUES {
                        option { value, selected: technique() == value, "{words}" }
                    }
                }
            }
            div { class: "eel-row",
                button { r#type: "submit", class: "eel-button", disabled: busy, "{button}" }
                if let Some(cancel) = on_cancel {
                    button { r#type: "button", class: "eel-button-quiet", onclick: move |_| cancel.call(()), "Cancel" }
                }
            }
        }
    }
}
