use crate::SettingsSaved;
use crate::components::focus_trap;
use crate::modes;
use crate::setup::{self, Setup};
use dioxus::document::eval;
use dioxus::prelude::*;

const FIELD_STYLE: &str = "font-size: 1.05rem; padding: 10px 12px; border: 2px solid #178CA4; border-radius: 8px; background: white; width: 100%; box-sizing: border-box;";
const LABEL_STYLE: &str =
    "display: flex; flex-direction: column; gap: 6px; color: #072A40; font-size: 1rem;";
const BUTTON_STYLE: &str = "font-size: 1.05rem; padding: 10px 16px; border-radius: 8px; border: 2px solid #178CA4; cursor: pointer;";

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
            class: "drawer-backdrop",
            style: "position: fixed; inset: 0; background: rgba(7, 42, 64, 0.35); z-index: 30;",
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
            style: "position: fixed; top: 50%; left: 50%; transform: translate(-50%, -50%); width: 420px; max-width: 92vw; max-height: 90vh; overflow-y: auto; background: #F9F7F0; border-radius: 12px; box-shadow: 0 4px 24px rgba(0,0,0,0.25); z-index: 40; padding: 20px; box-sizing: border-box; color: #072A40;",
            h2 { id: "setup-title", style: "margin: 0 0 8px; color: #178CA4; font-size: 1.3rem;", "Set up Blue Eel for a learner" }
            p { style: "margin: 0 0 12px;",
                "A domain expert's link sets how Blue Eel checks and shows letters. The choices are kept on this device for the learner you pick, and nothing is sent anywhere."
            }
            ul { style: "margin: 0 0 16px; padding-left: 20px; display: flex; flex-direction: column; gap: 6px;",
                for (mode, choice) in current.choices.iter().copied() {
                    li { key: "{mode.key}",
                        b { "{mode.name}: {modes::choice_label(mode, choice)}" }
                        span { ". {modes::choice_description(mode, choice)}" }
                    }
                }
            }
            form {
                style: "display: flex; flex-direction: column; gap: 14px;",
                onsubmit: save,
                label {
                    style: LABEL_STYLE,
                    "Which learner?"
                    select {
                        name: "learner",
                        style: FIELD_STYLE,
                        onchange: move |e| picked.set(e.value()),
                        for name in learners() {
                            option { key: "{name}", value: "{name}", selected: picked() == name, "{name}" }
                        }
                        option { value: NEW_LEARNER, selected: picked() == NEW_LEARNER, "Someone new" }
                    }
                }
                if picked() == NEW_LEARNER {
                    label {
                        style: LABEL_STYLE,
                        "New learner's name"
                        input {
                            r#type: "text",
                            name: "new-learner",
                            autocomplete: "off",
                            maxlength: 40,
                            value: "{typed}",
                            style: FIELD_STYLE,
                            oninput: move |e| typed.set(e.value()),
                        }
                    }
                }
                div { style: "display: flex; gap: 10px; flex-wrap: wrap;",
                    button {
                        r#type: "submit",
                        disabled: learner.is_empty(),
                        style: "{BUTTON_STYLE} background: #178CA4; color: white;",
                        if learner.is_empty() { "Save" } else { "Save for {learner}" }
                    }
                    button {
                        r#type: "button",
                        style: "{BUTTON_STYLE} background: white; color: #072A40;",
                        onclick: move |_| close(),
                        "Not now"
                    }
                }
            }
        }
    }
}
