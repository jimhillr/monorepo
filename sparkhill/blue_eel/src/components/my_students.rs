//! My students, an educator's home (sparkhill decision 0008 items 6 and 9).
//! A newcomer gets **Set up your page**: about you (the adult question,
//! answered as someone who teaches), then **Make a program**, which they
//! can **Try it here** and **Share it as a link** at once, before any
//! family is linked. Once a family shares a learner, **Your students**
//! comes first (`components/students.rs`): each one with their own program
//! and practice. Below are the programs.
//!
//! [`Programs`] and [`AboutYou`] only render what they are given, so the
//! SSR tests check them natively; [`MyStudents`] loads everything and sends
//! what the educator does. An answer shows beside what was pressed.

#[cfg(test)]
mod flow_tests;
mod program_form;
#[cfg(test)]
mod tests;

use crate::SettingsSaved;
use crate::components::age::{BirthYear, TurnedAway, use_age};
use crate::components::learner_session::SessionState;
use crate::components::my_learners::NoticeList;
use crate::components::new_notice::NewNotice;
use crate::components::students::{Ask, Begin, Desk, Refused, Said, YourStudents};
use crate::grants;
use crate::grants::wire::{GrantsPage, Kind};
use crate::guardian_mode::wire::{GUARDIAN_PATH, GuardianAction, GuardianPage, NoticeItem, Role};
use crate::guardian_mode::{self};
use crate::learner_session::{Answer, call_path_js, educator_start_action};
use crate::pages::start_session::{Start, begin, program_of};
use crate::programs::wire::{MAX_PROGRAMS, Program, ProgramsAction, ProgramsPage};
use crate::programs::{self, practice_path};
use dioxus::document::eval;
use dioxus::prelude::*;
pub use program_form::ProgramForm;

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

/// Everything My students shows, as last read.
#[derive(Clone, Copy)]
struct Shelf {
    programs: Signal<Option<Result<ProgramsPage, String>>>,
    grants: Signal<Option<Result<GrantsPage, String>>>,
}

impl Shelf {
    /// Reads both for the educator with `token`, at once.
    fn read(self, token: &str) {
        let Shelf {
            mut programs,
            mut grants,
        } = self;
        let (one, two) = (token.to_owned(), token.to_owned());
        spawn(async move { programs.set(Some(programs::send(&one, None).await)) });
        spawn(async move { grants.set(Some(grants::send(&two, None).await)) });
    }
}

/// Where an answer about the programs shows.
const PROGRAMS: &str = "programs";

/// The learner `action` is about, if it is about one.
fn learner_of(action: &ProgramsAction) -> Option<&String> {
    match action {
        ProgramsAction::Assign { learner, .. } => Some(learner),
        ProgramsAction::Make { learner, .. } => learner.as_ref(),
        _ => None,
    }
}

/// What `learner`'s card says once their program changed, from the `page`
/// read after it.
fn practices(page: &ProgramsPage, learner: &str) -> String {
    page.learners
        .iter()
        .find(|l| l.id == learner)
        .map(|l| {
            let program = l
                .program
                .as_ref()
                .map_or("Blue Eel's usual course", |p| p.name.as_str());
            format!("{} practices {program} with you now.", l.nickname)
        })
        .unwrap_or_default()
}

/// My students for the adult with `token`.
#[component]
pub fn MyStudents(token: String) -> Element {
    let mut adult = use_signal(|| None::<Result<GuardianPage, String>>);
    let mut error = use_signal(|| None::<String>);
    let mut said = use_signal(|| None::<Said>);
    let mut busy = use_signal(|| false);
    let mut origin = use_signal(String::new);
    let shelf = Shelf {
        programs: use_signal(|| None),
        grants: use_signal(|| None),
    };
    let state = try_use_context::<SessionState>();
    let saves = try_use_context::<SettingsSaved>().map(|s| s.0);
    // Only inside the router: the app always has one, a test may not.
    let nav = try_use_context::<dioxus::router::RouterContext>().map(|_| navigator());
    let mut tell = move |at: String, words: String, failed: bool| {
        said.set(Some(Said { at, words, failed }));
    };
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
                shelf.read(&token);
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
                        shelf.read(&token);
                    }
                    adult.set(Some(Ok(next)));
                }
                Err(words) => error.set(Some(words)),
            }
            busy.set(false);
        });
    });
    let acting = token.clone();
    let on_program = EventHandler::new(move |action: ProgramsAction| {
        let token = acting.clone();
        let mut programs = shelf.programs;
        spawn(async move {
            busy.set(true);
            said.set(None);
            let learner = learner_of(&action).cloned();
            match programs::send(&token, Some(&action)).await {
                Ok(next) => {
                    if let Some(learner) = learner {
                        let words = practices(&next, &learner);
                        tell(learner, words, false);
                    }
                    programs.set(Some(Ok(next)));
                }
                Err(words) => tell(learner.unwrap_or_else(|| PROGRAMS.to_owned()), words, true),
            }
            busy.set(false);
        });
    });
    let sharing = token.clone();
    let on_grant = EventHandler::new(move |ask: Ask| {
        let token = sharing.clone();
        let mut grants = shelf.grants;
        spawn(async move {
            busy.set(true);
            said.set(None);
            match grants::send(&token, Some(&ask.action)).await {
                Ok(next) => {
                    grants.set(Some(Ok(next)));
                    // Who they may set a program for changed with it. What
                    // can't be read stays as it was.
                    let mut programs = shelf.programs;
                    if let Ok(next) = programs::send(&token, None).await {
                        programs.set(Some(Ok(next)));
                    }
                    tell(ask.done_at, ask.done, false);
                }
                Err(words) => tell(ask.refused_at, words, true),
            }
            busy.set(false);
        });
    });
    let on_copy = EventHandler::new(move |(at, text): (String, String)| {
        spawn(async move {
            let copied = eval(&copy_js(&text))
                .join::<String>()
                .await
                .is_ok_and(|answer| answer == "yes");
            let words = if copied {
                "Copied."
            } else {
                "Blue Eel couldn't copy it here. Select the link and copy it yourself."
            };
            tell(at, words.to_owned(), !copied);
        });
    });
    let starting = token.clone();
    let on_start = EventHandler::new(move |asked: Begin| {
        let token = starting.clone();
        let Some(state) = state else { return };
        let program = match &*shelf.programs.peek() {
            Some(Ok(page)) => program_of(&asked.learner.id, &page.learners),
            _ => None,
        };
        spawn(async move {
            busy.set(true);
            said.set(None);
            let at = asked.learner.id.clone();
            let action = educator_start_action(&at, asked.minutes);
            let start = Start::by_educator(program.as_ref(), asked.minutes);
            match begin(token, asked.learner, &action, start, state, saves).await {
                Ok(route) => {
                    if let Some(nav) = nav {
                        nav.push(route);
                    }
                }
                Err(words) => tell(at, words, true),
            }
            busy.set(false);
        });
    });
    let loaded_adult = adult.read().clone();
    let programs = shelf.programs.read().clone();
    let grants = shelf.grants.read().clone();
    rsx! {
        document::Link { rel: "stylesheet", href: crate::experts::EXPERTS_CSS }
        match loaded_adult {
            None => rsx! { p { class: "eel-note", role: "status", "Reading your students…" } },
            Some(Err(words)) => rsx! { p { class: "eel-failed", role: "alert", "{words}" } },
            Some(Ok(adult_page)) if !teaches(&adult_page) => rsx! {
                AboutYou {
                    notice: adult_page.notice,
                    items: adult_page.notice_items.clone(),
                    confirmed: adult_page.adult.as_ref().is_some_and(|a| a.guardian),
                    busy: busy(),
                    error: error(),
                    on_action: on_adult,
                }
            },
            Some(Ok(adult_page)) => rsx! {
                if let Some(changed) = adult_page.agree_again.clone() {
                    if let Some(words) = error() {
                        p { class: "eel-failed", role: "alert", "{words}" }
                    }
                    NewNotice {
                        changed,
                        notice: adult_page.notice,
                        items: adult_page.notice_items.clone(),
                        busy: busy(),
                        on_action: on_adult,
                    }
                }
                match (programs, grants) {
                    // Both at once, so nothing on the page moves.
                    (None, _) | (_, None) => rsx! { p { class: "eel-note", role: "status", "Reading your students…" } },
                    (Some(Err(words)), _) => rsx! { p { class: "eel-failed", role: "alert", "{words}" } },
                    (Some(Ok(page)), Some(grants)) => rsx! {
                        StudentsPanel {
                            origin: origin(),
                            grants,
                            desk: Desk {
                                busy: busy(),
                                said: said(),
                                programs: page,
                                on_program,
                                on_grant,
                                on_start,
                            },
                            on_copy,
                        }
                    },
                }
            },
        }
    }
}

/// Your students first, then the programs; the other way round while there
/// is nobody to teach.
#[component]
pub fn StudentsPanel(
    origin: String,
    grants: Result<GrantsPage, String>,
    desk: Desk,
    on_copy: EventHandler<(String, String)>,
) -> Element {
    let held = grants
        .as_ref()
        .is_ok_and(|g| g.held.iter().any(|h| h.kind == Kind::Educator));
    let first = held || !desk.programs.learners.is_empty();
    rsx! {
        if first {
            YourStudents { grants: grants.clone(), desk: desk.clone() }
        }
        Programs { origin, first_run: !first && desk.programs.programs.is_empty(), desk: desk.clone(), on_copy }
        if !first {
            YourStudents { grants, desk }
        }
    }
}

/// Set up your page, step 1: the neutral adult question, answered as
/// someone who teaches, with what Blue Eel keeps, sent together. A
/// guardian (`confirmed`) isn't asked the year again.
#[component]
pub fn AboutYou(
    notice: u32,
    items: Vec<NoticeItem>,
    confirmed: bool,
    busy: bool,
    error: Option<String>,
    on_action: EventHandler<GuardianAction>,
) -> Element {
    let age = use_age();
    let year = use_signal(String::new);
    let mut wrong = use_signal(|| None::<&'static str>);
    if !confirmed && age.turned_away() {
        return rsx! { TurnedAway {} };
    }
    rsx! {
        section { class: "set-up-page eel-stack eel-gap-12", "aria-labelledby": "set-up-page-title",
            h2 { id: "set-up-page-title", class: "eel-title eel-title-2", "Set up your page" }
            p { class: "eel-note",
                "About you first, then make a program your students can practice at once. Nobody's learner is shared with you until their guardian says so."
            }
            form {
                class: "eel-stack eel-gap-12",
                onsubmit: move |e: FormEvent| {
                    e.prevent_default();
                    spawn(async move {
                        match age.answer(confirmed, &year()).await {
                            Ok(birth_year) => {
                                wrong.set(None);
                                on_action.call(GuardianAction::ConfirmAdult { role: Role::Educator, birth_year, notice });
                            }
                            Err(words) => wrong.set(words),
                        }
                    });
                },
                div { class: "eel-card",
                    h3 { class: "eel-step", "Step 1 of 3: About you" }
                    if confirmed {
                        p { class: "eel-plain", "You already confirmed you are an adult, so there is nothing to fill in here." }
                    } else {
                        BirthYear { year, wrong: wrong() }
                    }
                    details {
                        summary { "What Blue Eel keeps (notice version {notice})" }
                        NoticeList { items }
                    }
                    p { class: "eel-plain", "Continuing says you teach and agree to what Blue Eel keeps." }
                    button { r#type: "submit", class: "eel-button", disabled: busy, "Agree and continue" }
                }
            }
            if let Some(words) = error {
                p { role: "alert", class: "eel-failed", "{words}" }
            }
            h3 { class: "eel-step", "Step 2 of 3: Make a program" }
            h3 { class: "eel-step", "Step 3 of 3: Share it" }
        }
    }
}

/// The educator's programs. `origin` is Blue Eel's own, for the practice
/// links. `first_run` is for a newcomer with nobody to teach yet.
#[component]
fn Programs(
    origin: String,
    first_run: bool,
    desk: Desk,
    on_copy: EventHandler<(String, String)>,
) -> Element {
    let page = desk.programs.clone();
    let busy = desk.busy;
    let on_action = desk.on_program;
    let mut editing = use_signal(|| None::<Program>);
    let count = page.programs.len();
    rsx! {
        section { class: "educator-programs eel-stack eel-gap-12", "aria-labelledby": "programs-title",
            if first_run {
                h2 { id: "programs-title", class: "eel-title eel-title-2", "Set up your page" }
                p { class: "set-up-done eel-done", "Step 1 of 3, about you: done." }
            } else {
                h2 { id: "programs-title", class: "eel-title eel-title-2", "Your programs" }
            }
            if count == 0 {
                p { class: "eel-note",
                    "A program is the letters and words your students practice, and how. Make one, try it here, then share it as a link: anyone who opens it practices those letters on their own device, with no account."
                }
            }
            Refused { at: PROGRAMS, said: desk.said.clone() }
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
                        on_copy: move |link| on_copy.call((PROGRAMS.to_owned(), link)),
                        on_edit: move |p| editing.set(Some(p)),
                    }
                }
            }
            if count >= MAX_PROGRAMS {
                p { class: "eel-note", "You keep {MAX_PROGRAMS} programs, the most there is room for. Remove one to make another." }
            } else if count == 0 {
                ProgramForm {
                    title: if first_run { "Step 2 of 3: Make a program".to_owned() } else { "Make a program".to_owned() },
                    editing: None,
                    busy,
                    on_action,
                    on_cancel: None,
                }
            } else {
                // A new key once a program is made empties and closes it.
                details { key: "make-{count}", class: "make-program eel-card",
                    summary { class: "eel-summary", "Make another program" }
                    ProgramForm {
                        title: "Make a program".to_owned(),
                        editing: None,
                        busy,
                        on_action,
                        on_cancel: None,
                    }
                }
            }
            if first_run {
                h3 { class: "eel-step", "Step 3 of 3: Share it" }
                p { class: "eel-note", "Once your program is made, its Share it as a link gives you the address to hand out." }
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
        article { class: "program-card eel-card",
            h3 { class: "eel-heading eel-heading-2", "{program.name}" }
            p { class: "eel-plain", "{words}, with {technique}." }
            div { class: "eel-row eel-row-center",
                // A new tab, so this one stays signed in (the token is in
                // memory only).
                a { href: "{path}", target: "_blank", rel: "noopener", class: "eel-link",
                    "aria-label": "Try it here: {program.name}",
                    "Try it here"
                }
                button { r#type: "button", class: "eel-button-quiet",
                    "aria-label": "Change {program.name}",
                    onclick: move |_| on_edit.call(edit.clone()),
                    "Change"
                }
                button { r#type: "button", class: "eel-button-quiet",
                    "aria-label": "Remove {program.name}",
                    onclick: move |_| on_action.call(ProgramsAction::Remove { program: remove.clone() }),
                    "Remove"
                }
            }
            details { class: "program-share",
                summary { class: "eel-tall eel-press", "Share it as a link" }
                p { class: "eel-note",
                    "Anyone who opens this link practices these letters on their own device, with no account. It carries the letters and the technique, never your name or a learner's."
                }
                input {
                    r#type: "text",
                    readonly: true,
                    class: "eel-input eel-input-wide",
                    "aria-label": "The link for {program.name}",
                    value: "{link}",
                }
                button { r#type: "button", class: "eel-button",
                    onclick: move |_| on_copy.call(copied.clone()),
                    "Copy the link"
                }
            }
        }
    }
}
