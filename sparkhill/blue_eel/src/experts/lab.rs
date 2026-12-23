//! The Practice lab (sparkhill decision 0007 item 3): the experts' modes,
//! which the Practice settings page used to show to everyone. An expert
//! picks them here for the learner practicing on this device, tries them
//! on the practice pages, and sends them to Setup links to make a link
//! that sets them on a learner's device (decision 0004). Nothing is sent
//! anywhere: the choices are kept in this browser, as before.

use crate::modes::{self, ALIGNED, LETTER_SET, LetterSet, Letters};
use crate::settings::{self, Settings};
use crate::{LastPractice, Route, SettingsSaved};
use dioxus::document::eval;
use dioxus::prelude::*;
use sparkhill_tracing::modes::{DECLARED, ModeDeclaration};
use sparkhill_tracing::setup_link::Setup;

/// The choice `setup` holds for `mode`, or its default.
#[must_use]
pub fn choice_in(setup: &Setup, mode: &ModeDeclaration) -> &'static str {
    setup
        .choices
        .iter()
        .find(|(m, _)| m.key == mode.key)
        .map_or(mode.default, |(_, choice)| choice)
}

/// What `saved` (as kept on the device for `mode`) reads as: a letters
/// name saved before versions were numbered (`ideal`) reads as its
/// version, and anything unknown as the default.
#[must_use]
pub fn read_choice(mode: &ModeDeclaration, saved: &str) -> &'static str {
    if mode.key == LETTER_SET.key {
        let version = LetterSet::parse(saved).as_str();
        return modes::chosen(mode, version);
    }
    modes::chosen(mode, saved)
}

/// Every mode as it is kept on the device for the learner `who`.
pub async fn saved_choices(who: &str) -> Setup {
    let mut loaded = Setup::default();
    for mode in DECLARED {
        let kept = eval(&modes::load_choice_js(mode, who))
            .join::<String>()
            .await
            .unwrap_or_default();
        loaded = loaded.with(mode.key, read_choice(mode, &kept));
    }
    loaded
}

/// `loaded` with every choice `asked` holds in place of its own.
#[must_use]
pub fn seeded(loaded: Setup, asked: &Setup) -> Setup {
    asked
        .choices
        .iter()
        .fold(loaded, |setup, (mode, choice)| setup.with(mode.key, choice))
}

/// The lab's lettering version, for any feedback about the letter shapes.
#[must_use]
pub fn lettering_version(setup: &Setup) -> String {
    Letters::parse(choice_in(setup, &LETTER_SET), choice_in(setup, &ALIGNED))
        .version()
        .to_string()
}

/// The Practice lab page, inside the experts' frame.
#[component]
pub fn LabPage() -> Element {
    let mut lab = use_signal(|| {
        DECLARED
            .into_iter()
            .fold(Setup::default(), |s, m| s.with(m.key, m.default))
    });
    // The learner the device practices as, whose modes the lab shows.
    let mut learner = use_signal(String::new);
    let mut student = use_signal(String::new);
    let mut saved_words = use_signal(|| None::<&'static str>);
    let saved = try_use_context::<SettingsSaved>();
    let last = try_use_context::<LastPractice>();
    let experts = try_use_context::<crate::experts::ExpertState>();

    use_future(move || async move {
        let chosen = Settings::parse(
            &eval(&settings::load_js())
                .join::<String>()
                .await
                .unwrap_or_default(),
        );
        let who = settings::learner(&chosen);
        let mut loaded = saved_choices(&who).await;
        // A question's Open button: its modes on top, not saved until the
        // expert saves them.
        if let Some(mut seed) = experts.map(|s| s.lab_seed)
            && let Some(asked) = seed.take()
        {
            loaded = seeded(loaded, &asked);
            saved_words.set(Some(
                "Set up for the question. Save and try it to practise with it.",
            ));
        }
        student.set(chosen.student.trim().to_string());
        learner.set(who);
        lab.set(loaded);
    });

    let keep = move || {
        let who = learner();
        if who.is_empty() {
            return;
        }
        for (mode, choice) in lab().choices {
            eval(&modes::save_choice_js(mode, &who, choice));
        }
        if let Some(mut saved) = saved.map(|s| s.0) {
            saved += 1;
        }
    };

    let try_it = move |e: FormEvent| {
        e.prevent_default();
        keep();
        // The practice pages offer Note on this practice from here on.
        if let Some(mut trying) = experts.map(|s| s.trying) {
            trying.set(true);
        }
        // Back to the practice page last open, or Letters.
        let back = last.map_or(Route::Letter {}, |l| (l.0)());
        let back = if back == (Route::Home {}) {
            Route::Letter {}
        } else {
            back
        };
        navigator().push(back);
    };

    let current = lab();
    let who = if student().is_empty() {
        "the learner practicing here".to_string()
    } else {
        student()
    };
    rsx! {
        section { class: "lab", "aria-labelledby": "lab-title",
            h1 { id: "lab-title", "Practice lab" }
            p { class: "manage-lead",
                "Try Blue Eel's experts' modes: the new tracing check, feedback while drawing, its lettering versions, aligned letters, its own font, the design system look and the practice screen drawn by a game engine. They are kept on this device for {who}, and nothing is sent unless you send a note on the practice. Learners get them only from your setup link."
            }
            form { class: "lab-form", onsubmit: try_it,
                fieldset { class: "lab-modes",
                    legend { "For domain experts" }
                    for mode in DECLARED {
                        label { key: "{mode.key}", class: "lab-mode",
                            "{mode.name}"
                            select {
                                name: "{mode.key}",
                                onchange: move |e| {
                                    lab.set(lab().with(mode.key, &e.value()));
                                    saved_words.set(None);
                                },
                                for (key, _) in mode.choices {
                                    option {
                                        value: *key,
                                        selected: choice_in(&current, mode) == *key,
                                        "{modes::choice_label(mode, key)}"
                                    }
                                }
                            }
                            span { class: "lab-mode-what",
                                "{mode.description} {modes::choice_description(mode, choice_in(&current, mode))}."
                            }
                        }
                    }
                    // The exact shapes, for feedback about them (Jim,
                    // 2026-12-06: "Every change to curves or lettering
                    // should have a lettering version on it").
                    p { class: "lettering-version",
                        "Lettering version {lettering_version(&current)}. Please name it in any feedback about the letter shapes."
                    }
                }
                div { class: "lab-actions",
                    button { r#type: "submit", class: "manage-button", "Save and try it" }
                    button {
                        r#type: "button",
                        class: "manage-link-button",
                        onclick: move |_| {
                            keep();
                            saved_words.set(Some("Saved on this device."));
                        },
                        "Save"
                    }
                    button {
                        r#type: "button",
                        class: "manage-link-button",
                        onclick: move |_| {
                            if let Some(mut seed) = experts.map(|s| s.setup_seed) {
                                seed.set(Some(lab()));
                            }
                            navigator().push(Route::SetupLinks {});
                        },
                        "Make a setup link with these"
                    }
                }
                if let Some(words) = saved_words() {
                    p { class: "manage-note", role: "status", "{words}" }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modes::{LIVE_FEEDBACK, TRACING_CHECK};

    fn render() -> String {
        let mut dom = VirtualDom::new(LabPage);
        dom.rebuild_in_place();
        dioxus_ssr::render(&dom).replace("&#39;", "'")
    }

    #[test]
    fn the_lab_shows_every_declared_mode_on_its_default() {
        let html = render();
        assert!(html.contains("Practice lab"));
        assert!(html.contains("<legend>For domain experts</legend>"));
        for mode in DECLARED {
            assert!(
                html.contains(&format!("name=\"{}\"", mode.key)),
                "{}",
                mode.key
            );
            assert!(
                html.contains(&format!("value=\"{}\" selected=true", mode.default)),
                "{}",
                mode.key
            );
        }
        assert!(html.contains("Lettering version v0 (traced)"));
        assert!(html.contains("Make a setup link with these"));
        assert!(!html.contains("github"));
    }

    #[test]
    fn saved_choices_read_as_the_modes_choices() {
        assert_eq!(read_choice(&LETTER_SET, "ideal"), "v2");
        assert_eq!(read_choice(&LETTER_SET, "v1"), "v1");
        assert_eq!(read_choice(&LIVE_FEEDBACK, "ON"), "on");
        assert_eq!(
            read_choice(&TRACING_CHECK, "nonsense"),
            TRACING_CHECK.default
        );
        assert_eq!(read_choice(&TRACING_CHECK, ""), TRACING_CHECK.default);
    }

    #[test]
    fn the_lab_names_the_lettering_version_it_shows() {
        let setup = Setup::default().with(LETTER_SET.key, "v1");
        assert_eq!(lettering_version(&setup), "v1 (rigid)");
        assert_eq!(choice_in(&setup, &ALIGNED), ALIGNED.default);
    }
}
