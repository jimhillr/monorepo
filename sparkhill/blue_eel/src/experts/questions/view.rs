//! The Questions page. Everything here reads [`Questions`] from the page's
//! context, so the SSR tests give it questions without a server.

use dioxus::prelude::*;
use sparkhill_tracing::letters::{LetterSet, Letters};
use sparkhill_tracing::setup_link::Setup;

use super::wire::{About, Action, Answer, MAX_TEXT, Question};
use super::{Notice, Questions};
use crate::Route;
use crate::experts::feedback::{SetupChips, date, version_label};
use crate::experts::whats_new::NewMark;
use crate::experts::{ExpertState, LabSeed};

/// Every question: the open ones to answer, then the answered ones with
/// their outcomes.
#[component]
pub fn QuestionsView() -> Element {
    let questions = use_context::<Questions>();
    let page = questions.page.read().clone();
    rsx! {
        h1 { "Questions" }
        p { class: "manage-lead",
            "What Blue Eel needs to know from its domain experts. Open a question to try what it asks about, then send your answer. Everyone using the experts' pages sees your answer and your name."
        }
        NoticeLine {}
        match page {
            None => rsx! { p { class: "feedback-quiet", role: "status", "Loading the questions…" } },
            Some(Err(error)) => rsx! { p { class: "feedback-notice feedback-failed", role: "alert", "{error}" } },
            Some(Ok(page)) => {
                let (open, answered): (Vec<Question>, Vec<Question>) =
                    page.questions.into_iter().partition(|q| q.outcome.is_none());
                rsx! {
                    section { class: "questions", "aria-labelledby": "questions-open",
                        h2 { id: "questions-open",
                            if open.len() == 1 { "1 open question" } else { "{open.len()} open questions" }
                        }
                        if open.is_empty() {
                            p { class: "feedback-quiet", "No open questions right now. Thank you." }
                        }
                        ul { class: "question-list",
                            for question in open {
                                QuestionItem { key: "{question.id}", question }
                            }
                        }
                    }
                    if !answered.is_empty() {
                        section { class: "questions", "aria-labelledby": "questions-answered",
                            h2 { id: "questions-answered", "Answered" }
                            ul { class: "question-list",
                                for question in answered {
                                    QuestionItem { key: "{question.id}", question }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// What the last change did.
#[component]
fn NoticeLine() -> Element {
    let questions = use_context::<Questions>();
    let notice = questions.notice.read().clone();
    rsx! {
        match notice {
            Some(Notice::Done(text)) => rsx! { p { class: "feedback-notice feedback-done", role: "status", "{text}" } },
            Some(Notice::Failed(text)) => rsx! { p { class: "feedback-notice feedback-failed", role: "alert", "{text}" } },
            None => rsx! {},
        }
    }
}

/// `2026-12-22` as `Dec 22, 2026`; anything else as it is.
#[must_use]
pub fn asked_on(day: &str) -> String {
    let parts: Vec<&str> = day.split('-').collect();
    let months = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    match parts.as_slice() {
        [year, month, d] => month
            .parse::<usize>()
            .ok()
            .and_then(|m| months.get(m.wrapping_sub(1)))
            .zip(d.parse::<u32>().ok())
            .map_or_else(|| day.to_owned(), |(m, d)| format!("{m} {d}, {year}")),
        _ => day.to_owned(),
    }
}

/// What the question's Open button says.
#[must_use]
pub fn open_words(question: &Question) -> String {
    match question.about {
        About::Practice | About::Look => "Try it in the Practice lab".to_owned(),
        About::Letters => format!(
            "Open the letters at {}",
            version_label(question.version.as_deref().unwrap_or_default())
        ),
    }
}

/// A lab choice as the lab names it: `While drawing: on`.
#[must_use]
pub fn lab_words(mode: &str, choice: &str) -> String {
    sparkhill_tracing::modes::declared(mode).map_or_else(
        || format!("{mode}: {choice}"),
        |m| format!("{}: {}", m.name, crate::modes::choice_label(m, choice)),
    )
}

/// The Practice lab setup a question asks to try.
#[must_use]
pub fn lab_setup(question: &Question) -> Setup {
    question
        .lab
        .iter()
        .fold(Setup::default(), |setup, c| setup.with(&c.mode, &c.choice))
}

/// One question: its words, the button that opens what it is about, the
/// answers, the answer form while it is open, and for the admin the
/// outcome form or Reopen.
#[component]
fn QuestionItem(question: Question) -> Element {
    let questions = use_context::<Questions>();
    let may_close = questions.loaded().is_some_and(|p| p.may_close);
    let busy = (questions.busy)();
    let experts = try_use_context::<ExpertState>();
    let open_it = {
        let question = question.clone();
        move |_| {
            if let Some(state) = experts {
                match question.about {
                    About::Practice | About::Look => {
                        let mut seed = state.lab_seed;
                        seed.set(Some(LabSeed {
                            setup: lab_setup(&question),
                            words: "Set up for the question. Save and try it to practise with it.",
                        }));
                        navigator().push(Route::PracticeLab {});
                    }
                    About::Letters => {
                        let mut letters = state.letters;
                        let set = LetterSet::parse(question.version.as_deref().unwrap_or_default());
                        letters.set(Letters::of(set));
                        navigator().push(Route::Lettering {});
                    }
                }
            }
        }
    };
    let id = question.id.clone();
    let heading = format!("question-{id}");
    let reopen = {
        let questions = questions.clone();
        let id = id.clone();
        move |_| {
            questions.send(
                Action::Reopen {
                    question: id.clone(),
                },
                Vec::new(),
            )
        }
    };
    rsx! {
        li { class: "question",
            article { "aria-labelledby": "{heading}",
                h3 { id: "{heading}", class: "question-words", "{question.words}" }
                p { class: "feedback-by",
                    "Asked {asked_on(&question.asked)} "
                    if question.new {
                        NewMark {}
                    }
                }
                if !question.lab.is_empty() {
                    p { class: "feedback-chips", "aria-label": "Practice lab setup",
                        for c in question.lab.iter() {
                            span { key: "{c.mode}", class: "feedback-chip", "{lab_words(&c.mode, &c.choice)}" }
                        }
                    }
                }
                button { class: "manage-link-button question-open", r#type: "button", onclick: open_it,
                    "{open_words(&question)}"
                }
                if let Some(outcome) = question.outcome.clone() {
                    div { class: "question-outcome",
                        p { strong { "Outcome: " } "{outcome.text}" }
                        p { class: "feedback-by",
                            "{outcome.by}, {date::day(outcome.at)} "
                            if outcome.new {
                                NewMark {}
                            }
                        }
                        if may_close {
                            button { class: "manage-link-button", disabled: busy, onclick: reopen, "Reopen" }
                        }
                    }
                }
                if question.answers.is_empty() {
                    p { class: "feedback-quiet",
                        if question.outcome.is_none() { "No answers yet." } else { "It closed with no answers." }
                    }
                } else {
                    ul { class: "feedback-replies question-answers", "aria-label": "Answers",
                        for answer in question.answers.iter().cloned() {
                            AnswerItem { key: "{answer.id}", answer }
                        }
                    }
                }
                if question.outcome.is_none() {
                    AnswerForm { question: question.clone() }
                    if may_close {
                        CloseForm { id: id.clone() }
                    }
                }
            }
        }
    }
}

/// One answer, its replies and a reply box.
#[component]
fn AnswerItem(answer: Answer) -> Element {
    let questions = use_context::<Questions>();
    let busy = (questions.busy)();
    let reply = use_signal(String::new);
    let id = answer.id.clone();
    let send_reply = {
        let questions = questions.clone();
        let id = id.clone();
        move |event: FormEvent| {
            event.prevent_default();
            questions.send(
                Action::Reply {
                    answer: id.clone(),
                    text: reply(),
                    name: questions.name.clone(),
                },
                vec![reply],
            );
        }
    };
    rsx! {
        li { class: "question-answer",
            if let Some(choice) = answer.choice.as_ref() {
                p { class: "feedback-chips", span { class: "feedback-chip", "{choice}" } }
            }
            if !answer.text.is_empty() {
                p { class: "feedback-text", "{answer.text}" }
            }
            if let Some(practice) = answer.practice.as_ref() {
                SetupChips { practice: practice.clone() }
            }
            p { class: "feedback-by",
                "{answer.author}, {date::day(answer.at)} "
                if answer.new {
                    NewMark {}
                }
            }
            if !answer.replies.is_empty() {
                ul { class: "feedback-replies",
                    for (i, r) in answer.replies.iter().enumerate() {
                        li { key: "{i}",
                            p { class: "feedback-text", "{r.text}" }
                            p { class: "feedback-by",
                                "{r.author}, {date::day(r.at)} "
                                if r.new {
                                    NewMark {}
                                }
                            }
                        }
                    }
                }
            }
            form { class: "feedback-reply", onsubmit: send_reply,
                label { r#for: "reply-{id}", "Reply" }
                input {
                    id: "reply-{id}",
                    r#type: "text",
                    maxlength: "{MAX_TEXT}",
                    value: "{reply}",
                    oninput: { let mut reply = reply; move |e: FormEvent| reply.set(e.value()) },
                }
                button {
                    class: "manage-button",
                    r#type: "submit",
                    disabled: busy || reply.read().trim().is_empty(),
                    "Reply"
                }
            }
        }
    }
}

/// The answer form: a choice, when the question offers some, and words.
#[component]
fn AnswerForm(question: Question) -> Element {
    let questions = use_context::<Questions>();
    let busy = (questions.busy)();
    let draft = use_signal(String::new);
    let mut choice = use_signal(|| None::<String>);
    let id = question.id.clone();
    let send = {
        let questions = questions.clone();
        let id = id.clone();
        move |event: FormEvent| {
            event.prevent_default();
            questions.send(
                Action::Answer {
                    question: id.clone(),
                    choice: choice(),
                    text: draft(),
                    name: questions.name.clone(),
                    practice: None,
                },
                vec![draft],
            );
        }
    };
    let ready = choice.read().is_some() || !draft.read().trim().is_empty();
    rsx! {
        form { class: "feedback-form question-form", onsubmit: send,
            if !question.choices.is_empty() {
                fieldset { class: "feedback-tags",
                    legend { "Your answer" }
                    for c in question.choices.iter().cloned() {
                        label { key: "{c}", class: "manage-check",
                            input {
                                r#type: "radio",
                                name: "choice-{id}",
                                value: "{c}",
                                checked: choice.read().as_deref() == Some(c.as_str()),
                                onchange: { let c = c.clone(); move |_| choice.set(Some(c.clone())) },
                            }
                            "{c}"
                        }
                    }
                }
            }
            label { r#for: "answer-{id}",
                if question.choices.is_empty() { "Your answer" } else { "In your own words (if you like)" }
            }
            textarea {
                id: "answer-{id}",
                rows: "4",
                maxlength: "{MAX_TEXT}",
                value: "{draft}",
                oninput: { let mut draft = draft; move |e: FormEvent| draft.set(e.value()) },
            }
            p { class: "feedback-quiet",
                "Signed as {questions.name}. Never write about a learner here."
            }
            button {
                class: "manage-button",
                r#type: "submit",
                disabled: busy || !ready,
                if busy { "Sending…" } else { "Send answer" }
            }
        }
    }
}

/// The admin closes question `id` with an outcome in their own words.
#[component]
fn CloseForm(id: String) -> Element {
    let questions = use_context::<Questions>();
    let busy = (questions.busy)();
    let outcome = use_signal(String::new);
    let close = {
        let questions = questions.clone();
        let id = id.clone();
        move |event: FormEvent| {
            event.prevent_default();
            questions.send(
                Action::Close {
                    question: id.clone(),
                    outcome: outcome(),
                    name: questions.name.clone(),
                },
                vec![outcome],
            );
        }
    };
    rsx! {
        form { class: "feedback-form question-close", onsubmit: close,
            label { r#for: "outcome-{id}", "Outcome, in your own words" }
            textarea {
                id: "outcome-{id}",
                rows: "2",
                maxlength: "{MAX_TEXT}",
                value: "{outcome}",
                oninput: { let mut outcome = outcome; move |e: FormEvent| outcome.set(e.value()) },
            }
            button {
                class: "manage-link-button",
                r#type: "submit",
                disabled: busy || outcome.read().trim().is_empty(),
                "Close the question"
            }
        }
    }
}
