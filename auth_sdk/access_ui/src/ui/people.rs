//! The rows of the People and access page: someone asking, and someone
//! with a level. Anything that makes, moves or removes an admin, or takes
//! access away, asks "are you sure?" first and names the person by email.

use dioxus::prelude::*;

use crate::wire::{ADMIN_RELATION, Action, LevelView, PersonView, RequestView, day};

/// What a row is asking the admin to confirm.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Asking {
    MakeAdmin,
    /// An admin to this level.
    Move(String),
    Remove,
}

/// The question before someone becomes an admin.
fn make_admin_question(email: &str) -> String {
    format!(
        "Make {email} an admin? They could do everything you can, including removing you as an admin."
    )
}

/// The question and its two buttons.
#[component]
fn Confirm(
    question: String,
    yes: String,
    no: String,
    danger: bool,
    busy: bool,
    on_yes: EventHandler<()>,
    on_no: EventHandler<()>,
) -> Element {
    rsx! {
        span { class: "access-confirm", role: "alert", "{question}" }
        button {
            class: if danger { "access-remove" } else { "access-approve" },
            disabled: busy,
            onclick: move |_| on_yes.call(()),
            "{yes}"
        }
        button { disabled: busy, onclick: move |_| on_no.call(()), "{no}" }
    }
}

/// Someone asking for access. `admins_in_app` offers **Make admin** too.
#[component]
pub(super) fn RequestRow(
    request: RequestView,
    levels: Vec<LevelView>,
    admins_in_app: bool,
    busy: bool,
    on_action: EventHandler<Action>,
) -> Element {
    let first = levels.first().map_or_default(|l| l.relation.clone());
    let mut chosen = use_signal(|| first);
    let mut confirming = use_signal(|| false);
    let label = format!("Level for {}", request.email);
    let (approve_sub, decline_sub) = (request.sub.clone(), request.sub.clone());
    let admin_sub = request.sub.clone();
    rsx! {
        li { class: "access-row",
            span { class: "access-who", "{request.email}" }
            span { class: "access-note", "Asked on {day(request.requested_at)}" }
            if !request.note.is_empty() {
                span { class: "access-request-note", "{request.note}" }
            }
            if confirming() {
                Confirm {
                    question: make_admin_question(&request.email),
                    yes: "Yes, make admin",
                    no: "Cancel",
                    danger: false,
                    busy,
                    on_yes: move |()| {
                        confirming.set(false);
                        on_action.call(Action::MakeAdmin { sub: admin_sub.clone() });
                    },
                    on_no: move |()| confirming.set(false),
                }
            } else {
                select {
                    aria_label: "{label}",
                    disabled: busy,
                    onchange: move |e| chosen.set(e.value()),
                    for level in levels.iter() {
                        option { value: "{level.relation}", selected: level.relation == chosen(), "{level.name}" }
                    }
                }
                button {
                    class: "access-approve",
                    disabled: busy,
                    onclick: move |_| on_action.call(Action::Approve { sub: approve_sub.clone(), relation: chosen() }),
                    "Approve"
                }
                button {
                    class: "access-decline",
                    disabled: busy,
                    onclick: move |_| on_action.call(Action::Decline { sub: decline_sub.clone() }),
                    "Decline"
                }
                if admins_in_app {
                    MakeAdminButton { email: request.email.clone(), busy, on_press: move |()| confirming.set(true) }
                }
            }
        }
    }
}

#[component]
fn MakeAdminButton(email: String, busy: bool, on_press: EventHandler<()>) -> Element {
    rsx! {
        button {
            class: "access-make-admin",
            aria_label: "Make {email} an admin",
            disabled: busy,
            onclick: move |_| on_press.call(()),
            "Make admin"
        }
    }
}

/// Someone with a level. `only_admin` is true for an app's one admin, who
/// can't be changed or removed until there is another.
#[component]
pub(super) fn PersonRow(
    person: PersonView,
    levels: Vec<LevelView>,
    admins_in_app: bool,
    only_admin: bool,
    busy: bool,
    on_action: EventHandler<Action>,
) -> Element {
    let mut asking = use_signal(|| None::<Asking>);
    let is_admin = admins_in_app && person.relation == ADMIN_RELATION;
    let row = if is_admin {
        "access-row access-admin"
    } else {
        "access-row"
    };
    if only_admin {
        return rsx! {
            li { class: row,
                span { class: "access-who", "{person.email}" }
                span { class: "access-level", "Admin" }
                span { class: "access-note", "Since {day(person.appointed_at)}" }
                span { class: "access-note", "The only admin, and there always has to be one, so they can't be changed or removed." }
            }
        };
    }
    let label = format!("Level for {}", person.email);
    let email = person.email.clone();
    let level_name = |relation: &str| {
        let level = levels.iter().find(|l| l.relation == relation);
        level.map_or_else(|| relation.to_owned(), |l| l.name.clone())
    };
    let question = asking().map(|a| match a {
        Asking::MakeAdmin => (make_admin_question(&email), "Yes, make admin", "Cancel"),
        Asking::Move(to) => (
            format!(
                "Move {email} from Admin to {}? They could no longer give anyone access.",
                level_name(&to)
            ),
            "Yes, move",
            "Cancel",
        ),
        Asking::Remove => (format!("Remove {email}'s access?"), "Yes, remove", "Keep"),
    });
    let known = levels.iter().any(|l| l.relation == person.relation);
    let (current, change_sub) = (person.relation.clone(), person.sub.clone());
    let sub = person.sub.clone();
    rsx! {
        li { class: row,
            span { class: "access-who", "{person.email}" }
            if let Some((question, yes, no)) = question {
                Confirm {
                    question,
                    yes,
                    no,
                    danger: asking() != Some(Asking::MakeAdmin),
                    busy,
                    on_yes: move |()| {
                        let sub = sub.clone();
                        let action = match asking.take() {
                            Some(Asking::MakeAdmin) => Action::MakeAdmin { sub },
                            Some(Asking::Move(relation)) => Action::ChangeLevel { sub, relation },
                            Some(Asking::Remove) => Action::Remove { sub },
                            None => return,
                        };
                        on_action.call(action);
                    },
                    // The list comes back showing the level they still have.
                    on_no: move |()| asking.set(None),
                }
            } else {
                select {
                    aria_label: "{label}",
                    disabled: busy,
                    onchange: move |e| {
                        let relation = e.value();
                        if relation == current {
                            return;
                        }
                        if is_admin {
                            asking.set(Some(Asking::Move(relation)));
                        } else {
                            on_action.call(Action::ChangeLevel { sub: change_sub.clone(), relation });
                        }
                    },
                    if is_admin {
                        option { value: ADMIN_RELATION, selected: true, "Admin" }
                    }
                    for level in levels.iter() {
                        option { value: "{level.relation}", selected: level.relation == person.relation, "{level.name}" }
                    }
                    if !is_admin && !known {
                        option { value: "{person.relation}", selected: true, "{person.relation} (no longer a level)" }
                    }
                }
                span { class: "access-note", "Since {day(person.appointed_at)}" }
                if admins_in_app && !is_admin {
                    MakeAdminButton { email: person.email.clone(), busy, on_press: move |()| asking.set(Some(Asking::MakeAdmin)) }
                }
                button { class: "access-remove", disabled: busy, onclick: move |_| asking.set(Some(Asking::Remove)), "Remove" }
            }
        }
    }
}
