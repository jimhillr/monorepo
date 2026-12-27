//! One school the teacher acts for: its classes, adding one, inviting
//! another teacher, and leaving or ending the school.

use super::adding::AgreeAgain;
use super::class_card::ClassCard;
use super::{Answer, Confirm, Desk, YearOver};
use crate::components::learner_data::date;
use crate::guardian_mode::spaced;
use crate::schools::wire::{
    ClaimCode, Class, ClassProgress, EducatorInvite, MAX_CLASSES, MAX_SCHOOL_EDUCATORS, MAX_YEAR,
    School, SchoolsAction, SchoolsPage,
};
use crate::schools::{in_year, year_words, years};
use dioxus::prelude::*;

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

/// What becomes of the learners in `classes` when they go.
fn learners_say(classes: &[&Class]) -> String {
    let all = classes.iter().flat_map(|c| &c.learners);
    let claimed = all.clone().filter(|l| l.claimed).count();
    let deleted = all.count() - claimed;
    let mut says = String::new();
    if deleted > 0 {
        says.push_str(&format!(
            " {} no guardian claimed: deleted at once, with their practice on this tablet. Another tablet keeps its copy. This can't be undone.",
            learners(deleted)
        ));
    }
    if claimed > 0 {
        says.push_str(&format!(
            " {} a guardian claimed: kept by their guardian. Their practice stays on this tablet unless you clear it first.",
            learners(claimed)
        ));
    }
    says
}

/// What ending `school` does.
fn end_says(school: &School) -> String {
    let classes: Vec<&Class> = school.classes.iter().collect();
    format!(
        "Every class at {} ends now, for every teacher there.{}",
        school.name,
        learners_say(&classes)
    )
}

/// What deleting `classes`, a school year at `school`, does.
fn year_says(school: &School, classes: &[&Class]) -> String {
    let names: Vec<&str> = classes.iter().map(|c| c.name.as_str()).collect();
    format!(
        "This deletes {} at {}, for every teacher there.{}",
        names.join(", "),
        school.name,
        learners_say(classes)
    )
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
        article { class: "school-card eel-card eel-gap-12", "aria-label": "{school.name}",
            h3 { class: "eel-heading", "{school.name}" }
            p { class: "school-teachers eel-note", "{teachers(&school)}" }
            Answer { at: id.clone(), said: desk.said.clone() }
            if !current {
                AgreeAgain { key: "agree-{page.notice}", school: school.clone(), page: page.clone(), desk: desk.clone() }
            }
            for year in years(&school) {
                YearCard { key: "{year}", school: school.clone(), year, open: current, code: page.code.clone(), progress: page.progress.clone(), desk: desk.clone() }
            }
            if school.classes.len() < MAX_CLASSES {
                details { class: "add-class", open: school.classes.is_empty(),
                    summary { class: "eel-summary", "Add a class" }
                    AddClass { school: school.clone(), desk: desk.clone() }
                }
            } else {
                p { class: "eel-note", "{school.name} has {MAX_CLASSES} classes, the most there is room for at once. Delete a past school year to add another." }
            }
            if let Some(invite) = invite {
                InviteCard { invite, school: school.name.clone(), desk: desk.clone() }
            }
            div { class: "eel-row eel-row-center",
                if (school.educators as usize) < MAX_SCHOOL_EDUCATORS {
                    button {
                        r#type: "button",
                        class: "eel-button-quiet",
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

/// The classes of one school year at `school`, and deleting them all.
#[component]
fn YearCard(
    school: School,
    year: String,
    open: bool,
    code: Option<ClaimCode>,
    progress: Option<ClassProgress>,
    desk: Desk,
) -> Element {
    let classes = in_year(&school, &year);
    let title = if year.is_empty() {
        "No school year".to_owned()
    } else {
        format!("School year {year}")
    };
    let what = year_words(&year);
    let says = year_says(&school, &classes);
    let over = YearOver {
        school: school.id.clone(),
        year: year.clone(),
        classes: classes.iter().map(|c| c.id.clone()).collect(),
    };
    rsx! {
        section { class: "school-year eel-stack eel-gap-12", "aria-label": "{title}",
            h4 { class: "eel-heading eel-heading-2", "{title}" }
            for class in classes.into_iter().cloned() {
                ClassCard { key: "{class.id}", class, open, code: code.clone(), progress: progress.clone(), desk: desk.clone() }
            }
            p { class: "eel-note", "Blue Eel keeps these classes until you delete them, so please do when the year is over." }
            div { class: "eel-row",
                Confirm {
                    ask: "Delete {what}",
                    says,
                    yes: "Yes, delete {what}",
                    busy: desk.busy,
                    on_yes: move |()| desk.on_delete_year.call(over.clone()),
                }
            }
        }
    }
}

/// Add a class: its name and its school year.
#[component]
fn AddClass(school: School, desk: Desk) -> Element {
    let mut name = use_signal(String::new);
    // The newest class's year, since a teacher adds a year's classes together.
    let newest = school.classes.last().map(|c| c.year.clone());
    let mut year = use_signal(|| newest.unwrap_or_default());
    use_effect(use_reactive((&school.classes.len(),), move |_| {
        name.set(String::new());
    }));
    let ready = !name().trim().is_empty() && !year().trim().is_empty();
    rsx! {
        form { "aria-label": "Add a class at {school.name}", class: "eel-stack",
            onsubmit: move |e: FormEvent| {
                e.prevent_default();
                desk.on_action.call(SchoolsAction::AddClass {
                    school: school.id.clone(),
                    name: name().trim().to_owned(),
                    year: year().trim().to_owned(),
                });
            },
            label { class: "eel-field",
                "The class's name"
                input {
                    r#type: "text",
                    name: "class-name",
                    maxlength: 60,
                    autocomplete: "off",
                    placeholder: "Room 4",
                    class: "eel-input",
                    value: "{name}",
                    oninput: move |e| name.set(e.value()),
                }
            }
            label { class: "eel-field",
                "Its school year"
                input {
                    r#type: "text",
                    name: "class-year",
                    maxlength: MAX_YEAR as i64,
                    autocomplete: "off",
                    placeholder: "2026-27",
                    class: "eel-input",
                    value: "{year}",
                    oninput: move |e| year.set(e.value()),
                }
            }
            p { class: "eel-note", "The year groups your classes, so you can delete a whole year at once when it is over. Nothing is deleted by itself." }
            button { r#type: "submit", class: "eel-button", disabled: desk.busy || !ready, "Add the class" }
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
        section { class: "teacher-invite eel-card", "aria-label": "Code for another teacher at {school}",
            p { class: "eel-strong", "Code for another teacher at {school}" }
            p { class: "eel-code", "{code}" }
            p { class: "eel-plain",
                "Give it only to a teacher at {school}: they will see and change every class and learner there. In their My class they open Join a school with another teacher's code and type it."
            }
            p { class: "eel-note", "It works once, until {ends}. Blue Eel shows it only now, so copy it or write it down." }
            button { r#type: "button", class: "eel-button-quiet",
                onclick: move |_| desk.on_copy.call((invite.school.clone(), copied.clone())),
                "Copy the code"
            }
        }
    }
}
