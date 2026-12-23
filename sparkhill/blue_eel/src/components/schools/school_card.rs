//! One school the teacher acts for: its classes, adding one, inviting
//! another teacher, and leaving or ending the school.

use super::adding::AgreeAgain;
use super::class_card::ClassCard;
use super::{Answer, CODE, COLUMN, Confirm, Desk, ROW, SUMMARY};
use crate::components::learner_data::date;
use crate::components::my_learners::{BUTTON, CARD, FIELD, INPUT, NOTE, QUIET_BUTTON};
use crate::guardian_mode::spaced;
use crate::schools::wire::{
    EducatorInvite, MAX_CLASS_SECONDS, MAX_CLASSES, MAX_SCHOOL_EDUCATORS, School, SchoolsAction,
    SchoolsPage,
};
use dioxus::prelude::*;

const DAY: u64 = 24 * 60 * 60;

/// Who acts for `school`, the reader included.
fn teachers(school: &School) -> String {
    match school.educators {
        0 | 1 => "You are its only teacher on Blue Eel.".to_owned(),
        2 => "You and 1 other teacher act for it.".to_owned(),
        n => format!("You and {} other teachers act for it.", n - 1),
    }
}

/// `count` learners, in words.
fn learners(count: usize) -> String {
    if count == 1 {
        "1 learner".to_owned()
    } else {
        format!("{count} learners")
    }
}

/// What ending `school` does.
fn end_says(school: &School) -> String {
    let all = school.classes.iter().flat_map(|c| &c.learners);
    let claimed = all.clone().filter(|l| l.claimed).count();
    let deleted = all.count() - claimed;
    let mut says = format!(
        "Every class at {} ends now, for every teacher there.",
        school.name
    );
    if deleted > 0 {
        says.push_str(&format!(
            " {} no guardian claimed: deleted at once, which can't be undone.",
            learners(deleted)
        ));
    }
    if claimed > 0 {
        says.push_str(&format!(
            " {} a guardian claimed: kept by their guardian.",
            learners(claimed)
        ));
    }
    says
}

/// `school` on the teacher's `page`.
#[component]
pub fn SchoolCard(school: School, page: SchoolsPage, desk: Desk) -> Element {
    let id = school.id.clone();
    let (inviting, leaving, ending) = (id.clone(), id.clone(), id.clone());
    let current = school.terms == page.notice;
    let on_action = desk.on_action;
    let invite = page.invite.clone().filter(|i| i.school == id);
    rsx! {
        article { class: "school-card", style: "{CARD} gap: 12px;", "aria-label": "{school.name}",
            h3 { style: "margin: 0; font-size: 1.1rem;", "{school.name}" }
            p { class: "school-teachers", style: NOTE, "{teachers(&school)}" }
            Answer { at: id.clone(), said: desk.said.clone() }
            if !current {
                AgreeAgain { key: "agree-{page.notice}", school: school.clone(), page: page.clone(), desk: desk.clone() }
            }
            for class in school.classes.clone() {
                ClassCard { key: "{class.id}", class, open: current, code: page.code.clone(), progress: page.progress.clone(), desk: desk.clone() }
            }
            if school.classes.len() < MAX_CLASSES {
                details { class: "add-class", open: school.classes.is_empty(),
                    summary { style: SUMMARY, "Add a class" }
                    AddClass { school: school.clone(), desk: desk.clone() }
                }
            } else {
                p { style: NOTE, "{school.name} has {MAX_CLASSES} classes, the most there is room for at once." }
            }
            if let Some(invite) = invite {
                InviteCard { invite, school: school.name.clone(), desk: desk.clone() }
            }
            div { style: ROW,
                if (school.educators as usize) < MAX_SCHOOL_EDUCATORS {
                    button {
                        r#type: "button",
                        style: QUIET_BUTTON,
                        disabled: desk.busy,
                        aria_label: "Invite another teacher to {school.name}",
                        onclick: move |_| on_action.call(SchoolsAction::InviteEducator { school: inviting.clone() }),
                        "Invite another teacher"
                    }
                }
                if school.educators > 1 {
                    Confirm {
                        ask: "Leave {school.name}",
                        says: "You no longer see or change {school.name}'s classes and learners. They stay with its other teachers. To come back, you need a new code from one of them.",
                        yes: "Yes, leave {school.name}",
                        busy: desk.busy,
                        on_yes: move |()| on_action.call(SchoolsAction::LeaveSchool { school: leaving.clone() }),
                    }
                }
                Confirm {
                    ask: "End {school.name}",
                    says: end_says(&school),
                    yes: "Yes, end {school.name}",
                    busy: desk.busy,
                    on_yes: move |()| on_action.call(SchoolsAction::EndSchool { school: ending.clone() }),
                }
            }
        }
    }
}

/// Add a class: its name and the day it ends.
#[component]
fn AddClass(school: School, desk: Desk) -> Element {
    let mut name = use_signal(String::new);
    let mut ends_on = use_signal(String::new);
    use_effect(use_reactive((&school.classes.len(),), move |_| {
        name.set(String::new());
        ends_on.set(String::new());
    }));
    let ready = !name().trim().is_empty() && !ends_on().is_empty();
    // The Worker checks the same: after today, within 13 months.
    let (first, last) = (date(desk.now + DAY), date(desk.now + MAX_CLASS_SECONDS));
    rsx! {
        form { "aria-label": "Add a class at {school.name}", style: COLUMN,
            onsubmit: move |e: FormEvent| {
                e.prevent_default();
                desk.on_action.call(SchoolsAction::AddClass {
                    school: school.id.clone(),
                    name: name().trim().to_owned(),
                    ends_on: ends_on(),
                });
            },
            label { style: FIELD,
                "The class's name"
                input {
                    r#type: "text",
                    name: "class-name",
                    maxlength: 60,
                    autocomplete: "off",
                    placeholder: "Room 4, 2026-27",
                    style: INPUT,
                    value: "{name}",
                    oninput: move |e| name.set(e.value()),
                }
            }
            label { style: FIELD,
                "The day it ends"
                input {
                    r#type: "date",
                    name: "class-ends",
                    min: "{first}",
                    max: "{last}",
                    style: INPUT,
                    value: "{ends_on}",
                    oninput: move |e| ends_on.set(e.value()),
                }
            }
            p { style: NOTE, "Often the last day of the school year, within 13 months. On the 31 August after it, Blue Eel deletes the class's learners no guardian claimed." }
            button { r#type: "submit", style: BUTTON, disabled: desk.busy || !ready, "Add the class" }
        }
    }
}

/// A code for another teacher, just made and shown once.
#[component]
fn InviteCard(invite: EducatorInvite, school: String, desk: Desk) -> Element {
    let code = spaced(&invite.code);
    let copied = code.clone();
    let ends = date(invite.expires_at);
    rsx! {
        section { class: "teacher-invite", style: CARD, "aria-label": "Code for another teacher at {school}",
            p { style: "margin: 0; font-weight: 600;", "Code for another teacher at {school}" }
            p { style: CODE, "{code}" }
            p { style: "margin: 0;",
                "Give it only to a teacher at {school}: they will see and change every class and learner there. In their My class they open Join a school with another teacher's code and type it."
            }
            p { style: NOTE, "It works once, until {ends}. Blue Eel shows it only now, so copy it or write it down." }
            button { r#type: "button", style: QUIET_BUTTON,
                onclick: move |_| desk.on_copy.call((invite.school.clone(), copied.clone())),
                "Copy the code"
            }
        }
    }
}
