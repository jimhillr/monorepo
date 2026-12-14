use crate::SettingsSaved;
use crate::components::focus_trap;
use crate::modes::{
    self, ALIGNED, CheckMode, LETTER_SET, LETTERS_FONT, LIVE_FEEDBACK, LetterSet, Letters,
    ModeDeclaration, PRACTICE_SCREEN, TRACING_CHECK,
};
use crate::place;
use crate::settings::{self, Settings};
use crate::technique::Technique;
use dioxus::document::eval;
use dioxus::prelude::*;

const FIELD_STYLE: &str = "font-size: 1.05rem; padding: 10px 12px; border: 2px solid #178CA4; border-radius: 8px; background: white; width: 100%; box-sizing: border-box;";
const LABEL_STYLE: &str =
    "display: flex; flex-direction: column; gap: 6px; color: #072A40; font-size: 1rem;";
const HINT_STYLE: &str = "font-size: 0.85rem; color: #555;";

/// The settings panel behind the top-right button, as on the live app:
/// Student, Sequence and Technique (`settings.rs`). Save keeps them on this
/// device and starts the open level again with them. A link with `?modes`,
/// or a learner already on a mode other than the default, adds the
/// experts' Check picker (`modes.rs`).
#[component]
pub fn SettingsPanel(on_close: EventHandler<()>) -> Element {
    let mut student = use_signal(String::new);
    let mut sequence = use_signal(String::new);
    let mut technique = use_signal(Technique::default);
    // The technique as saved, to tell when the teacher picks a new one.
    let mut was = use_signal(Technique::default);
    let mut check_mode = use_signal(CheckMode::default);
    let mut live_choice = use_signal(|| LIVE_FEEDBACK.default.to_string());
    let mut font_choice = use_signal(|| LETTERS_FONT.default.to_string());
    let mut letters_choice = use_signal(|| LETTER_SET.default.to_string());
    let mut aligned_choice = use_signal(|| ALIGNED.default.to_string());
    let mut screen_choice = use_signal(|| PRACTICE_SCREEN.default.to_string());
    let mut saved = use_context::<SettingsSaved>().0;
    // The learner the saved settings name, once loaded.
    let mut saved_learner = use_signal(|| None::<String>);
    // The learner of a guardian's session running on this device, whose
    // modes the panel shows and saves while the guardian has it unlocked.
    let mut running = use_signal(|| None::<String>);

    // Fill in what was saved last time on this device.
    use_future(move || async move {
        if let Ok(loaded) = eval(&settings::load_js()).join::<String>().await {
            let loaded = Settings::parse(&loaded);
            let learner = settings::learner(&loaded);
            saved_learner.set(Some(learner.clone()));
            running.set(loaded.session.clone());
            student.set(loaded.student);
            sequence.set(loaded.sequence);
            technique.set(loaded.technique);
            was.set(loaded.technique);
            let mode = eval(&modes::load_js(&learner))
                .join::<String>()
                .await
                .unwrap_or_default();
            let live = eval(&modes::load_choice_js(&LIVE_FEEDBACK, &learner))
                .join::<String>()
                .await
                .unwrap_or_default();
            let live = if modes::live_on(&live) { "on" } else { "off" };
            let font = eval(&modes::load_choice_js(&LETTERS_FONT, &learner))
                .join::<String>()
                .await
                .unwrap_or_default();
            let font = modes::chosen(&LETTERS_FONT, &font);
            let letters = eval(&modes::load_choice_js(&LETTER_SET, &learner))
                .join::<String>()
                .await
                .unwrap_or_default();
            // A name saved before versions were numbered (`ideal`) reads as
            // its version.
            letters_choice.set(LetterSet::parse(&letters).as_str().to_string());
            let aligned = eval(&modes::load_choice_js(&ALIGNED, &learner))
                .join::<String>()
                .await
                .unwrap_or_default();
            aligned_choice.set(modes::chosen(&ALIGNED, &aligned).to_string());
            let screen = eval(&modes::load_choice_js(&PRACTICE_SCREEN, &learner))
                .join::<String>()
                .await
                .unwrap_or_default();
            screen_choice.set(modes::chosen(&PRACTICE_SCREEN, &screen).to_string());
            let mode = CheckMode::parse(&mode);
            check_mode.set(mode);
            live_choice.set(live.to_string());
            font_choice.set(font.to_string());
        }
    });

    let save = move |e: FormEvent| {
        e.prevent_default();
        let chosen = Settings {
            student: student(),
            sequence: sequence(),
            technique: technique(),
            session: running(),
        };
        eval(&chosen.save_js());
        let learner = settings::learner(&chosen);
        eval(&modes::save_js(&learner, check_mode()));
        eval(&modes::save_choice_js(
            &LIVE_FEEDBACK,
            &learner,
            &live_choice(),
        ));
        eval(&modes::save_choice_js(
            &LETTERS_FONT,
            &learner,
            &font_choice(),
        ));
        eval(&modes::save_choice_js(
            &LETTER_SET,
            &learner,
            &letters_choice(),
        ));
        eval(&modes::save_choice_js(
            &ALIGNED,
            &learner,
            &aligned_choice(),
        ));
        eval(&modes::save_choice_js(
            &PRACTICE_SCREEN,
            &learner,
            &screen_choice(),
        ));
        // A new technique applies now, in place of the learner's round.
        if chosen.technique != was() {
            eval(&place::reset_round_js(&place::key(&settings::learner(
                &chosen,
            ))));
        }
        saved += 1;
        on_close.call(());
    };

    rsx! {
        div {
            class: "drawer-backdrop",
            style: "position: fixed; inset: 0; background: rgba(7, 42, 64, 0.35); z-index: 10;",
            onclick: move |_| on_close.call(()),
        }
        div {
            role: "dialog",
            aria_modal: "true",
            aria_label: "Settings",
            "data-trap": "settings",
            tabindex: "-1",
            // Focus the panel, so Escape closes it, without opening a
            // phone's keyboard.
            onmounted: move |e| async move {
                let _ = e.set_focus(true).await;
            },
            style: "position: fixed; top: 0; right: 0; bottom: 0; width: 300px; max-width: 85vw; background: #F9F7F0; box-shadow: -2px 0 12px rgba(0,0,0,0.2); z-index: 20; padding: 20px 16px; box-sizing: border-box; overflow-y: auto;",
            onkeydown: move |e| focus_trap::on_key(&e, "settings", || on_close.call(())),
            h2 { style: "margin: 0 0 16px; color: #178CA4; font-size: 1.3rem;", "Settings" }
            form {
                style: "display: flex; flex-direction: column; gap: 18px;",
                onsubmit: save,
                label {
                    style: LABEL_STYLE,
                    "Student"
                    input {
                        r#type: "text",
                        name: "student",
                        autocomplete: "off",
                        maxlength: 40,
                        placeholder: "Your name",
                        value: "{student}",
                        style: FIELD_STYLE,
                        oninput: move |e| student.set(e.value()),
                    }
                    span { style: HINT_STYLE, "Each student's progress is kept on this device." }
                }
                label {
                    style: LABEL_STYLE,
                    "Sequence"
                    input {
                        r#type: "text",
                        name: "sequence",
                        autocomplete: "off",
                        maxlength: 200,
                        placeholder: "b, d, hi",
                        value: "{sequence}",
                        style: FIELD_STYLE,
                        oninput: move |e| sequence.set(e.value()),
                    }
                    span { style: HINT_STYLE, "Letters or words to practice. Leave it empty for the whole course." }
                }
                label {
                    style: LABEL_STYLE,
                    "Technique"
                    select {
                        name: "technique",
                        style: FIELD_STYLE,
                        onchange: move |e| technique.set(Technique::choose("", &e.value())),
                        for t in Technique::ALL {
                            option {
                                value: t.as_str(),
                                selected: technique() == t,
                                "{t.as_str()}"
                            }
                        }
                    }
                }
                // The experts' settings, shown to everyone (Jim, 2026-12-06:
                // "it's okay if they are all just exposed for now. I want to
                // make them easy for my domain expert to find").
                fieldset {
                    style: "border: 2px solid #0E7A80; border-radius: 8px; padding: 10px 12px 12px; margin: 0; display: flex; flex-direction: column; gap: 18px;",
                    legend { style: "padding: 0 6px; color: #0E7A80; font-weight: bold;", "For domain experts" }
                    span { style: HINT_STYLE, "Try Blue Eel's new tracing check, feedback while drawing, its lettering versions, aligned letters, its own font and its practice screen drawn by a game engine. Each choice is kept on this device for this student." }
                    label {
                        style: LABEL_STYLE,
                        "{TRACING_CHECK.name}"
                        select {
                            name: "{TRACING_CHECK.key}",
                            style: FIELD_STYLE,
                            onchange: move |e| check_mode.set(CheckMode::parse(&e.value())),
                            for m in CheckMode::ALL {
                                option {
                                    value: m.as_str(),
                                    selected: check_mode() == m,
                                    "{m.as_str()}"
                                }
                            }
                        }
                        span { style: HINT_STYLE, "{TRACING_CHECK.description} {check_mode().description()}. For domain experts; kept on this device for this learner." }
                    }
                    ModeSelect { mode: &LIVE_FEEDBACK, choice: live_choice }
                    ModeSelect { mode: &LETTER_SET, choice: letters_choice }
                    ModeSelect { mode: &ALIGNED, choice: aligned_choice }
                    // The exact shapes, for feedback about them (Jim,
                    // 2026-12-06: "Every change to curves or lettering
                    // should have a lettering version on it").
                    span {
                        class: "lettering-version",
                        style: HINT_STYLE,
                        "Lettering version {Letters::parse(&letters_choice(), &aligned_choice()).version()}. Please name it in any feedback about the letter shapes."
                    }
                    ModeSelect { mode: &LETTERS_FONT, choice: font_choice }
                    // The design system look (src/look.rs), applied as it
                    // changes.
                    super::look_select::LookSelect {}
                    ModeSelect { mode: &PRACTICE_SCREEN, choice: screen_choice }
                }
                button {
                    r#type: "submit",
                    style: "background-color: #0E7A80; color: white; border: none; padding: 12px; border-radius: 8px; font-size: 1.1rem; cursor: pointer;",
                    "Save"
                }
            }
            // Sharing with an expert, for the learner as saved (a new
            // Student name is shared after Save).
            if let Some(learner) = saved_learner() {
                super::share_panel::SharePanel { key: "{learner}", learner }
            }
            // A guardian starting a timed learner session (sparkhill decision
            // 0006 item 4), when it is offered.
            super::learner_session::GuardianSignIn {}
        }
    }
}

/// A picker for one of the experts' modes, by its declaration.
#[component]
fn ModeSelect(mode: &'static ModeDeclaration, choice: Signal<String>) -> Element {
    rsx! {
        label {
            style: LABEL_STYLE,
            "{mode.name}"
            select {
                name: "{mode.key}",
                style: FIELD_STYLE,
                onchange: move |e| choice.set(e.value()),
                for (key, _) in mode.choices {
                    option {
                        value: *key,
                        selected: choice() == *key,
                        "{modes::choice_label(mode, key)}"
                    }
                }
            }
            span { style: HINT_STYLE, "{mode.description} {modes::choice_description(mode, &choice())}. For domain experts; kept on this device for this learner." }
        }
    }
}
