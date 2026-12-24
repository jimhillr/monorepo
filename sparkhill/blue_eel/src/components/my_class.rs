//! My class, an educator's home (sparkhill decision 0008 items 6 and 9).
//! A newcomer gets **Set up your class**: about you (the adult question,
//! answered as someone who teaches), then **Make a program**, which they
//! can **Try it here** and **Share it as a link** at once, before any
//! family is linked. Afterwards the page lists their programs, the
//! learners whose program they may set (their own, and those a guardian
//! shared with them for programs, decision 0006 item 10), and, below,
//! their invitation to hand to a family with the shares waiting for a
//! signed consent form (`experts/learners/held.rs`). An educator with the
//! `school_accounts` flag also has their schools there
//! (`components/schools.rs`).
//!
//! [`ClassPanel`] and [`AboutYou`] only render what they are given, so the
//! SSR tests check them natively; [`MyClass`] loads both pages and sends
//! what the educator does.

#[cfg(test)]
mod flow_tests;
mod program_form;
#[cfg(test)]
mod tests;

use crate::components::learner_session::Picture;
use crate::components::my_learners::{
    BUTTON, CARD, FAILED, FIELD, INPUT, NOTE, NoticeList, QUIET_BUTTON,
};
use crate::components::schools::MySchools;
use crate::experts::learners::held::HeldGrants;
use crate::grants::wire::Kind;
use crate::guardian_mode::wire::{GUARDIAN_PATH, GuardianAction, GuardianPage, NoticeItem, Role};
use crate::guardian_mode::{self};
use crate::learner_session::{Answer, call_path_js};
use crate::programs::wire::{
    MAX_PROGRAMS, Program, ProgramLearner, ProgramsAction, ProgramsPage, Via,
};
use crate::programs::{self, practice_path};
use dioxus::document::eval;
use dioxus::prelude::*;
pub use program_form::ProgramForm;

const STEP: &str = "margin: 0; font-size: 1.05rem; color: #072A40;";
const DONE: &str = "margin: 0; color: #0E7A80; font-weight: 600;";
const LINK: &str = "color: #0E7A80; font-weight: 600; min-height: 44px; display: inline-flex; align-items: center;";

/// `GET` (no `action`) or `POST` one to the guardian route with `token`:
/// the adult question lives there for every role.
async fn send_adult(token: &str, action: Option<&GuardianAction>) -> Result<GuardianPage, String> {
    let body = action.and_then(|a| serde_json::to_string(a).ok());
    let answer = Answer::parse(
        &eval(&call_path_js(GUARDIAN_PATH, token, body.as_deref()))
            .join::<String>()
            .await
            .unwrap_or_default(),
    );
    guardian_mode::read(answer.status, &answer.body)
}

/// Whether the adult on `page` has confirmed they teach.
#[must_use]
pub fn teaches(page: &GuardianPage) -> bool {
    page.adult.as_ref().is_some_and(|a| a.educator)
}

/// The call that copies `text` to the clipboard, answering whether it
/// could (`clipboard.copy` in `device.js`).
#[must_use]
pub fn copy_js(text: &str) -> String {
    crate::device::call("clipboard.copy", text)
}

/// My class for the adult with `token`.
#[component]
pub fn MyClass(token: String) -> Element {
    let mut adult = use_signal(|| None::<Result<GuardianPage, String>>);
    let mut page = use_signal(|| None::<Result<ProgramsPage, String>>);
    let mut error = use_signal(|| None::<String>);
    let mut busy = use_signal(|| false);
    let mut origin = use_signal(String::new);
    let grants_on = use_signal(|| false);
    let loading = token.clone();
    use_future(move || {
        let token = loading.clone();
        async move {
            origin.set(
                eval(&crate::device::call("address.origin", ()))
                    .join::<String>()
                    .await
                    .unwrap_or_default(),
            );
            let first = send_adult(&token, None).await;
            if first.as_ref().is_ok_and(teaches) {
                page.set(Some(programs::send(&token, None).await));
            }
            adult.set(Some(first));
        }
    });
    let confirming = token.clone();
    let on_adult = EventHandler::new(move |action: GuardianAction| {
        let token = confirming.clone();
        spawn(async move {
            busy.set(true);
            error.set(None);
            match send_adult(&token, Some(&action)).await {
                Ok(next) => {
                    if teaches(&next) {
                        page.set(Some(programs::send(&token, None).await));
                    }
                    adult.set(Some(Ok(next)));
                }
                Err(words) => error.set(Some(words)),
            }
            busy.set(false);
        });
    });
    let acting = token.clone();
    let on_action = EventHandler::new(move |action: ProgramsAction| {
        let token = acting.clone();
        spawn(async move {
            busy.set(true);
            error.set(None);
            match programs::send(&token, Some(&action)).await {
                Ok(next) => page.set(Some(Ok(next))),
                Err(words) => error.set(Some(words)),
            }
            busy.set(false);
        });
    });
    // A learner added or removed at school changes the class's list.
    let rereading = token.clone();
    let on_school_changed = move |()| {
        let token = rereading.clone();
        spawn(async move {
            if let Ok(next) = programs::send(&token, None).await {
                page.set(Some(Ok(next)));
            }
        });
    };
    let on_copy = EventHandler::new(move |link: String| {
        spawn(async move {
            let copied = eval(&copy_js(&link))
                .join::<String>()
                .await
                .unwrap_or_default();
            if copied != "yes" {
                error.set(Some(
                    "Blue Eel couldn't copy it here. Select the link and copy it yourself.".into(),
                ));
            }
        });
    });
    let loaded_adult = adult.read().clone();
    let loaded = page.read().clone();
    rsx! {
        match loaded_adult {
            None => rsx! { p { style: NOTE, role: "status", "Reading your class…" } },
            Some(Err(words)) => rsx! { p { style: FAILED, role: "alert", "{words}" } },
            Some(Ok(adult_page)) if !teaches(&adult_page) => rsx! {
                AboutYou {
                    notice: adult_page.notice,
                    items: adult_page.notice_items.clone(),
                    busy: busy(),
                    error: error(),
                    on_action: on_adult,
                }
            },
            Some(Ok(_)) => rsx! {
                match loaded {
                    None => rsx! { p { style: NOTE, role: "status", "Reading your programs…" } },
                    Some(Err(words)) => rsx! { p { style: FAILED, role: "alert", "{words}" } },
                    Some(Ok(page)) => rsx! {
                        ClassPanel { page, origin: origin(), busy: busy(), error: error(), on_action, on_copy }
                    },
                }
                MySchools { token: token.clone(), on_changed: on_school_changed }
                section { class: "class-families", "aria-labelledby": "families-title",
                    style: "display: flex; flex-direction: column; gap: 8px;",
                    h2 { id: "families-title", style: "margin: 0; color: #178CA4; font-size: 1.2rem;", "Families who share with you" }
                    p { style: NOTE,
                        "To see a learner's progress and set their program, their guardian approves your invitation for that learner and signs a consent form you upload."
                    }
                    HeldGrants { token: token.clone(), on: grants_on, kind: Kind::Educator }
                    if !grants_on() {
                        p { class: "class-invite-later", style: NOTE,
                            "Inviting families isn't open yet. Your programs already work as practice links."
                        }
                    }
                }
            },
        }
    }
}

/// Set up your class, step 1: the neutral adult question, answered as
/// someone who teaches, with what Blue Eel keeps, sent together.
#[component]
pub fn AboutYou(
    notice: u32,
    items: Vec<NoticeItem>,
    busy: bool,
    error: Option<String>,
    on_action: EventHandler<GuardianAction>,
) -> Element {
    let mut year = use_signal(String::new);
    let mut wrong = use_signal(|| false);
    rsx! {
        section { class: "set-up-class", "aria-labelledby": "set-up-class-title",
            style: "display: flex; flex-direction: column; gap: 12px;",
            h2 { id: "set-up-class-title", style: "margin: 0; color: #178CA4; font-size: 1.25rem;", "Set up your class" }
            p { style: NOTE,
                "About you first, then make a program your class can practice at once. Nobody's learner is shared with you until their guardian says so."
            }
            form {
                style: "display: flex; flex-direction: column; gap: 12px;",
                onsubmit: move |e: FormEvent| {
                    e.prevent_default();
                    match year().trim().parse::<u16>() {
                        Ok(birth_year) => {
                            wrong.set(false);
                            on_action.call(GuardianAction::ConfirmAdult { role: Role::Educator, birth_year, notice });
                        }
                        Err(_) => wrong.set(true),
                    }
                },
                div { style: CARD,
                    h3 { style: STEP, "Step 1 of 3: About you" }
                    label { style: FIELD,
                        "What year were you born?"
                        input {
                            r#type: "text",
                            name: "birth-year",
                            inputmode: "numeric",
                            autocomplete: "off",
                            maxlength: 4,
                            style: INPUT,
                            value: "{year}",
                            oninput: move |e| year.set(e.value()),
                        }
                    }
                    if wrong() {
                        p { role: "alert", style: FAILED, "Type the year as four digits." }
                    }
                    p { style: NOTE, "We use it once and never keep it." }
                    details {
                        summary { "What Blue Eel keeps (notice version {notice})" }
                        NoticeList { items }
                    }
                    p { style: "margin: 0;", "Continuing says you teach and agree to what Blue Eel keeps." }
                    button { r#type: "submit", style: BUTTON, disabled: busy, "Agree and continue" }
                }
            }
            if let Some(words) = error {
                p { role: "alert", style: FAILED, "{words}" }
            }
            h3 { style: STEP, "Step 2 of 3: Make a program" }
            h3 { style: STEP, "Step 3 of 3: Share it" }
        }
    }
}

/// The programs and the class for `page`. `origin` is Blue Eel's own,
/// for the practice links; `error` the last action's refusal.
#[component]
pub fn ClassPanel(
    page: ProgramsPage,
    origin: String,
    busy: bool,
    error: Option<String>,
    on_action: EventHandler<ProgramsAction>,
    on_copy: EventHandler<String>,
) -> Element {
    let mut editing = use_signal(|| None::<Program>);
    let first_run = page.programs.is_empty();
    let mine: Vec<Program> = page.programs.clone();
    rsx! {
        section { class: "class-programs", "aria-labelledby": "programs-title",
            style: "display: flex; flex-direction: column; gap: 12px;",
            if first_run {
                h2 { id: "programs-title", style: "margin: 0; color: #178CA4; font-size: 1.25rem;", "Set up your class" }
                p { class: "set-up-done", style: DONE, "Step 1 of 3, about you: done." }
                p { style: NOTE,
                    "A program is the letters and words your class practices, and how. Make one, try it here, then share it as a link: anyone who opens it practices those letters on their own device, with no account."
                }
            } else {
                h2 { id: "programs-title", style: "margin: 0; color: #178CA4; font-size: 1.25rem;", "Your programs" }
            }
            if let Some(words) = error {
                p { role: "alert", style: FAILED, "{words}" }
            }
            for program in page.programs.clone() {
                if editing().is_some_and(|e| e.id == program.id) {
                    ProgramForm {
                        key: "edit-{program.id}",
                        title: format!("Change {}", program.name),
                        editing: Some(program.clone()),
                        busy,
                        on_action: move |a| { editing.set(None); on_action.call(a); },
                        on_cancel: move |()| editing.set(None),
                    }
                } else {
                    ProgramCard {
                        key: "{program.id}",
                        program: program.clone(),
                        origin: origin.clone(),
                        on_action,
                        on_copy,
                        on_edit: move |p| editing.set(Some(p)),
                    }
                }
            }
            if mine.len() >= MAX_PROGRAMS {
                p { style: NOTE, "You keep {MAX_PROGRAMS} programs, the most there is room for. Remove one to make another." }
            } else {
            ProgramForm {
                // A new key once a program is made empties the form.
                key: "make-{mine.len()}",
                title: if first_run { "Step 2 of 3: Make a program".to_owned() } else { "Make a program".to_owned() },
                editing: None,
                busy,
                on_action,
                on_cancel: None,
            }
            }
            if first_run {
                h3 { style: STEP, "Step 3 of 3: Share it" }
                p { style: NOTE, "Once your program is made, its Share it as a link gives you the address to hand out." }
            }
        }
        section { class: "class-learners", "aria-labelledby": "class-title",
            style: "display: flex; flex-direction: column; gap: 8px;",
            h2 { id: "class-title", style: "margin: 0; color: #178CA4; font-size: 1.2rem;", "Your class" }
            if page.learners.is_empty() {
                p { class: "class-empty", style: NOTE,
                    "No learner is in your class yet. Make your invitation below and hand it to a family: once their guardian approves, the learner is here and you can set their program."
                }
            }
            for learner in page.learners.clone() {
                ClassLearner { key: "{learner.id}", learner, programs: mine.clone(), busy, on_action }
            }
        }
    }
}

/// One program: what it practices, Try it here, Share it as a link,
/// Change and Remove.
#[component]
fn ProgramCard(
    program: Program,
    origin: String,
    on_action: EventHandler<ProgramsAction>,
    on_copy: EventHandler<String>,
    on_edit: EventHandler<Program>,
) -> Element {
    let path = practice_path(&program);
    let link = format!("{origin}{path}");
    let copied = link.clone();
    let technique = if program.technique.is_empty() {
        "the learner's own technique".to_owned()
    } else {
        program.technique.clone()
    };
    let words = program.practice.join(", ");
    let remove = program.id.clone();
    let edit = program.clone();
    rsx! {
        article { class: "program-card", style: CARD,
            h3 { style: "margin: 0; font-size: 1.05rem;", "{program.name}" }
            p { style: "margin: 0;", "{words}, with {technique}." }
            div { style: "display: flex; flex-wrap: wrap; gap: 8px; align-items: center;",
                // A new tab, so this one stays signed in (the token is in
                // memory only).
                a { href: "{path}", target: "_blank", rel: "noopener", style: LINK,
                    "aria-label": "Try it here: {program.name}",
                    "Try it here"
                }
                button { r#type: "button", style: QUIET_BUTTON,
                    "aria-label": "Change {program.name}",
                    onclick: move |_| on_edit.call(edit.clone()),
                    "Change"
                }
                button { r#type: "button", style: QUIET_BUTTON,
                    "aria-label": "Remove {program.name}",
                    onclick: move |_| on_action.call(ProgramsAction::Remove { program: remove.clone() }),
                    "Remove"
                }
            }
            details { class: "program-share",
                summary { style: "min-height: 44px; cursor: pointer;", "Share it as a link" }
                p { style: NOTE,
                    "Anyone who opens this link practices these letters on their own device, with no account. It carries the letters and the technique, never your name or a learner's."
                }
                input {
                    r#type: "text",
                    readonly: true,
                    style: "{INPUT} width: 100%; box-sizing: border-box;",
                    "aria-label": "The link for {program.name}",
                    value: "{link}",
                }
                button { r#type: "button", style: BUTTON,
                    onclick: move |_| on_copy.call(copied.clone()),
                    "Copy the link"
                }
            }
        }
    }
}

/// One learner whose program the adult may set, with the program they
/// practice and a choice of the adult's own.
#[component]
fn ClassLearner(
    learner: ProgramLearner,
    programs: Vec<Program>,
    busy: bool,
    on_action: EventHandler<ProgramsAction>,
) -> Element {
    let how = match learner.via {
        Via::Guardian => "Your learner",
        Via::Grant => "Shared with you by their guardian",
        Via::School => "In your class at school",
    };
    let current = learner.program.clone();
    let now = current
        .as_ref()
        .map_or_else(|| "Blue Eel's usual course".to_owned(), |p| p.name.clone());
    let chosen = current.as_ref().map(|p| p.id.clone()).unwrap_or_default();
    let id = learner.id.clone();
    // Another adult's program they practice stays listed so it reads true.
    let theirs = current.filter(|p| !programs.iter().any(|m| m.id == p.id));
    rsx! {
        article { class: "class-learner", style: CARD,
            div { style: "display: flex; align-items: center; gap: 8px;",
                Picture { name: learner.avatar.clone(), size: 32 }
                h3 { style: "margin: 0; font-size: 1.05rem;", "{learner.nickname}" }
            }
            p { style: NOTE, "{how}. Practicing: {now}." }
            label { style: FIELD,
                "Program for {learner.nickname}"
                select {
                    name: "learner-program",
                    style: INPUT,
                    disabled: busy,
                    onchange: move |e| {
                        let value = e.value();
                        on_action.call(ProgramsAction::Assign {
                            learner: id.clone(),
                            program: (!value.is_empty()).then_some(value),
                        });
                    },
                    option { value: "", selected: chosen.is_empty(), "Blue Eel's usual course" }
                    if let Some(other) = theirs {
                        option { value: "{other.id}", selected: true, disabled: true, "{other.name} (set by someone else)" }
                    }
                    for program in programs {
                        option { value: "{program.id}", selected: chosen == program.id, "{program.name}" }
                    }
                }
            }
        }
    }
}
