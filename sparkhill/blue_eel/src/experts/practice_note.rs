//! **Note on this practice** (expert feedback phase 2,
//! `../../issues/README.md#expert-feedback`): an expert who opened practice
//! from the Practice lab says how it felt, on the practice page itself.
//!
//! The box shows everything that is sent beside their words before they
//! send it ([`Practice`]): the lab's choices, the lettering version, the
//! letter or course word on screen, and the kind of device. Never the
//! tracing, and nothing about a learner: a word that isn't the course's
//! own was typed, so it is left out ([`shown`]). The button is never there
//! while a learner session is open ([`offered`]).
//!
//! A note that answers one of Blue Eel's open questions is sent as an
//! answer to it (`questions.rs`), with the same setup.
//!
//! The button and the dialog around the box are in the app's own wasm; the
//! box itself ([`PracticeNote`]) comes with the experts' part
//! (`split.rs`), so a learner never downloads it.

use std::rc::Rc;

use dioxus::document::eval;
use dioxus::prelude::*;
use sparkhill_tracing::setup_link::Setup;

use crate::components::focus_trap;
use crate::components::learner_session::SessionState;
use crate::experts::access::{Access, Token};
use crate::experts::feedback::wire::{
    Action, COURSE_WORDS, Input, MAX_TEXT, PATH, PRACTICE_TAGS, Practice, Width,
};
use crate::experts::feedback::{SetupChips, client};
use crate::experts::questions::wire as questions;
use crate::experts::{ExpertState, api_url, lab, split};
use crate::settings::{self, Settings};

/// The box's stylesheet, linked only while it is open: on the design
/// system's tokens when the look is on, Blue Eel's own colors otherwise.
const NOTE_CSS: &str = "/assets/practice-note.css";

/// The call that says how wide the window is and what was drawn with.
const DEVICE_JS: &str = r#"[["canvas.device"]]"#;

/// Who may leave a note on this practice, if anyone: the expert signed in
/// here, past the agreement, who opened practice from the Practice lab,
/// and never while a learner session is open.
fn offered(access: Option<Access>, trying: bool, in_session: bool) -> Option<(String, Token)> {
    match access {
        Some(Access::Expert {
            name,
            token,
            agreement: false,
            ..
        }) if trying && !in_session => Some((name, token)),
        _ => None,
    }
}

/// `expression` if a note may name it: one letter, or one of the course's
/// words. Anything else was typed, and could be a learner's name.
#[must_use]
pub fn shown(expression: Option<&str>) -> Option<String> {
    expression
        .filter(|e| {
            COURSE_WORDS.contains(e) || (e.len() == 1 && e.chars().all(|c| c.is_ascii_alphabetic()))
        })
        .map(str::to_owned)
}

/// The width band `px` falls in.
fn band(px: f64) -> Width {
    if px < 600.0 {
        Width::Narrow
    } else if px < 1024.0 {
        Width::Medium
    } else {
        Width::Wide
    }
}

/// The kind of device in the answer to [`DEVICE_JS`].
fn device(answer: &str) -> (Width, Input) {
    #[derive(serde::Deserialize)]
    struct Device {
        width: f64,
        input: String,
    }
    serde_json::from_str::<Device>(answer).map_or((Width::Wide, Input::Mouse), |d| {
        let input = match d.input.as_str() {
            "touch" => Input::Touch,
            "pen" => Input::Pen,
            _ => Input::Mouse,
        };
        (band(d.width), input)
    })
}

/// What is sent beside the words, for the lab's choices `setup`.
fn practice(setup: &Setup, on_screen: Option<String>, device: (Width, Input)) -> Practice {
    Practice {
        modes: setup
            .choices
            .iter()
            .map(|(mode, choice)| (mode.key.to_owned(), (*choice).to_owned()))
            .collect(),
        on_screen,
        width: device.0,
        input: device.1,
    }
}

/// The button beside the practice buttons, and the dialog it opens. The
/// dialog lies over the page, so the canvas keeps its size and its ink.
/// `on_screen` is the letter or word being practiced, if one is.
#[component]
pub fn PracticeNoteButton(on_screen: Option<String>) -> Element {
    let mut open = use_signal(|| false);
    let mut button = use_signal(|| None::<Rc<MountedData>>);
    // Kept here, so closing the box to look at the letter again loses
    // nothing they wrote.
    let draft = use_signal(String::new);
    let experts = try_use_context::<ExpertState>();
    let session = try_use_context::<SessionState>();
    let in_session = session.is_some_and(|s| (s.phase)().session().is_some());
    let Some((name, token)) = experts.and_then(|e| offered((e.access)(), (e.trying)(), in_session))
    else {
        return rsx! {};
    };
    let mut close = move || {
        open.set(false);
        if let Some(button) = button() {
            spawn(async move {
                let _ = button.set_focus(true).await;
            });
        }
    };
    let on_screen_typed = on_screen.is_some() && shown(on_screen.as_deref()).is_none();
    rsx! {
        button {
            r#type: "button",
            class: "practice-note-button",
            "aria-label": "Note on this practice",
            "aria-haspopup": "dialog",
            onmounted: move |e| button.set(Some(e.data())),
            onclick: move |_| open.set(true),
            "Note"
            span { class: "practice-note-more", " on this practice" }
        }
        if open() {
            document::Link { rel: "stylesheet", href: NOTE_CSS }
            div { class: "practice-note-backdrop", onclick: move |_| close() }
            div {
                role: "dialog",
                "aria-modal": "true",
                "aria-labelledby": "practice-note-title",
                "data-trap": "practice-note",
                class: "practice-note",
                tabindex: "-1",
                onmounted: move |e| async move {
                    let _ = e.set_focus(true).await;
                },
                onkeydown: move |e| focus_trap::on_key(&e, "practice-note", close),
                div { class: "practice-note-head",
                    h2 { id: "practice-note-title", "Note on this practice" }
                    button { r#type: "button", class: "practice-note-quiet", onclick: move |_| close(), "Close" }
                }
                split::ExpertsPart {
                    part: split::Part::Note(PracticeNoteProps {
                        name,
                        token,
                        on_screen: shown(on_screen.as_deref()),
                        on_screen_typed,
                        draft,
                    }),
                }
            }
        }
    }
}

/// What the last send did.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Notice {
    Done(&'static str),
    Failed(String),
}

/// `words` cut to fit a picker's line.
fn short(words: &str) -> String {
    const MOST: usize = 70;
    if words.chars().count() <= MOST {
        return words.to_owned();
    }
    let cut: String = words.chars().take(MOST).collect();
    let cut = cut.rsplit_once(' ').map_or(cut.as_str(), |(head, _)| head);
    format!("{cut}…")
}

/// The open questions a practice page can answer: about the practice or
/// the look (a question about the letters is answered on Letters).
fn answerable(page: questions::QuestionsPage) -> Vec<questions::Question> {
    page.questions
        .into_iter()
        .filter(|q| q.outcome.is_none() && q.about != questions::About::Letters)
        .collect()
}

/// The box: what will be sent, the words, what they are about or the
/// question they answer, and Send.
#[component]
pub fn PracticeNote(
    name: String,
    token: Token,
    on_screen: Option<String>,
    /// Something typed is on screen, which is never sent.
    on_screen_typed: bool,
    draft: Signal<String>,
) -> Element {
    let mut draft = draft;
    let mut setup = use_signal(|| None::<(Setup, (Width, Input))>);
    let mut asked = use_signal(Vec::<questions::Question>::new);
    let mut question = use_signal(|| None::<String>);
    let mut choice = use_signal(|| None::<String>);
    let mut tags = use_signal(Vec::<String>::new);
    let mut busy = use_signal(|| false);
    let mut notice = use_signal(|| None::<Notice>);

    use_future(move || async move {
        let chosen = Settings::parse(
            &eval(&settings::load_js())
                .join::<String>()
                .await
                .unwrap_or_default(),
        );
        let kept = lab::saved_choices(&settings::learner(&chosen)).await;
        let answer = eval(DEVICE_JS).join::<String>().await.unwrap_or_default();
        setup.set(Some((kept, device(&answer))));
    });
    let reader = token.clone();
    use_future(move || {
        let token = reader.clone();
        async move {
            // Without the questions, it is still a note.
            if let Ok(page) = client::call::<questions::QuestionsPage, questions::Action>(
                &api_url(questions::PATH),
                &token.0,
                None,
            )
            .await
            {
                asked.set(answerable(page));
            }
        }
    });

    let practice = setup().map(|(s, device)| practice(&s, on_screen.clone(), device));
    let picked = question().and_then(|id| asked().into_iter().find(|q| q.id == id));
    let answering = picked.is_some();
    let ready = practice.is_some()
        && !busy()
        && (!draft.read().trim().is_empty() || (answering && choice.read().is_some()));
    let most = if answering {
        questions::MAX_TEXT
    } else {
        MAX_TEXT
    };
    let send = {
        let (practice, picked, name) = (practice.clone(), picked.clone(), name.clone());
        move |event: FormEvent| {
            event.prevent_default();
            let Some(practice) = practice.clone() else {
                return;
            };
            let (token, name, picked) = (token.0.clone(), name.clone(), picked.clone());
            let text = draft();
            spawn(async move {
                busy.set(true);
                let sent = match picked {
                    Some(q) => {
                        let answer = questions::Action::Answer {
                            question: q.id,
                            choice: choice(),
                            text,
                            name,
                            practice: Some(practice),
                        };
                        post(questions::PATH, &token, &answer).await.map(|()| {
                            "Your answer is saved, under Questions. Everyone using the experts' pages can see it now."
                        })
                    }
                    None => {
                        let note = Action::AddPractice {
                            tags: tags(),
                            text,
                            name,
                            practice,
                        };
                        post(PATH, &token, &note).await.map(|()| {
                            "Your note is saved, under Feedback. Everyone using the experts' pages can see it now."
                        })
                    }
                };
                // The words stay in the box when they weren't saved.
                notice.set(Some(match sent {
                    Ok(words) => {
                        draft.set(String::new());
                        tags.write().clear();
                        question.set(None);
                        choice.set(None);
                        Notice::Done(words)
                    }
                    Err(why) => Notice::Failed(why),
                }));
                busy.set(false);
            });
        }
    };

    rsx! {
        form { class: "practice-note-form", onsubmit: send,
            match notice() {
                Some(Notice::Done(words)) => rsx! { p { class: "practice-note-done", role: "status", "{words}" } },
                Some(Notice::Failed(words)) => rsx! { p { class: "practice-note-failed", role: "alert", "{words}" } },
                None => rsx! {},
            }
            if !asked.read().is_empty() {
                label { r#for: "practice-note-question", "Does it answer a question?" }
                select {
                    id: "practice-note-question",
                    onchange: move |e| {
                        let id = e.value();
                        question.set((!id.is_empty()).then_some(id));
                        choice.set(None);
                    },
                    option { value: "", selected: !answering, "No, it's a note" }
                    for q in asked() {
                        option {
                            key: "{q.id}",
                            value: "{q.id}",
                            selected: question.read().as_deref() == Some(q.id.as_str()),
                            "{short(&q.words)}"
                        }
                    }
                }
            }
            if let Some(q) = picked.as_ref() {
                p { "{q.words}" }
                if !q.choices.is_empty() {
                    fieldset {
                        legend { "Your answer" }
                        for c in q.choices.iter().cloned() {
                            label { key: "{c}",
                                input {
                                    r#type: "radio",
                                    name: "practice-note-choice",
                                    checked: choice.read().as_deref() == Some(c.as_str()),
                                    onchange: { let c = c.clone(); move |_| choice.set(Some(c.clone())) },
                                }
                                "{c}"
                            }
                        }
                    }
                }
            } else {
                fieldset {
                    legend { "What it is about" }
                    for tag in PRACTICE_TAGS {
                        label { key: "{tag}",
                            input {
                                r#type: "checkbox",
                                checked: tags.read().iter().any(|t| t == tag),
                                onchange: move |e| {
                                    let mut tags = tags.write();
                                    tags.retain(|t| t != tag);
                                    if e.checked() {
                                        tags.push(tag.to_owned());
                                    }
                                },
                            }
                            "{tag}"
                        }
                    }
                }
            }
            label { r#for: "practice-note-text",
                if picked.as_ref().is_some_and(|q| !q.choices.is_empty()) { "In your own words (if you like)" } else { "What did you find?" }
            }
            textarea {
                id: "practice-note-text",
                rows: "4",
                maxlength: "{most}",
                value: "{draft}",
                oninput: move |e| draft.set(e.value()),
            }
            p { "Sent with it:" }
            match practice {
                Some(practice) => rsx! { SetupChips { practice } },
                None => rsx! { p { class: "practice-note-small", role: "status", "Reading the setup…" } },
            }
            if on_screen_typed {
                p { class: "practice-note-small",
                    "The word on screen isn't sent: it isn't one of the course's own."
                }
            }
            p { class: "practice-note-small",
                "Signed as {name}. Your tracing is never sent. Never write about a learner here."
            }
            button { r#type: "submit", disabled: !ready,
                if busy() { "Sending…" } else if answering { "Send answer" } else { "Send note" }
            }
        }
    }
}

/// Send `action` to `path`; the page it answers isn't shown here.
async fn post<A: serde::Serialize>(path: &str, token: &str, action: &A) -> Result<(), String> {
    client::call::<serde::de::IgnoredAny, A>(&api_url(path), token, Some(action))
        .await
        .map(|_| ())
}

#[cfg(test)]
mod tests;
