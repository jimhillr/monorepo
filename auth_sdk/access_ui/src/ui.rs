//! The page a management app mounts, behind the `ui` feature:
//!
//! - [`PeopleAndAccess`] loads the page from the app's Worker and sends
//!   what the admin does. Mount it only for someone the Worker said has
//!   `appoint`; the Worker refuses everyone else anyway.
//! - [`PeopleAndAccessView`] draws an [`AccessPage`], with no I/O, so it is
//!   tested with server-side rendering.
//! - [`NoAccess`] is what someone signed in without access sees, with a
//!   **Request access** button; [`NoAccessView`] draws it with no I/O.
//! - [`WaitingNotice`] tells the admin, anywhere in the app, that people
//!   are asking for access.
//! - [`SignInStopped`] says why a sign-in didn't finish, for any app
//!   (decision 0009).
//! - [`DeleteAccount`] and [`AccountGate`]: **Delete my account** and
//!   **Keep my account**, for any app with accounts (decision 0008).
//!
//! Every word is for a non-engineer: emails and level names, never
//! account IDs or relation names. Nothing links off the app's own origin.

use dioxus::prelude::*;

use crate::wire::{
    AccessPage, Action, MyRequest, PersonView, RequestView, TITLE, day, waiting_text,
};

mod account;
mod client;
mod flags;
mod stopped;
#[cfg(test)]
mod tests;

pub use account::{
    AccountGate, DeleteAccount, DeleteAccountView, Gate, KeepAccountView, SignIn, Step,
};
pub use flags::{
    FlagsAdmin, FlagsView, PersonaSwitcher, PersonaSwitcherView, PersonasAdmin, PersonasView,
    stop_persona,
};
pub use stopped::SignInStopped;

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
            if !request.note.is_empty() {
                span { class: "access-request-note", "{request.note}" }
            }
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

/// Where the "no access" page stands with the person's request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RequestState {
    /// Asking the Worker whether they asked already.
    Checking,
    /// They haven't asked, or their request went (declined or stale).
    NotAsked,
    /// Their request is on its way.
    Sending,
    /// Their request is waiting for the admin; when they asked, in
    /// seconds since the Unix epoch.
    Asked(u64),
    /// The last call failed; the words say what to do.
    Failed(String),
}

impl RequestState {
    fn from_answer(answer: Result<MyRequest, String>) -> Self {
        match answer {
            Ok(MyRequest {
                requested_at: Some(at),
            }) => Self::Asked(at),
            Ok(MyRequest { requested_at: None }) => Self::NotAsked,
            Err(error) => Self::Failed(error),
        }
    }
}

/// What someone signed in without access sees, wired to the app's
/// Worker: `url` is the full address of
/// [`REQUEST_PATH`](crate::wire::REQUEST_PATH) on the app's own origin
/// and `token` their access token for the app's API. Nothing is recorded
/// until they press **Request access**; then the admin sees the request
/// on People and access, with the email they signed in with.
#[component]
pub fn NoAccess(app: String, email: Option<String>, url: String, token: String) -> Element {
    let mut state = use_signal(|| RequestState::Checking);

    let (load_url, load_token) = (url.clone(), token.clone());
    use_future(move || {
        let (url, token) = (load_url.clone(), load_token.clone());
        async move {
            state.set(RequestState::from_answer(
                client::call_request(&url, &token, false).await,
            ));
        }
    });

    let on_ask = move |()| {
        let (url, token) = (url.clone(), token.clone());
        spawn(async move {
            state.set(RequestState::Sending);
            state.set(RequestState::from_answer(
                client::call_request(&url, &token, true).await,
            ));
        });
    };

    rsx! { NoAccessView { app, email, state: state(), on_ask } }
}

/// The "no access" page for `state`, with no I/O. `on_ask` is called when
/// they press **Request access**.
#[component]
pub fn NoAccessView(
    app: String,
    email: Option<String>,
    state: RequestState,
    on_ask: EventHandler<()>,
) -> Element {
    let busy = matches!(state, RequestState::Checking | RequestState::Sending);
    rsx! {
        document::Link { rel: "stylesheet", href: ACCESS_CSS }
        section { class: "access access-none", aria_busy: if busy { "true" } else { "false" },
            h1 { "You don't have access to these pages" }
            p { "This account hasn't been given access to {app}'s admin pages." }
            match state {
                RequestState::Asked(at) => rsx! {
                    p { class: "access-notice access-done", role: "status",
                        "Request sent on {day(at)}. {app}'s admin will see it in the app."
                    }
                    p { "Once they approve it, reload this page. A request nobody answers is deleted after 30 days; you can ask again then." }
                },
                RequestState::Failed(error) => rsx! {
                    p { class: "access-notice access-failed", role: "alert", "{error}" }
                    AskButton { email, busy, on_ask }
                },
                RequestState::Checking | RequestState::NotAsked | RequestState::Sending => rsx! {
                    AskButton { email, busy, on_ask }
                },
            }
            p { class: "access-note", "If you signed in with the wrong account, sign out and sign in with the right one." }
        }
    }
}

#[component]
fn AskButton(email: Option<String>, busy: bool, on_ask: EventHandler<()>) -> Element {
    rsx! {
        match email {
            Some(email) => rsx! { p { "If you need it, ask for access. The admin will see your request with the email you signed in with: " strong { "{email}" } "." } },
            None => rsx! { p { "If you need it, ask for access. The admin will see your request with the email you signed in with." } },
        }
        button {
            class: "access-approve access-ask",
            disabled: busy,
            onclick: move |_| on_ask.call(()),
            if busy { "Sending…" } else { "Request access" }
        }
    }
}

/// What the admin sees in the app while anyone is asking for access:
/// mount it on the app's main page with the count from
/// `server::waiting` (the app's "who am I"
/// answer). Shows nothing when nobody is waiting.
#[component]
pub fn WaitingNotice(waiting: usize) -> Element {
    rsx! {
        if let Some(text) = waiting_text(waiting) {
            document::Link { rel: "stylesheet", href: ACCESS_CSS }
            p { class: "access-notice access-waiting", role: "status", "{text}" }
        }
    }
}
