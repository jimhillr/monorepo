//! **Your students**, on My students (sparkhill decision 0002 item 6,
//! decision 0006 item 10): one card for each learner a guardian shared with
//! the educator, with the consent form while it waits, the educator's own
//! program for them, their practice on this tablet (`students/practice.rs`)
//! and how they are doing; then the educator's own learners, and inviting
//! a family. Each share is one learner with one educator: there is no
//! class, and no educator adds a child.
//!
//! These parts only render what they are given and say what was pressed
//! through the [`Desk`]; `components/my_students.rs` loads and sends. An
//! answer shows beside what was pressed ([`Said`]), since the page can be
//! long.

mod practice;

use crate::components::grants::{CallYou, FAMILY_SEES, GrantCodeCard};
use crate::components::learner_data::clear_tablet::ClearTablet;
use crate::components::learner_data::date;
use crate::components::learner_session::Picture;
use crate::components::my_students::ProgramForm;
use crate::experts::learners::held::FormSteps;
use crate::experts::learners::practice::PracticeView;
use crate::experts::learners::wire::Practice;
use crate::grants::wire::{GrantsAction, GrantsPage, Held, Kind, Scope};
use crate::grants::{TEACHING, closed, scope_list};
use crate::learner_session::Learner;
use crate::programs::wire::{MAX_PROGRAMS, ProgramLearner, ProgramsAction, ProgramsPage, Via};
use dioxus::prelude::*;
use practice::StartPractice;

/// The answer to the last thing the educator did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Said {
    /// Where it shows: a learner's ID, or a part of the page such as
    /// [`TOP`].
    pub at: String,
    pub words: String,
    /// Whether it is a refusal.
    pub failed: bool,
}

/// Something to do to a guardian's share, and what to say of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ask {
    pub action: GrantsAction,
    /// Where a refusal shows.
    pub refused_at: String,
    /// Where, and in which words, it says it is done.
    pub done_at: String,
    pub done: String,
}

/// A student's practice to start on this tablet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Begin {
    pub learner: Learner,
    pub minutes: u16,
}

/// What every part needs to act and answer.
#[derive(Debug, Clone, PartialEq)]
pub struct Desk {
    pub busy: bool,
    pub said: Option<Said>,
    /// The educator's programs, and the learners whose program they set.
    pub programs: ProgramsPage,
    pub on_program: EventHandler<ProgramsAction>,
    pub on_grant: EventHandler<Ask>,
    pub on_start: EventHandler<Begin>,
}

/// The top of the students, for what is about no one of them.
const TOP: &str = "students";

/// The learners in `grants`, or why they can't be read, then the
/// educator's own, then inviting a family.
#[component]
pub fn YourStudents(grants: Result<GrantsPage, String>, desk: Desk) -> Element {
    let page = grants.as_ref().ok().cloned();
    let held: Vec<Held> = page.as_ref().map(|p| p.held.clone()).unwrap_or_default();
    let held: Vec<Held> = held
        .into_iter()
        .filter(|h| h.kind == Kind::Educator)
        .collect();
    let opened = page
        .as_ref()
        .and_then(|p| Some((p.opened.clone()?, p.practice.clone().unwrap_or_default())));
    // A share has its own card, so only the learner's own guardian's are
    // left here.
    let own: Vec<ProgramLearner> = desk
        .programs
        .learners
        .iter()
        .filter(|l| !held.iter().any(|h| h.learner == l.id))
        .cloned()
        .collect();
    let empty = own.is_empty() && held.is_empty();
    rsx! {
        section { class: "students eel-stack eel-gap-12", "aria-labelledby": "students-title",
            h2 { id: "students-title", class: "eel-title eel-title-3", "Your students" }
            Answer { at: TOP, said: desk.said.clone() }
            for one in held {
                StudentCard {
                    key: "{one.id}",
                    opened: opened.clone().filter(|(h, _)| h.id == one.id).map(|(_, p)| p),
                    held: one,
                    desk: desk.clone(),
                }
            }
            for learner in own {
                OwnLearner { key: "{learner.id}", learner, desk: desk.clone() }
            }
            match grants {
                Err(words) if closed(&words) => rsx! {
                    p { class: "invite-later eel-note",
                        "Inviting families isn't open yet. Your programs already work as practice links."
                    }
                },
                Err(words) => rsx! { p { role: "alert", class: "eel-failed", "{words}" } },
                Ok(page) => rsx! { Invite { page, empty, desk } },
            }
        }
    }
}

/// Inviting a family: a link for one parent, who shares one learner.
#[component]
fn Invite(page: GrantsPage, empty: bool, desk: Desk) -> Element {
    let name = use_signal(String::new);
    rsx! {
        if empty {
            p { class: "students-empty eel-note",
                "Nobody shares a learner with you yet. Make an invitation and hand it to a parent: they share their child with you from their own account."
            }
        }
        if let Some(code) = page.code {
            GrantCodeCard { code }
        }
        div { class: "eel-stack",
            p { class: "eel-note",
                "An invitation is for one family. It asks for {scope_list(TEACHING)}, never drawings. The parent picks the learner, and signs a consent form you upload here."
            }
            CallYou { name, sees: FAMILY_SEES }
            button {
                r#type: "button",
                class: if empty { "eel-button" } else { "eel-button-quiet" },
                disabled: desk.busy,
                onclick: move |_| desk.on_grant.call(Ask {
                    action: GrantsAction::FollowLink {
                        kind: Kind::Educator,
                        scopes: TEACHING.to_vec(),
                        name: name().trim().to_owned(),
                    },
                    refused_at: TOP.to_owned(),
                    done_at: TOP.to_owned(),
                    done: "The invitation is ready, below. Blue Eel shows it only now.".to_owned(),
                }),
                "Invite a family"
            }
        }
    }
}

/// One student: a learner whose guardian shared them with the educator,
/// with the practice in `opened` if it was just opened.
#[component]
fn StudentCard(held: Held, opened: Option<Practice>, desk: Desk) -> Element {
    let name = held.nickname.clone();
    let id = held.learner.clone();
    let ends = date(held.expires_at);
    let shows = held.scopes.contains(&Scope::Progress) || held.scopes.contains(&Scope::Drawings);
    let sessions = held.scopes.contains(&Scope::Sessions);
    let open = held.id.clone();
    rsx! {
        article { class: "student-card eel-card", "aria-label": "{name}",
            div { class: "eel-with-picture",
                Picture { name: held.avatar.clone(), size: 32 }
                h3 { class: "eel-heading eel-heading-2", "{name}" }
            }
            Answer { at: id.clone(), said: desk.said.clone() }
            if held.waiting_for_form {
                p { class: "eel-plain",
                    "{name}'s guardian said yes to {scope_list(&held.scopes)}. Nothing is shared until you upload the consent form they signed, and the request ends by itself on {ends}."
                }
                Form { held, desk }
            } else {
                p { class: "eel-note", "Shared with you until {ends}: {scope_list(&held.scopes)}." }
                ProgramPicker { learner: id.clone(), desk: desk.clone() }
                if sessions {
                    StartPractice { held: held.clone(), desk: desk.clone() }
                }
                if shows {
                    button {
                        r#type: "button",
                        class: "eel-button-quiet",
                        disabled: desk.busy,
                        onclick: {
                            let id = id.clone();
                            move |_| desk.on_grant.call(Ask {
                                action: GrantsAction::Open { grant: open.clone() },
                                refused_at: id.clone(),
                                done_at: id.clone(),
                                done: String::new(),
                            })
                        },
                        "See how {name} is doing"
                    }
                }
                if let Some(practice) = opened {
                    PracticeView { held: held.clone(), practice }
                }
                More { held, desk }
            }
        }
    }
}

/// What is rarely needed: ending the share, and clearing the tablet.
#[component]
fn More(held: Held, desk: Desk) -> Element {
    let name = held.nickname.clone();
    rsx! {
        details { class: "student-more",
            summary { class: "eel-summary", "More for {name}" }
            div { class: "eel-row eel-row-center",
                Confirm {
                    ask: "Stop teaching {name}",
                    says: "{name}'s share with you ends at once, with the progress and the program you see here. {name} stays with their family. Their practice stays on this tablet unless you clear it first.",
                    yes: "Yes, stop teaching {name}",
                    busy: desk.busy,
                    on_yes: {
                        let ask = Ask {
                            action: GrantsAction::Revoke { grant: held.id.clone() },
                            refused_at: held.learner.clone(),
                            done_at: TOP.to_owned(),
                            done: format!("{name} is no longer shared with you, and stays with their family."),
                        };
                        move |()| desk.on_grant.call(ask.clone())
                    },
                }
            }
            ClearTablet { id: held.learner.clone(), nickname: name, busy: desk.busy }
        }
    }
}

/// The consent form of a learner whose guardian approved the share, until
/// the educator uploads it signed (Jim, 2026-12-21).
#[component]
fn Form(held: Held, desk: Desk) -> Element {
    let (id, name) = (held.learner.clone(), held.nickname.clone());
    rsx! {
        FormSteps {
            grant: held.id,
            nickname: held.nickname,
            kind: held.kind,
            scopes: held.scopes,
            on_action: move |action: GrantsAction| {
                let (done_at, done) = if matches!(action, GrantsAction::Revoke { .. }) {
                    (TOP.to_owned(), format!("You declined {name}. Nothing was shared."))
                } else {
                    (id.clone(), format!("{name}'s signed form is in, and {name} is shared with you."))
                };
                desk.on_grant.call(Ask { action, refused_at: id.clone(), done_at, done });
            },
        }
    }
}

/// One of the educator's own learners, as their guardian.
#[component]
fn OwnLearner(learner: ProgramLearner, desk: Desk) -> Element {
    let how = match learner.via {
        Via::Guardian => "Your learner",
        Via::Grant => "Shared with you by their guardian",
    };
    let now = learner
        .program
        .as_ref()
        .map_or("Blue Eel's usual course", |p| p.name.as_str());
    rsx! {
        article { class: "own-learner eel-card",
            div { class: "eel-with-picture",
                Picture { name: learner.avatar.clone(), size: 32 }
                h3 { class: "eel-heading eel-heading-2", "{learner.nickname}" }
            }
            p { class: "eel-note", "{how}. Practicing: {now}." }
            Answer { at: learner.id.clone(), said: desk.said.clone() }
            ProgramPicker { learner: learner.id.clone(), desk }
        }
    }
}

/// The educator's program for `learner`: one of theirs, or a new one made
/// for them. Nothing for a learner whose program they can't set.
#[component]
fn ProgramPicker(learner: String, desk: Desk) -> Element {
    let Some(found) = desk.programs.learners.iter().find(|l| l.id == learner) else {
        return rsx! {};
    };
    let nickname = found.nickname.clone();
    let programs = desk.programs.programs.clone();
    let current = found.program.clone();
    let chosen = current.as_ref().map(|p| p.id.clone()).unwrap_or_default();
    // The other guardian's program for a learner of their own.
    let theirs = current.filter(|p| !programs.iter().any(|m| m.id == p.id));
    let count = programs.len();
    let id = learner.clone();
    rsx! {
        if count > 0 || theirs.is_some() {
            label { class: "eel-field",
                "Program for {nickname}"
                select {
                    name: "learner-program",
                    class: "eel-input",
                    disabled: desk.busy,
                    onchange: move |e| {
                        let value = e.value();
                        desk.on_program.call(ProgramsAction::Assign {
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
        if count < MAX_PROGRAMS {
            // A new key once a program is made empties and closes it.
            details { key: "for-{learner}-{count}", class: "student-program",
                summary { class: "eel-summary", "Make a program for {nickname}" }
                ProgramForm {
                    title: "A program for {nickname}",
                    editing: None,
                    learner,
                    busy: desk.busy,
                    on_action: desk.on_program,
                    on_cancel: None,
                }
            }
        }
    }
}

/// What the page answers at `at`, if the last answer belongs there. The
/// `status` is always on the page, so a screen reader hears it change.
#[component]
pub fn Answer(at: String, said: Option<Said>) -> Element {
    let told = said
        .clone()
        .filter(|s| s.at == at && !s.failed && !s.words.is_empty());
    rsx! {
        div { role: "status",
            if let Some(told) = told {
                p { class: "students-said eel-done", "{told.words}" }
            }
        }
        Refused { at, said }
    }
}

/// The last answer, if it is a refusal that belongs at `at`.
#[component]
pub fn Refused(at: String, said: Option<Said>) -> Element {
    match said.filter(|s| s.at == at && s.failed) {
        Some(said) => rsx! { p { role: "alert", class: "eel-failed", "{said.words}" } },
        None => rsx! {},
    }
}

/// A step that can't be undone: `ask`, which names who or what it is
/// about, opens it, `says` tells what goes,
/// and only `yes` does it.
#[component]
fn Confirm(
    ask: String,
    says: String,
    yes: String,
    busy: bool,
    on_yes: EventHandler<()>,
) -> Element {
    let mut open = use_signal(|| false);
    rsx! {
        button {
            r#type: "button",
            class: "eel-button-quiet",
            aria_expanded: "{open}",
            onclick: move |_| open.toggle(),
            "{ask}"
        }
        if open() {
            div { class: "student-confirm eel-stack", role: "group", aria_label: "{ask}",
                p { class: "eel-plain", "{says}" }
                div { class: "eel-row eel-row-center",
                    button {
                        r#type: "button",
                        class: "eel-button-end",
                        disabled: busy,
                        onclick: move |_| {
                            open.set(false);
                            on_yes.call(());
                        },
                        "{yes}"
                    }
                    button {
                        r#type: "button",
                        class: "eel-button-quiet",
                        onclick: move |_| open.set(false),
                        "Cancel"
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests;
