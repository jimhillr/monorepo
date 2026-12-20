use crate::SettingsSaved;
use crate::place;
use crate::settings::{self, Settings};
use crate::technique::Technique;
use dioxus::document::eval;
use dioxus::prelude::*;

const FIELD_STYLE: &str = "font-size: 1.05rem; padding: 10px 12px; border: 2px solid #178CA4; border-radius: 8px; background: white; width: 100%; box-sizing: border-box;";
const LABEL_STYLE: &str =
    "display: flex; flex-direction: column; gap: 6px; color: #072A40; font-size: 1rem;";
const HINT_STYLE: &str = "font-size: 0.85rem; color: #555;";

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
            style: "max-width: 560px;",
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
                button {
                    r#type: "submit",
                    style: "background-color: #0E7A80; color: white; border: none; padding: 12px; border-radius: 8px; font-size: 1.1rem; cursor: pointer;",
                    "Save"
                }
            }
            // Sharing with an expert, for the learner as saved (a new
            // Student name is shared after Save). A guardian shares from
            // the Sharing view (sparkhill decision 0007 item 3); a guest
            // keeps it here, so a learner already sharing from this device
            // carries on.
            if let Some(learner) = saved_learner() {
                super::share_panel::SharePanel { key: "{learner}", learner }
            }
            // Forgetting the learner as saved (`forget.rs`); a guardian's
            // session learner is never forgotten here.
            if let Some(learner) = saved_learner().filter(|_| running().is_none()) {
                super::forget_learner::ForgetLearner {
                    key: "forget-{learner}",
                    learner,
                    on_forgot: move |name: String| {
                        student.set(String::new());
                        saved_learner.set(Some(crate::progress::DEFAULT_LEARNER.to_owned()));
                        forgot.set(Some(name));
                        saved += 1;
                    },
                }
            }
            if let Some(name) = forgot() {
                p { role: "status", style: "margin: 12px 0 0;", "{name} was forgotten on this device." }
            }
        }
    }
}
