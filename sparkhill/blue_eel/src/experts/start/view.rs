//! The Start here page. [`StartView`] only renders what it is given, so
//! the SSR tests check it natively.

use dioxus::document::eval;
use dioxus::prelude::*;
use sparkhill_tracing::letters::{LetterSet, Letters};
use sparkhill_tracing::modes::TRACING_CHECK;
use sparkhill_tracing::setup_link::Setup;

use super::wire::{EACH, PATH, Progress};
use super::{Got, Standing, show_js};
use crate::Route;
use crate::components::learner_session::SessionState;
use crate::experts::learners::client;
use crate::experts::{ExpertState, LabSeed};

/// What the page's buttons open.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Open {
    Questions,
    Letters,
    Lab,
    Tracings,
}

/// The page, for the expert with `token`. The admin never has it in their
/// left bar, so they get no button to hide it.
#[component]
pub fn StartPage(token: String, admin: bool) -> Element {
    let progress = use_resource(move || {
        let token = token.clone();
        async move { client::call::<Progress>(&crate::experts::api_url(PATH), &token, None).await }
    });
    let experts = try_use_context::<ExpertState>();
    let account = try_use_context::<SessionState>().map(|s| s.account);
    let in_left_bar =
        (!admin).then(|| account.is_none_or(|a| a.read().as_ref().is_none_or(|a| a.start_here)));
    let on_open = EventHandler::new(move |open: Open| {
        if let Some(state) = experts {
            set_up(state, open);
        }
        navigator().push(match open {
            Open::Questions => Route::Questions {},
            Open::Letters => Route::Lettering {},
            Open::Lab => Route::PracticeLab {},
            Open::Tracings => Route::Tracings {},
        });
    });
    let on_show = EventHandler::new(move |show: bool| {
        eval(&show_js(show));
        if let Some(mut account) = account {
            account.with_mut(|account| {
                if let Some(account) = account.as_mut() {
                    account.start_here = show;
                }
            });
        }
    });
    rsx! {
        StartView { progress: progress.read().clone(), in_left_bar, on_open, on_show }
    }
}

/// Sets up the view a step opens: Letters at the newest version, or the
/// Practice lab on the check that labels and saves a tracing.
fn set_up(state: ExpertState, open: Open) {
    match open {
        Open::Letters => {
            let mut letters = state.letters;
            letters.set(Letters::of(LetterSet::LATEST));
        }
        Open::Lab => {
            let mut seed = state.lab_seed;
            seed.set(Some(LabSeed {
                setup: Setup::default().with(TRACING_CHECK.key, "compare"),
                words: "Set up to save tracings. Select Save and try it, then trace, pick a label and save each one.",
            }));
        }
        Open::Questions | Open::Tracings => {}
    }
}

/// The three steps with `progress`: `None` while it loads. `in_left_bar`
/// is `None` for someone whose left bar never has the page.
#[component]
pub fn StartView(
    progress: Option<Result<Progress, String>>,
    in_left_bar: Option<bool>,
    on_open: EventHandler<Open>,
    on_show: EventHandler<bool>,
) -> Element {
    let got = progress
        .as_ref()
        .and_then(|p| p.as_ref().ok())
        .map(|p| (super::questions(p), super::letters(p), super::tracings(p)));
    let (questions, letters, tracings) = match got {
        Some((q, l, t)) => (Some(q), Some(l), Some(t)),
        None => (None, None, None),
    };
    rsx! {
        h1 { "Start here" }
        p { class: "manage-lead",
            "Three things help Blue Eel most. Do them in any order, a little at a time: this page keeps count of what you've sent."
        }
        match progress {
            None => rsx! { p { class: "feedback-quiet", role: "status", "Loading how far you've got…" } },
            Some(Err(error)) => rsx! { p { class: "feedback-notice feedback-failed", role: "alert", "{error}" } },
            Some(Ok(_)) => rsx! {},
        }
        ol { class: "start-steps",
            Step { id: "questions", title: "Answer the open questions", got: questions,
                p {
                    "What Blue Eel needs to know before it changes something. Each question opens what it asks about, so you can try it first."
                }
                OpenButton { open: Open::Questions, words: "Open the questions", on_open }
            }
            Step { id: "letters", title: "Look over the letters", got: letters,
                p {
                    "Go through all 52 letters at the newest version, {LetterSet::LATEST.version()}, and leave a note on each one whose shape, stroke order, direction or start point is wrong."
                }
                OpenButton { open: Open::Letters, words: "Open the letters", on_open }
            }
            Step { id: "tracings", title: "Save and upload labeled tracings", got: tracings,
                p {
                    "Trace each letter about {EACH} times on a tablet, some well and some with a mistake on purpose, and say which is which. They will show how often Blue Eel's check agrees with you."
                }
                p {
                    "The Practice lab opens ready to save them. When you have some, upload the files under Tracings, up to 20 at a time. Adults' tracings only, never a child's."
                }
                OpenButton { open: Open::Lab, words: "Open the Practice lab", on_open }
                OpenButton { open: Open::Tracings, words: "Upload tracings", on_open }
            }
        }
        match in_left_bar {
            Some(true) => rsx! {
                p { class: "start-hide",
                    button { class: "manage-link-button", r#type: "button", onclick: move |_| on_show.call(false),
                        "Hide Start here"
                    }
                    span { class: "feedback-quiet", "Takes it out of the left bar on this device. Questions then comes first." }
                }
            },
            Some(false) => rsx! {
                p { class: "start-hide",
                    button { class: "manage-link-button", r#type: "button", onclick: move |_| on_show.call(true),
                        "Keep Start here in the left bar"
                    }
                    span { class: "feedback-quiet", role: "status", "Start here is hidden from the left bar on this device." }
                }
            },
            None => rsx! {},
        }
    }
}

/// One step: its title, how far they have got (once known), what to do and
/// the buttons that open it.
#[component]
fn Step(id: &'static str, title: &'static str, got: Option<Got>, children: Element) -> Element {
    rsx! {
        li { class: "start-step",
            section { "aria-labelledby": "start-{id}",
                h2 { id: "start-{id}", "{title}" }
                if let Some(got) = got {
                    p {
                        span {
                            class: if got.standing == Standing::Done { "feedback-chip start-done" } else { "feedback-chip" },
                            "{got.standing.word()}"
                        }
                        " {got.words}"
                    }
                }
                {children}
            }
        }
    }
}

#[component]
fn OpenButton(open: Open, words: &'static str, on_open: EventHandler<Open>) -> Element {
    rsx! {
        button { class: "manage-link-button start-open", r#type: "button", onclick: move |_| on_open.call(open),
            "{words}"
        }
    }
}
