use crate::SettingsSaved;
use crate::components::focus_trap;
use crate::modes;
use crate::setup::{self, Setup};
use dioxus::document::eval;
use dioxus::prelude::*;

/// What the learner picker holds for a name that isn't on the device yet.
const NEW_LEARNER: &str = "";

/// The prompt a setup link opens (`setup.rs`, sparkhill decision 0004):
/// what the link sets, and which learner it is for. Saving keeps the
/// choices for that learner on this device; either way the link's
/// fragment is taken off the address. With no setup link it shows nothing.
#[component]
pub fn SetupPrompt() -> Element {
    let mut setup = use_signal(|| None::<Setup>);
    let mut learners = use_signal(Vec::<String>::new);
    let mut picked = use_signal(String::new);
    let mut typed = use_signal(String::new);
    let mut saved = use_context::<SettingsSaved>().0;

    // The address's fragment when Blue Eel opens, then each new one, for a
    // link opened in a tab Blue Eel is already in.
    use_future(move || async move {
        let mut read = setup::READ_FRAGMENT_JS;
        while let Ok(fragment) = eval(read).join::<String>().await {
            read = setup::NEXT_FRAGMENT_JS;
            let Some(found) = Setup::parse(&fragment) else {
                continue;
            };
            let known = eval(&setup::known_learners_js())
                .join::<String>()
                .await
                .unwrap_or_default();
            let known = setup::known_learners(&known);
            picked.set(known.first().cloned().unwrap_or_default());
            learners.set(known);
            setup.set(Some(found));
        }
    });

    let mut close = move || {
        eval(setup::CLEAR_FRAGMENT_JS);
        setup.set(None);
    };

    let Some(current) = setup() else {
        return rsx! {};
    };
    let learner = if picked() == NEW_LEARNER {
        typed().trim().to_string()
    } else {
        picked()
    };
    let save = {
        let current = current.clone();
        let learner = learner.clone();
        move |e: FormEvent| {
            e.prevent_default();
            if learner.is_empty() {
                return;
            }
            for js in setup::save_js(&current, &learner) {
                eval(&js);
            }
            saved += 1;
            close();
        }
    };

    rsx! {
        div {
            class: "drawer-backdrop setup-backdrop",
        }
        div {
            role: "dialog",
            aria_modal: "true",
            aria_labelledby: "setup-title",
            "data-trap": "setup",
            class: "setup-prompt",
            tabindex: "-1",
            onmounted: move |e| async move {
                let _ = e.set_focus(true).await;
            },
            onkeydown: move |e| focus_trap::on_key(&e, "setup", close),
            h2 { id: "setup-title", class: "eel-title eel-title-5 eel-end-8", "Set up Blue Eel for a learner" }
            p { class: "eel-plain eel-end-12",
                "A domain expert's link sets how Blue Eel checks and shows letters. The choices are kept on this device for the learner you pick, and nothing is sent anywhere."
            }
            ul { class: "eel-stack eel-gap-6 eel-plain eel-indent eel-end-16",
                for (mode, choice) in current.choices.iter().copied() {
                    li { key: "{mode.key}",
                        b { "{mode.name}: {modes::choice_label(mode, choice)}" }
                        span { ". {modes::choice_description(mode, choice)}" }
                    }
                }
            }
            form {
                class: "eel-stack eel-gap-14",
                onsubmit: save,
                label {
                    class: "eel-label",
                    "Which learner?"
                    select {
                        name: "learner",
                        class: "eel-input eel-input-2 eel-input-wide",
                        onchange: move |e| picked.set(e.value()),
                        for name in learners() {
                            option { key: "{name}", value: "{name}", selected: picked() == name, "{name}" }
                        }
                        option { value: NEW_LEARNER, selected: picked() == NEW_LEARNER, "Someone new" }
                    }
                }
                if picked() == NEW_LEARNER {
                    label {
                        class: "eel-label",
                        "New learner's name"
                        input {
                            r#type: "text",
                            name: "new-learner",
                            autocomplete: "off",
                            maxlength: 40,
                            value: "{typed}",
                            class: "eel-input eel-input-2 eel-input-wide",
                            oninput: move |e| typed.set(e.value()),
                        }
                    }
                }
                div { class: "eel-row eel-gap-10",
                    button {
                        r#type: "submit",
                        disabled: learner.is_empty(),
                        class: "eel-button-edge eel-button-edge-2 eel-button-edge-filled",
                        if learner.is_empty() { "Save" } else { "Save for {learner}" }
                    }
                    button {
                        r#type: "button",
                        class: "eel-button-edge eel-button-edge-2",
                        onclick: move |_| close(),
                        "Not now"
                    }
                }
            }
        }
    }
}
