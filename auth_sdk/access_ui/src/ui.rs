//! The page a management app mounts, behind the `ui` feature:
//!
//! - [`PeopleAndAccess`] loads the page from the app's Worker and sends
//!   what the admin does. Mount it only for someone the Worker said has
//!   `appoint`; the Worker refuses everyone else anyway.
//! - [`PeopleAndAccessView`] draws an [`AccessPage`], with no I/O, so it is
//!   tested with server-side rendering.
//! - [`NoAccess`] is what someone signed in without access sees.
//!
//! Every word is for a non-engineer: emails and level names, never
//! account IDs or relation names. Nothing links off the app's own origin.

use dioxus::prelude::*;

use crate::wire::{AccessPage, Action, PersonView, RequestView, TITLE, day};

mod client;
#[cfg(test)]
mod tests;

/// The page's stylesheet, in the design system's tokens. Linked as a file
/// so an app's Content Security Policy needs no inline styles.
pub const ACCESS_CSS: Asset = asset!("/assets/access.css");

/// What the last change did, shown above the lists.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Notice {
    Done(String),
    Failed(String),
}

/// The People and access page, wired to the app's Worker: `url` is the
/// full address of [`PATH`](crate::wire::PATH) on the app's own origin,
/// and `token` the signed-in admin's access token for the app's API.
#[component]
pub fn PeopleAndAccess(url: String, token: String) -> Element {
    let mut page = use_signal(|| None::<Result<AccessPage, String>>);
    let mut busy = use_signal(|| false);
    let mut notice = use_signal(|| None::<Notice>);

    let (load_url, load_token) = (url.clone(), token.clone());
    use_future(move || {
        let (url, token) = (load_url.clone(), load_token.clone());
        async move {
            page.set(Some(client::call(&url, &token, None).await));
        }
    });

    let on_action = move |action: Action| {
        let (url, token) = (url.clone(), token.clone());
        spawn(async move {
            let before = page.peek().clone();
            busy.set(true);
            match client::call(&url, &token, Some(&action)).await {
                Ok(after) => {
                    let text = before
                        .and_then(Result::ok)
                        .map_or_else(|| "Done.".to_owned(), |p| done_text(&p, &action));
                    page.set(Some(Ok(after)));
                    notice.set(Some(Notice::Done(text)));
                }
                Err(error) => notice.set(Some(Notice::Failed(error))),
            }
            busy.set(false);
        });
    };

    rsx! {
        document::Link { rel: "stylesheet", href: ACCESS_CSS }
        match page() {
            None => rsx! {
                section { class: "access",
                    h1 { {TITLE} }
                    p { class: "access-loading", role: "status", "Loading who has access…" }
                }
            },
            Some(Err(error)) => rsx! {
                section { class: "access",
                    h1 { {TITLE} }
                    p { class: "access-notice access-failed", role: "alert", "{error}" }
                }
            },
            Some(Ok(page)) => rsx! {
                PeopleAndAccessView { page, busy: busy(), notice: notice(), on_action }
            },
        }
    }
}

/// The page for `page`. `busy` turns the buttons off while a change is on its
/// way; `on_action` gets what the admin chose.
#[component]
pub fn PeopleAndAccessView(
    page: AccessPage,
    busy: bool,
    notice: Option<Notice>,
    on_action: EventHandler<Action>,
) -> Element {
    let levels = page.levels.clone();
    rsx! {
        section { class: "access", aria_busy: if busy { "true" } else { "false" },
            h1 { {TITLE} }
            p { class: "access-intro",
                "Who can use this app, and what they can do. Changes work straight away, the next time that person does anything."
            }
            match notice {
                Some(Notice::Done(text)) => rsx! { p { class: "access-notice access-done", role: "status", "{text}" } },
                Some(Notice::Failed(text)) => rsx! { p { class: "access-notice access-failed", role: "alert", "{text}" } },
                None => rsx! {},
            }

            h2 { "Asking for access" }
            if page.requests.is_empty() {
                p { class: "access-empty", "Nobody is waiting. When someone signs in without access, their request shows here." }
            } else {
                ul { class: "access-list",
                    for request in page.requests.iter().cloned() {
                        RequestRow { key: "{request.sub}", request, levels: levels.clone(), busy, on_action }
                    }
                }
            }

            h2 { "People with access" }
            ul { class: "access-list",
                li { class: "access-row access-admin",
                    span { class: "access-who", "The admin" }
                    span { class: "access-level", "Everything, and gives access to others" }
                    span { class: "access-note", "Set in the repo, so it can't be changed here." }
                }
                for person in page.people.iter().cloned() {
                    PersonRow { key: "{person.sub}", person, levels: levels.clone(), busy, on_action }
                }
            }
            if page.people.is_empty() {
                p { class: "access-empty", "Nobody else has access yet." }
            }

            h2 { "What each level can do" }
            dl { class: "access-levels",
                for level in levels.iter() {
                    dt { "{level.name}" }
                    dd { "{level.description}" }
                }
            }

            h2 { "History" }
            if page.history.is_empty() {
                p { class: "access-empty", "No changes yet." }
            } else {
                ol { class: "access-history",
                    for line in page.history.iter() {
                        li { key: "{line.id}",
                            time { "{day(line.at)}" }
                            " "
                            span { "{line.text}" }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn RequestRow(
    request: RequestView,
    levels: Vec<crate::wire::LevelView>,
    busy: bool,
    on_action: EventHandler<Action>,
) -> Element {
    let first = levels.first().map_or_default(|l| l.relation.clone());
    let mut chosen = use_signal(|| first);
    let label = format!("Level for {}", request.email);
    let (approve_sub, decline_sub) = (request.sub.clone(), request.sub.clone());
    rsx! {
        li { class: "access-row",
            span { class: "access-who", "{request.email}" }
            span { class: "access-note", "Asked on {day(request.requested_at)}" }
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
        }
    }
}

#[component]
fn PersonRow(
    person: PersonView,
    levels: Vec<crate::wire::LevelView>,
    busy: bool,
    on_action: EventHandler<Action>,
) -> Element {
    let mut confirming = use_signal(|| false);
    let label = format!("Level for {}", person.email);
    let current = person.relation.clone();
    let (change_sub, remove_sub) = (person.sub.clone(), person.sub.clone());
    rsx! {
        li { class: "access-row",
            span { class: "access-who", "{person.email}" }
            select {
                aria_label: "{label}",
                disabled: busy,
                onchange: move |e| {
                    let relation = e.value();
                    if relation != current {
                        on_action.call(Action::ChangeLevel { sub: change_sub.clone(), relation });
                    }
                },
                for level in levels.iter() {
                    option { value: "{level.relation}", selected: level.relation == person.relation, "{level.name}" }
                }
                if !levels.iter().any(|l| l.relation == person.relation) {
                    option { value: "{person.relation}", selected: true, "{person.relation} (no longer a level)" }
                }
            }
            span { class: "access-note", "Since {day(person.appointed_at)}" }
            if confirming() {
                span { class: "access-confirm", "Remove {person.email}'s access?" }
                button {
                    class: "access-remove",
                    disabled: busy,
                    onclick: move |_| {
                        confirming.set(false);
                        on_action.call(Action::Remove { sub: remove_sub.clone() });
                    },
                    "Yes, remove"
                }
                button { disabled: busy, onclick: move |_| confirming.set(false), "Keep" }
            } else {
                button { class: "access-remove", disabled: busy, onclick: move |_| confirming.set(true), "Remove" }
            }
        }
    }
}

/// What the notice says after `action` worked, worded from the page as it
/// was before (where the person's email still is).
#[must_use]
pub fn done_text(before: &AccessPage, action: &Action) -> String {
    let email = |sub: &str| {
        before
            .requests
            .iter()
            .map(|r| (&r.sub, &r.email))
            .chain(before.people.iter().map(|p| (&p.sub, &p.email)))
            .find(|(s, _)| s.as_str() == sub)
            .map_or_else(|| "They".to_owned(), |(_, e)| e.clone())
    };
    match action {
        Action::Approve { sub, relation } => format!(
            "{} now has access as {}.",
            email(sub),
            before.level_name(relation)
        ),
        Action::Decline { sub } => format!(
            "Declined {}'s request. They can ask again by signing in again.",
            email(sub)
        ),
        Action::ChangeLevel { sub, relation } => {
            format!("{} is now {}.", email(sub), before.level_name(relation))
        }
        Action::Remove { sub } => format!(
            "Removed {}'s access. It stops working the next time they do anything.",
            email(sub)
        ),
    }
}

/// What someone signed in without access sees. The app's Worker has
/// already recorded their request (`server::signed_in`) when it answered
/// them with "no access". `app` is the app's name, `email` the address
/// they signed in with, when the app knows it.
#[component]
pub fn NoAccess(app: String, email: Option<String>) -> Element {
    rsx! {
        document::Link { rel: "stylesheet", href: ACCESS_CSS }
        section { class: "access access-none",
            h1 { "You don't have access yet" }
            p { "{app}'s admin decides who can use this app, and we've passed your request on." }
            match email {
                Some(email) => rsx! { p { "They'll see it the next time they open {TITLE}, with the email you signed in with: " strong { "{email}" } "." } },
                None => rsx! { p { "They'll see it the next time they open {TITLE}, with the email you signed in with." } },
            }
            p { "Once they say yes, reload this page. A request nobody answers is deleted after 30 days; sign in again to ask again." }
            p { class: "access-note", "If you signed in with the wrong account, sign out and sign in with the right one." }
        }
    }
}
