//! Start a session (sparkhill decision 0007 item 4), a guardian's first
//! view: the guardian picks the learner (their picture), what to practice,
//! the sequence, the technique and the length, sees which expert setup is
//! applied, and taps Start. The learner then sees only practice (item 5)
//! until the time is up (decision 0006 item 4).

use crate::Route;
use crate::components::learner_session::{Picture, SessionState, call, guardian_sign_in};
use crate::components::page_head::{self, PageHead};
use crate::learner_session::{self as session, Learner, Phase, Session};
use crate::modes::{self, ModeDeclaration};
use crate::settings::{self, Settings};
use crate::technique::Technique;
use crate::{SettingsSaved, place, progress};
use dioxus::document::eval;
use dioxus::prelude::*;
use sparkhill_tracing::modes::DECLARED;

const FIELD: &str = "font-size: 1.05rem; padding: 10px 12px; border: 2px solid #178CA4; border-radius: 8px; background: white; width: 100%; box-sizing: border-box;";
const LABEL: &str = "display: flex; flex-direction: column; gap: 6px; color: #072A40; font-size: 1rem; font-weight: 600;";
const GROUP: &str =
    "border: none; margin: 0; padding: 0; display: flex; flex-wrap: wrap; gap: 8px;";
const LEGEND: &str = "font-weight: 600; margin-bottom: 8px; padding: 0;";
const CHOICE: &str = "display: flex; align-items: center; gap: 6px; padding: 8px 12px; border: 2px solid #178CA4; border-radius: 8px; background: white;";
const HINT: &str = "margin: 0; font-size: 0.9rem; color: #3D5A6C;";
const BUTTON: &str = "background-color: #0E7A80; color: white; border: none; padding: 12px; border-radius: 8px; font-size: 1.1rem; cursor: pointer;";

/// What a session practices: one of the three levels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    Letters,
    Words,
    Capitals,
}

impl Level {
    pub const ALL: [Level; 3] = [Level::Letters, Level::Words, Level::Capitals];

    /// Its name on the form, and its value.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Level::Letters => "Letters",
            Level::Words => "Words",
            Level::Capitals => "Capitals",
        }
    }

    /// The practice page the session opens on.
    #[must_use]
    pub fn route(self) -> Route {
        match self {
            Level::Letters => Route::Letter {},
            Level::Words => Route::Word {},
            Level::Capitals => Route::Capital {},
        }
    }
}

/// The line that says which expert setup a learner's session applies:
/// each of the experts' modes (`modes.rs`) set away from its default, by
/// a setup link (decision 0004) or on this device.
#[must_use]
pub fn expert_setup(saved: &[(&ModeDeclaration, String)]) -> String {
    let set: Vec<String> = saved
        .iter()
        .filter_map(|(mode, raw)| {
            let choice = modes::chosen(mode, raw);
            (choice != mode.default)
                .then(|| format!("{} {}", mode.name, modes::choice_label(mode, choice)))
        })
        .collect();
    if set.is_empty() {
        "No expert setup: Blue Eel's usual practice.".to_owned()
    } else {
        format!("Expert setup applied: {}.", set.join(", "))
    }
}

/// The length to start on: 30 minutes, or the nearest the Worker offers.
#[must_use]
pub fn default_length(lengths: &[u16]) -> u16 {
    lengths
        .iter()
        .copied()
        .find(|&m| m >= 30)
        .or_else(|| lengths.last().copied())
        .unwrap_or(30)
}

/// The view: the form for a signed-in guardian, or what to do instead.
#[component]
pub fn StartSession() -> Element {
    let state = use_context::<SessionState>();
    let phase = (state.phase)();
    rsx! {
        PageHead { head: page_head::START_SESSION }
        section {
            "aria-labelledby": "start-session-title",
            style: "max-width: 560px; margin: 0 auto; color: #072A40; display: flex; flex-direction: column; gap: 14px;",
            h1 { id: "start-session-title", style: "margin: 0; color: #178CA4; font-size: 1.4rem;", "Start a session" }
            match phase {
                Phase::Choosing { token, .. } => rsx! { SessionForm { token } },
                Phase::Off => rsx! {
                    p { style: "margin: 0;",
                        "Sign in as a guardian to let one of your learners practice for a set time. Until the time is up, only practice is open, and Blue Eel signs you out at the end."
                    }
                    if (state.available)() {
                        button { r#type: "button", style: BUTTON, onclick: move |_| guardian_sign_in(state.problem), "Guardian sign-in" }
                    }
                },
                Phase::Locked { session, .. } | Phase::Unlocked { session, .. } => rsx! {
                    p { style: "margin: 0;",
                        "{session.nickname} is practicing. End that session before you start another."
                    }
                },
            }
        }
    }
}

/// The form, for the guardian with `token`.
#[component]
fn SessionForm(token: String) -> Element {
    let state = use_context::<SessionState>();
    let mut phase = state.phase;
    let mut problem = state.problem;
    let saves = try_use_context::<SettingsSaved>().map(|s| s.0);
    let page = match phase() {
        Phase::Choosing { page, .. } => page,
        _ => session::Page::default(),
    };
    let mut learner = use_signal(|| page.learners.first().map(|l| l.id.clone()));
    let mut level = use_signal(|| Level::Letters);
    let mut sequence = use_signal(String::new);
    let mut technique = use_signal(Technique::default);
    let mut minutes = use_signal(|| default_length(&page.lengths));
    let mut busy = use_signal(|| false);
    // The settings saved on this device: the sequence and technique start
    // from them, and the student's name is kept as it is.
    let mut saved = use_signal(Settings::default);

    // Read the learners again, since the guardian may have added one in My
    // learners, and the device's settings.
    let reading = token.clone();
    use_future(move || {
        let token = reading.clone();
        async move {
            let loaded = Settings::parse(
                &eval(&settings::load_js())
                    .join::<String>()
                    .await
                    .unwrap_or_default(),
            );
            sequence.set(loaded.sequence.clone());
            technique.set(loaded.technique);
            saved.set(loaded);
            let answer = call(&token, None).await;
            if let Some(fresh) = session::page(&answer.body).filter(|_| answer.status == 200) {
                if learner().is_none_or(|id| !fresh.learners.iter().any(|l| l.id == id)) {
                    learner.set(fresh.learners.first().map(|l| l.id.clone()));
                }
                if !fresh.lengths.contains(&minutes()) {
                    minutes.set(default_length(&fresh.lengths));
                }
                phase.set(Phase::Choosing { token, page: fresh });
            }
        }
    });

    // Which expert setup the picked learner's session applies.
    let setup = use_resource(move || async move {
        let id = learner()?;
        let key = progress::session_learner(&id);
        let mut found = Vec::new();
        for mode in DECLARED {
            let raw = eval(&modes::load_choice_js(mode, &key))
                .join::<String>()
                .await
                .unwrap_or_default();
            found.push((mode, raw));
        }
        Some(expert_setup(&found))
    });

    let nav = navigator();
    let start_session = move |token: String,
                              chosen: Learner,
                              level: Level,
                              sequence: String,
                              technique: Technique,
                              minutes: u16,
                              before: Settings| async move {
        busy.set(true);
        let answer = call(&token, Some(&session::start_action(&chosen.id, minutes))).await;
        busy.set(false);
        let Some(ends_at) = session::started_until(&answer.body).filter(|_| answer.status == 200)
        else {
            problem.set(Some(session::problem(answer.status, &answer.body)));
            return;
        };
        let running = Session {
            learner: chosen.id.clone(),
            nickname: chosen.nickname,
            avatar: chosen.avatar,
            ends_at,
        };
        let _ = eval(&session::save_js(&running)).join::<String>().await;
        // What the guardian picked, kept as the device's settings; the
        // learner's practice is kept under their ID (`settings::learner`).
        let picked = Settings {
            student: before.student.clone(),
            sequence,
            technique,
            session: Some(chosen.id),
        };
        eval(&picked.save_js());
        if picked.technique != before.technique {
            eval(&place::reset_round_js(&place::key(&settings::learner(
                &picked,
            ))));
        }
        if let Some(mut saves) = saves {
            saves += 1;
        }
        problem.set(None);
        phase.set(Phase::Locked {
            session: running,
            token: Some(token),
        });
        nav.push(level.route());
    };

    let starting = token.clone();
    let learners = page.learners.clone();
    let start = move |e: FormEvent| {
        e.prevent_default();
        let token = starting.clone();
        let Some(chosen) = learner().and_then(|id| learners.iter().find(|l| l.id == id).cloned())
        else {
            return;
        };
        spawn(async move {
            start_session(
                token,
                chosen,
                level(),
                sequence(),
                technique(),
                minutes(),
                saved(),
            )
            .await;
        });
    };
    rsx! {
        form {
            class: "start-session",
            style: "display: flex; flex-direction: column; gap: 18px;",
            onsubmit: start,
            if page.learners.is_empty() {
                p { style: "margin: 0;",
                    "You haven't added any learners yet. Add them under "
                    Link { to: Route::MyLearners {}, "My learners" }
                    "."
                }
            } else {
                fieldset { style: GROUP,
                    legend { style: LEGEND, "Learner" }
                    for l in page.learners.clone() {
                        label {
                            key: "{l.id}",
                            class: "session-learner",
                            style: "{CHOICE} flex-direction: column; min-width: 96px;",
                            input {
                                r#type: "radio",
                                name: "learner",
                                value: "{l.id}",
                                aria_label: "{l.nickname}",
                                checked: learner().as_deref() == Some(l.id.as_str()),
                                onchange: {
                                    let id = l.id.clone();
                                    move |_| learner.set(Some(id.clone()))
                                },
                            }
                            Picture { name: l.avatar.clone() }
                            span { "{l.nickname}" }
                        }
                    }
                }
                fieldset { style: GROUP,
                    legend { style: LEGEND, "What to practice" }
                    for l in Level::ALL {
                        label { key: "{l.name()}", style: CHOICE,
                            input {
                                r#type: "radio",
                                name: "practice",
                                value: l.name(),
                                aria_label: l.name(),
                                checked: level() == l,
                                onchange: move |_| level.set(l),
                            }
                            "{l.name()}"
                        }
                    }
                }
                label { style: LABEL,
                    "Sequence"
                    input {
                        r#type: "text",
                        name: "sequence",
                        autocomplete: "off",
                        maxlength: 200,
                        placeholder: "b, d, hi",
                        value: "{sequence}",
                        style: FIELD,
                        oninput: move |e| sequence.set(e.value()),
                    }
                    span { style: "font-weight: 400; font-size: 0.85rem; color: #555;", "Letters or words to practice. Leave it empty for the whole course." }
                }
                label { style: LABEL,
                    "Technique"
                    select {
                        name: "technique",
                        style: FIELD,
                        onchange: move |e| technique.set(Technique::choose("", &e.value())),
                        for t in Technique::ALL {
                            option { value: t.as_str(), selected: technique() == t, "{t.as_str()}" }
                        }
                    }
                }
                fieldset { style: GROUP,
                    legend { style: LEGEND, "How long?" }
                    for m in page.lengths.clone() {
                        label { key: "{m}", style: CHOICE,
                            input {
                                r#type: "radio",
                                name: "minutes",
                                value: "{m}",
                                aria_label: "{m} minutes",
                                checked: minutes() == m,
                                onchange: move |_| minutes.set(m),
                            }
                            "{m} minutes"
                        }
                    }
                }
                if let Some(Some(line)) = setup() {
                    p { class: "expert-setup", style: HINT, "{line}" }
                }
                p { style: HINT,
                    "Hand the tablet to your learner after Start. Until the time is up, only practice is open, and Blue Eel signs you out at the end."
                }
                button { r#type: "submit", style: BUTTON, disabled: busy(), "Start" }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modes::{LETTER_SET, LIVE_FEEDBACK, TRACING_CHECK};

    #[test]
    fn the_expert_setup_names_only_the_modes_set_away_from_their_default() {
        let none = expert_setup(&[
            (&LIVE_FEEDBACK, String::new()),
            (&TRACING_CHECK, "junk".into()),
        ]);
        assert_eq!(none, "No expert setup: Blue Eel's usual practice.");
        let live = expert_setup(&[(&LIVE_FEEDBACK, "on".into()), (&LETTER_SET, String::new())]);
        assert_eq!(
            live,
            format!("Expert setup applied: {} on.", LIVE_FEEDBACK.name)
        );
    }

    #[test]
    fn a_session_starts_at_30_minutes_or_the_nearest_offered() {
        assert_eq!(default_length(&[15, 30, 45, 60]), 30);
        assert_eq!(default_length(&[10, 20]), 20);
        assert_eq!(default_length(&[]), 30);
        assert_eq!(
            Level::ALL.map(Level::route),
            [Route::Letter {}, Route::Word {}, Route::Capital {}]
        );
    }
}
