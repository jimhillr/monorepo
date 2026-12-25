//! Acting for a school: adding one, joining one with another teacher's
//! code, and agreeing again after the school notice changed. Each shows
//! the notice's terms and the list that goes home, and sends the version
//! shown, only once the teacher ticks that they agree.

use super::Desk;
use super::home_list::HomeWords;
use crate::guardian_mode::typed;
use crate::schools::wire::{School, SchoolsAction, SchoolsPage};
use dioxus::prelude::*;

/// Add a school: its name and the terms.
#[component]
pub fn AddSchool(page: SchoolsPage, desk: Desk) -> Element {
    let mut name = use_signal(String::new);
    let mut agreed = use_signal(|| false);
    let notice = page.notice;
    // Empty again once a school is added, or when the terms change.
    use_effect(use_reactive((&page.schools.len(), &notice), move |_| {
        name.set(String::new());
        agreed.set(false);
    }));
    let ready = !name().trim().is_empty() && agreed();
    rsx! {
        form { "aria-label": "Add a school", class: "eel-stack",
            onsubmit: move |e: FormEvent| {
                e.prevent_default();
                desk.on_action.call(SchoolsAction::AddSchool { name: name().trim().to_owned(), notice });
            },
            label { class: "eel-field",
                "The school's name"
                input {
                    r#type: "text",
                    name: "school-name",
                    maxlength: 60,
                    autocomplete: "off",
                    class: "eel-input",
                    value: "{name}",
                    oninput: move |e| name.set(e.value()),
                }
            }
            Terms { page, agreed }
            button { r#type: "submit", class: "eel-button", disabled: desk.busy || !ready, "Add the school" }
        }
    }
}

/// Join a school with the code another of its teachers made.
#[component]
pub fn JoinSchool(page: SchoolsPage, desk: Desk) -> Element {
    let mut code = use_signal(String::new);
    let mut wrong = use_signal(|| false);
    let mut agreed = use_signal(|| false);
    let notice = page.notice;
    use_effect(use_reactive((&page.schools.len(), &notice), move |_| {
        code.set(String::new());
        agreed.set(false);
    }));
    let ready = !code().trim().is_empty() && agreed();
    rsx! {
        form { "aria-label": "Join a school", class: "eel-stack",
            onsubmit: move |e: FormEvent| {
                e.prevent_default();
                match typed(&code()) {
                    Some(code) => {
                        wrong.set(false);
                        desk.on_action.call(SchoolsAction::JoinSchool { code, notice });
                    }
                    None => wrong.set(true),
                }
            },
            p { class: "eel-note", "Another teacher at your school makes the code in their My class. You then act for every class and learner of the school, as they do." }
            label { class: "eel-field",
                "The code you were given"
                input {
                    r#type: "text",
                    name: "school-code",
                    autocomplete: "off",
                    autocapitalize: "characters",
                    spellcheck: "false",
                    placeholder: "K7M2-QX9P-WR",
                    class: "eel-input",
                    value: "{code}",
                    oninput: move |e| code.set(e.value()),
                }
            }
            if wrong() {
                p { role: "alert", class: "eel-failed", "A code is 10 letters and numbers, such as K7M2-QX9P-WR." }
            }
            Terms { page, agreed }
            button { r#type: "submit", class: "eel-button", disabled: desk.busy || !ready, "Join the school" }
        }
    }
}

/// Agree again for `school`, whose teachers agreed to an older notice: no
/// learner is added until they do.
#[component]
pub fn AgreeAgain(school: School, page: SchoolsPage, desk: Desk) -> Element {
    let agreed = use_signal(|| false);
    let notice = page.notice;
    let id = school.id.clone();
    rsx! {
        form { class: "agree-again eel-stack", "aria-label": "Agree to the new terms for {school.name}",
            onsubmit: move |e: FormEvent| {
                e.prevent_default();
                desk.on_action.call(SchoolsAction::AgreeTerms { school: id.clone(), notice });
            },
            p { class: "eel-strong", "The school terms changed. Read them and agree again before you add another learner here." }
            if !page.changed.is_empty() {
                p { "{page.changed}" }
            }
            Terms { page, agreed }
            button { r#type: "submit", class: "eel-button", disabled: desk.busy || !agreed(), "Agree for {school.name}" }
        }
    }
}

/// The notice's terms, the list that goes home, and the tick that agrees.
#[component]
fn Terms(page: SchoolsPage, agreed: Signal<bool>) -> Element {
    let mut agreed = agreed;
    rsx! {
        div { class: "school-terms eel-stack",
            p { class: "eel-strong", "What you agree to for the school" }
            ul { class: "eel-plain",
                for (i, term) in page.terms.into_iter().enumerate() { li { key: "{i}", "{term}" } }
            }
            p { class: "eel-strong", "The list you give each family" }
            div { class: "eel-quote", HomeWords { home: page.home } }
            label { class: "eel-check eel-tall",
                input {
                    r#type: "checkbox",
                    name: "school-agree",
                    checked: agreed(),
                    onchange: move |e| agreed.set(e.checked()),
                }
                "I've read this, all of it is true for me, and I agree to it for the school."
            }
        }
    }
}
