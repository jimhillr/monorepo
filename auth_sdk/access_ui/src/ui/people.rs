//! The rows of the People and access page: someone asking, and someone
//! with a level. Anything that makes, moves or removes an admin, or takes
//! access away, asks "are you sure?" first and names the person.

use dioxus::prelude::*;

use super::{Lookup, client};
use crate::wire::{
    ADMIN_RELATION, Action, CurrentEmail, EmailAsk, LevelView, MAX_NAME, PersonView, RequestView,
    day,
};

/// What a row is asking the admin to confirm.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Asking {
    MakeAdmin,
    /// An admin to this level.
    Move(String),
    Remove,
}

/// The question before someone becomes an admin.
fn make_admin_question(who: &str) -> String {
    format!(
        "Make {who} an admin? They could do everything you can, including removing you as an admin."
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

/// What an admin calls someone.
#[component]
fn LabelField(label: String, mut value: Signal<String>, busy: bool) -> Element {
    rsx! {
        label { class: "access-field access-label",
            span { "{label}" }
            input {
                r#type: "text",
                placeholder: "Ana, school therapist",
                autocomplete: "off",
                maxlength: "{MAX_NAME}",
                value: "{value}",
                disabled: busy,
                oninput: move |e| value.set(e.value()),
            }
        }
    }
}

/// Someone asking for access. `admins_in_app` offers **Make admin** too,
/// and `labels` asks what to call them, starting from the name they typed.
#[component]
pub(super) fn RequestRow(
    request: RequestView,
    levels: Vec<LevelView>,
    admins_in_app: bool,
    labels: bool,
    busy: bool,
    on_action: EventHandler<Action>,
) -> Element {
    let typed = request.name.clone().unwrap_or_default();
    let called = use_signal(|| typed);
    let first = levels.first().map_or_default(|l| l.relation.clone());
    let mut chosen = use_signal(|| first);
    let mut confirming = use_signal(|| false);
    let label = format!("Level for {}", request.email);
    let (approve_sub, decline_sub) = (request.sub.clone(), request.sub.clone());
    let admin_sub = request.sub.clone();
    rsx! {
        li { class: "access-row",
            span { class: "access-who", "{request.email}" }
            if let Some(name) = &request.name {
                span { class: "access-note", "Says they are {name}" }
            }
            span { class: "access-note", "Asked on {day(request.requested_at)}" }
            if !request.note.is_empty() {
                span { class: "access-request-note", "{request.note}" }
            }
            if labels {
                LabelField { label: "What to call {request.email}", value: called, busy }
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
                        on_action.call(Action::MakeAdmin { sub: admin_sub.clone(), label: called() });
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
                    onclick: move |_| on_action.call(Action::Approve { sub: approve_sub.clone(), relation: chosen(), label: called() }),
                    "Approve"
                }
                button {
                    class: "access-decline",
                    disabled: busy,
                    onclick: move |_| on_action.call(Action::Decline { sub: decline_sub.clone() }),
                    "Decline"
                }
                if admins_in_app {
                    MakeAdminButton { who: request.email.clone(), busy, on_press: move |()| confirming.set(true) }
                }
            }
        }
    }
}

#[component]
fn MakeAdminButton(who: String, busy: bool, on_press: EventHandler<()>) -> Element {
    rsx! {
        button {
            class: "access-make-admin",
            aria_label: "Make {who} an admin",
            disabled: busy,
            onclick: move |_| on_press.call(()),
            "Make admin"
        }
    }
}

/// The button that opens what someone is called, to change it.
#[component]
fn Rename(
    who: String,
    sub: String,
    label: Option<String>,
    busy: bool,
    on_action: EventHandler<Action>,
) -> Element {
    let label = label.unwrap_or_default();
    let button = if label.is_empty() {
        "Name them"
    } else {
        "Rename"
    };
    let mut open = use_signal(|| false);
    let mut value = use_signal(String::new);
    rsx! {
        if open() {
            LabelField { label: "What to call {who}", value, busy }
            button {
                class: "access-approve",
                disabled: busy,
                onclick: move |_| {
                    open.set(false);
                    on_action.call(Action::SetLabel { sub: sub.clone(), label: value().trim().to_owned() });
                },
                "Save"
            }
            button { disabled: busy, onclick: move |_| open.set(false), "Cancel" }
        } else {
            button {
                class: "access-rename",
                aria_label: "{button}: {who}",
                disabled: busy,
                onclick: move |_| {
                    value.set(label.clone());
                    open.set(true);
                },
                "{button}"
            }
        }
    }
}

/// The button that looks up the email `who` signs in with now. It shows
/// until the page is closed and is kept nowhere.
#[component]
fn ShowEmail(who: String, sub: String, lookup: Lookup) -> Element {
    let mut busy = use_signal(|| false);
    let mut answer = use_signal(|| None::<Result<CurrentEmail, String>>);
    let on_press = move |_| {
        let (Lookup { url, token }, ask) = (lookup.clone(), EmailAsk { sub: sub.clone() });
        spawn(async move {
            busy.set(true);
            let forbidden = "Only an admin can see an email.";
            answer.set(Some(
                client::call_json(&url, &token, Some(&ask), forbidden).await,
            ));
            busy.set(false);
        });
    };
    rsx! {
        match answer() {
            Some(Ok(CurrentEmail { email: Some(email) })) => rsx! {
                span { class: "access-note", role: "status", "Signs in with {email}" }
            },
            Some(Ok(CurrentEmail { email: None })) => rsx! {
                span { class: "access-note", role: "status", "They have no confirmed email now." }
            },
            other => rsx! {
                if let Some(Err(error)) = other {
                    span { class: "access-confirm", role: "alert", "{error}" }
                }
                button {
                    class: "access-show-email",
                    aria_label: "Show current email: {who}",
                    disabled: busy(),
                    onclick: on_press,
                    if busy() { "Looking it up…" } else { "Show current email" }
                }
            },
        }
    }
}

/// Someone with a level, called `who`. `only_admin` is true for an app's one admin, who
/// can't be changed or removed until there is another.
#[component]
pub(super) fn PersonRow(
    person: PersonView,
    who: String,
    labels: bool,
    levels: Vec<LevelView>,
    admins_in_app: bool,
    only_admin: bool,
    lookup: Option<Lookup>,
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
    let since = person
        .is_named()
        .then(|| format!("Since {}", day(person.appointed_at)));
    let rename = labels.then(|| {
        rsx! {
            Rename { who: who.clone(), sub: person.sub.clone(), label: person.label.clone(), busy, on_action }
        }
    });
    let show_email = lookup.map(|lookup| {
        rsx! {
            ShowEmail { who: who.clone(), sub: person.sub.clone(), lookup }
        }
    });
    if only_admin {
        return rsx! {
            li { class: row,
                span { class: "access-who", "{who}" }
                if let Some(since) = since {
                    span { class: "access-level", "Admin" }
                    span { class: "access-note", "{since}" }
                }
                {rename}
                {show_email}
                span { class: "access-note", "The only admin, and there always has to be one, so they can't be changed or removed." }
            }
        };
    }
    let label = format!("Level for {who}");
    let level_name = |relation: &str| {
        let level = levels.iter().find(|l| l.relation == relation);
        level.map_or_else(|| relation.to_owned(), |l| l.name.clone())
    };
    let question = asking().map(|a| match a {
        Asking::MakeAdmin => (make_admin_question(&who), "Yes, make admin", "Cancel"),
        Asking::Move(to) => (
            format!(
                "Move {who} from Admin to {}? They could no longer give anyone access.",
                level_name(&to)
            ),
            "Yes, move",
            "Cancel",
        ),
        Asking::Remove => (format!("Remove {who}'s access?"), "Yes, remove", "Keep"),
    });
    let known = levels.iter().any(|l| l.relation == person.relation);
    let (current, change_sub) = (person.relation.clone(), person.sub.clone());
    let sub = person.sub.clone();
    rsx! {
        li { class: row,
            span { class: "access-who", "{who}" }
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
                            Some(Asking::MakeAdmin) => Action::MakeAdmin { sub, label: String::new() },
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
                if let Some(since) = since {
                    span { class: "access-note", "{since}" }
                }
                {rename}
                {show_email}
                if admins_in_app && !is_admin {
                    MakeAdminButton { who: who.clone(), busy, on_press: move |()| asking.set(Some(Asking::MakeAdmin)) }
                }
                button { class: "access-remove", disabled: busy, onclick: move |_| asking.set(Some(Asking::Remove)), "Remove" }
            }
        }
    }
}
