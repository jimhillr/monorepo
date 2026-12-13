use crate::SettingsSaved;
use crate::components::focus_trap;
use crate::pairing::{self, Paired};
use crate::progress::{LEARNER_KEY, js_string, learner_name};
use crate::setup;
use dioxus::document::eval;
use dioxus::prelude::*;

const FIELD_STYLE: &str = "font-size: 1.05rem; padding: 10px 12px; border: 2px solid #178CA4; border-radius: 8px; background: white; width: 100%; box-sizing: border-box;";
const LABEL_STYLE: &str =
    "display: flex; flex-direction: column; gap: 6px; color: #072A40; font-size: 1rem;";
const BUTTON_STYLE: &str = "font-size: 1.05rem; padding: 10px 16px; border-radius: 8px; border: 2px solid #178CA4; cursor: pointer;";

/// What the learner picker holds for a name that isn't on the device yet.
const NEW_LEARNER: &str = "";

/// Where the prompt is.
#[derive(Clone, Debug, PartialEq)]
enum Step {
    /// Which learner on this device, before anything is sent.
    Pick,
    /// The code is on its way.
    Pairing,
    /// Paired: the learner's picture to tap.
    Paired(Paired),
    /// The Worker refused, or couldn't be reached.
    Failed(String),
}

/// The prompt a pairing link opens (`pairing.rs`, sparkhill decision 0006
/// item 4): which learner on this device the guardian's code is for, then
/// their picture to tap. Nothing is sent until the adult taps Pair; either
/// way the link's fragment is taken off the address. With no pairing link
/// it shows nothing.
#[component]
pub fn PairPrompt() -> Element {
    let mut code = use_signal(|| None::<String>);
    let mut learners = use_signal(Vec::<String>::new);
    let mut picked = use_signal(String::new);
    let mut typed = use_signal(String::new);
    let mut step = use_signal(|| Step::Pick);
    let mut saved = use_context::<SettingsSaved>().0;

    // The address's fragment when Blue Eel opens, then each new one.
    use_future(move || async move {
        let mut read = setup::READ_FRAGMENT_JS;
        while let Ok(fragment) = eval(read).join::<String>().await {
            read = setup::NEXT_FRAGMENT_JS;
            let Some(found) = pairing::parse(&fragment) else {
                continue;
            };
            // The code is used once: off the address before anything else.
            eval(setup::CLEAR_FRAGMENT_JS);
            let known = eval(&setup::known_learners_js())
                .join::<String>()
                .await
                .unwrap_or_default();
            let known = setup::known_learners(&known);
            picked.set(known.first().cloned().unwrap_or_default());
            learners.set(known);
            step.set(Step::Pick);
            code.set(Some(found));
        }
    });

    let mut close = move || code.set(None);

    let Some(current) = code() else {
        return rsx! {};
    };
    let learner = if picked() == NEW_LEARNER {
        typed().trim().to_string()
    } else {
        picked()
    };
    let pair = {
        let learner = learner.clone();
        move |e: FormEvent| {
            e.prevent_default();
            if learner.is_empty() {
                return;
            }
            let learner = learner_name(&learner);
            let js = pairing::pair_js(&learner, &current);
            step.set(Step::Pairing);
            spawn(async move {
                let answer = eval(&js).join::<String>().await.unwrap_or_default();
                step.set(match pairing::read(&answer) {
                    Ok(paired) => Step::Paired(paired),
                    Err(words) => Step::Failed(words),
                });
            });
        }
    };
    let start = {
        let learner = learner_name(&learner);
        move |_| {
            eval(&format!(
                "try {{ localStorage.setItem({}, {}); }} catch (e) {{}}",
                js_string(LEARNER_KEY),
                js_string(&learner)
            ));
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
            aria_labelledby: "pair-title",
            "data-trap": "pair",
            class: "pair-prompt",
            tabindex: "-1",
            onmounted: move |e| async move {
                let _ = e.set_focus(true).await;
            },
            onkeydown: move |e| focus_trap::on_key(&e, "pair", close),
            style: "position: fixed; top: 50%; left: 50%; transform: translate(-50%, -50%); width: 420px; max-width: 92vw; max-height: 90vh; overflow-y: auto; background: #F9F7F0; border-radius: 12px; box-shadow: 0 4px 24px rgba(0,0,0,0.25); z-index: 40; padding: 20px; box-sizing: border-box; color: #072A40;",
            match step() {
                Step::Paired(paired) => {
                    let picture = pairing::avatar(&paired.avatar);
                    let emoji = picture.map_or("", |a| a.emoji);
                    let label = picture.map_or("", |a| a.label);
                    rsx! {
                        h2 { id: "pair-title", style: "margin: 0 0 8px; color: #178CA4; font-size: 1.3rem;", "Hi, {paired.nickname}!" }
                        p { style: "margin: 0 0 16px;", "This tablet is paired. Tap your picture to start." }
                        button {
                            r#type: "button",
                            class: "pair-avatar",
                            "aria-label": "Start as {paired.nickname}, {label}",
                            style: "font-size: 4rem; line-height: 1; padding: 16px 24px; border-radius: 16px; border: 3px solid #178CA4; background: white; cursor: pointer; display: block; margin: 0 auto;",
                            onclick: start,
                            span { "aria-hidden": "true", "{emoji}" }
                        }
                    }
                }
                Step::Failed(words) => rsx! {
                    h2 { id: "pair-title", style: "margin: 0 0 8px; color: #178CA4; font-size: 1.3rem;", "This tablet isn't paired" }
                    p { role: "alert", style: "margin: 0 0 16px;", "{words}" }
                    button {
                        r#type: "button",
                        style: "{BUTTON_STYLE} background: white; color: #072A40;",
                        onclick: move |_| close(),
                        "Close"
                    }
                },
                Step::Pick | Step::Pairing => rsx! {
                    h2 { id: "pair-title", style: "margin: 0 0 8px; color: #178CA4; font-size: 1.3rem;", "Pair this tablet with a learner" }
                    p { style: "margin: 0 0 12px;",
                        "A guardian made this pairing code in Blue Eel's management app. Pairing sends the code and a random key this tablet keeps for the learner, and nothing else."
                    }
                    form {
                        style: "display: flex; flex-direction: column; gap: 14px;",
                        onsubmit: pair,
                        label {
                            style: LABEL_STYLE,
                            "Which learner on this tablet?"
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
                                "New learner's name on this tablet"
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
                                disabled: learner.is_empty() || step() == Step::Pairing,
                                style: "{BUTTON_STYLE} background: #178CA4; color: white;",
                                if step() == Step::Pairing { "Pairing…" } else { "Pair" }
                            }
                            button {
                                r#type: "button",
                                style: "{BUTTON_STYLE} background: white; color: #072A40;",
                                onclick: move |_| close(),
                                "Not now"
                            }
                        }
                    }
                },
            }
        }
    }
}
