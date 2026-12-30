use crate::SettingsSaved;
use crate::components::sequence_note::{SEQUENCE_NOTE, SequenceNote};
use crate::left_out::refusal;
use crate::place;
use crate::progress::DEFAULT_LEARNER;
use crate::settings::{self, Settings};
use crate::setup;
use crate::technique::Technique;
use dioxus::document::eval;
use dioxus::prelude::*;

/// The Practice settings page's form (sparkhill decision 0007 item 3), once
/// the settings panel behind the top-right button: Student, Sequence and
/// Technique (`settings.rs`), sharing for a guest, and
/// **Forget this learner** (`forget_learner.rs`). The experts' modes
/// are in the expert's Practice lab (`experts/lab.rs`), and a learner gets
/// them from a setup link; Guardian sign-in is on the Sign in view. Save
/// keeps them on this device, and `on_saved` takes the person back to
/// practice, which starts its level again with them.
#[component]
pub fn SettingsForm(on_saved: EventHandler<()>) -> Element {
    let mut student = use_signal(String::new);
    let mut sequence = use_signal(String::new);
    let mut technique = use_signal(Technique::default);
    // The technique as saved, to tell when the teacher picks a new one.
    let mut was = use_signal(Technique::default);
    let mut saved = use_context::<SettingsSaved>().0;
    // The learner the saved settings name, once loaded.
    let mut saved_learner = use_signal(|| None::<String>);
    // The learner of a guardian's session running on this device, kept
    // with the settings while the guardian has it unlocked.
    let mut running = use_signal(|| None::<String>);
    // The learner just forgotten, to say so.
    let mut forgot = use_signal(|| None::<String>);
    // Whether this device keeps anything for a learner nobody named, so
    // there is something to forget.
    let mut unnamed_practice = use_signal(|| false);
    // Whether Save was pressed, so the sequence's note says why it didn't.
    let mut pressed = use_signal(|| false);

    // Fill in what was saved last time on this device.
    use_future(move || async move {
        if let Ok(loaded) = eval(&settings::load_js()).join::<String>().await {
            let loaded = Settings::parse(&loaded);
            saved_learner.set(Some(settings::learner(&loaded)));
            running.set(loaded.session.clone());
            student.set(loaded.student);
            sequence.set(loaded.sequence);
            technique.set(loaded.technique);
            was.set(loaded.technique);
        }
        let kept = eval(&setup::known_learners_js())
            .join::<String>()
            .await
            .unwrap_or_default();
        unnamed_practice.set(setup::keeps_for(&kept, DEFAULT_LEARNER));
    });

    let save = move |e: FormEvent| {
        e.prevent_default();
        pressed.set(true);
        if refusal(&sequence(), None).is_some() {
            return;
        }
        let chosen = Settings {
            student: student(),
            sequence: sequence(),
            technique: technique(),
            session: running(),
        };
        eval(&chosen.save_js());
        // A new technique applies now, in place of the learner's round.
        if chosen.technique != was() {
            eval(&place::reset_round_js(&place::key(&settings::learner(
                &chosen,
            ))));
        }
        saved += 1;
        on_saved.call(());
    };

    rsx! {
        div {
            class: "practice-settings",
            form {
                class: "eel-stack eel-gap-18",
                onsubmit: save,
                label {
                    class: "eel-label",
                    "Student"
                    input {
                        r#type: "text",
                        name: "student",
                        autocomplete: "off",
                        maxlength: 40,
                        placeholder: "Your name",
                        value: "{student}",
                        class: "eel-input eel-input-2 eel-input-wide",
                        oninput: move |e| student.set(e.value()),
                    }
                    span { class: "eel-field-hint", "Each student's progress is kept on this device." }
                }
                div {
                    label {
                        class: "eel-label",
                        "Sequence"
                        input {
                            r#type: "text",
                            name: "sequence",
                            autocomplete: "off",
                            maxlength: 200,
                            placeholder: "b, d, hi",
                            value: "{sequence}",
                            aria_describedby: SEQUENCE_NOTE,
                            class: "eel-input eel-input-2 eel-input-wide",
                            oninput: move |e| sequence.set(e.value()),
                        }
                        span { class: "eel-field-hint", "Letters or words to practice. Leave it empty for the whole course." }
                    }
                    SequenceNote { sequence: sequence(), level: None, pressed: pressed() }
                }
                label {
                    class: "eel-label",
                    "Technique"
                    select {
                        name: "technique",
                        class: "eel-input eel-input-2 eel-input-wide",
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
                button {
                    r#type: "submit",
                    class: "eel-button eel-button-3",
                    "Save"
                }
            }
            // Asking to share with an expert (`share.rs`): during a
            // guardian's learner session, a request for the session's
            // learner that the guardian approves under Sharing; otherwise
            // where sharing is.
            if let Some(learner) = saved_learner() {
                super::share_panel::SharePanel { key: "{learner}", learner, session: running() }
            }
            // Forgetting the learner as saved (`forget.rs`); a guardian's
            // session learner is never forgotten here, nor one without a
            // name or any practice, who isn't there to forget.
            if let Some(learner) = saved_learner()
                .filter(|_| running().is_none())
                .filter(|who| who != DEFAULT_LEARNER || unnamed_practice())
            {
                super::forget_learner::ForgetLearner {
                    key: "forget-{learner}",
                    learner,
                    on_forgot: move |name: String| {
                        student.set(String::new());
                        saved_learner.set(Some(DEFAULT_LEARNER.to_owned()));
                        if name == DEFAULT_LEARNER {
                            unnamed_practice.set(false);
                        }
                        forgot.set(Some(name));
                        saved += 1;
                    },
                }
            }
            if let Some(name) = forgot() {
                p { role: "status", class: "practice-settings-forgot", {super::forget_learner::forgotten(&name)} }
            }
        }
    }
}
