//! The page a management app mounts, behind the `ui` feature:
//!
//! - [`PeopleAndAccess`] loads the page from the app's Worker and sends
//!   what the admin does. Mount it only for someone the Worker said has
//!   `appoint`; the Worker refuses everyone else anyway.
//! - [`PeopleAndAccessView`] draws an [`AccessPage`], with no I/O, so it is
//!   tested with server-side rendering.
//! - [`NoAccess`] is what someone signed in without access sees, with a
//!   **Request access** button; [`NoAccessView`] draws it with no I/O.
//! - [`BecomeAdmin`] is the app's owner's way back in on that page, when no
//!   admin can sign in (decision 0006).
//! - [`WaitingNotice`] tells the admin, anywhere in the app, that people
//!   are asking for access.
//! - [`AdminChangesNotice`] tells every admin, anywhere in the app, that
//!   someone became an admin or stopped being one.
//! - [`SignInStopped`] says why a sign-in didn't finish, for any app
//!   (decision 0009).
//! - [`DeleteAccount`] and [`AccountGate`]: **Delete my account** and
//!   **Keep my account**, for any app with accounts (decision 0008).
//!
//! Every word is for a non-engineer: labels and level names, never
//! account IDs or relation names. Nothing links off the app's own origin.

use dioxus::prelude::*;

use crate::wire::{
    ADMIN_RELATION, AccessPage, Action, Ask, HistoryLine, MAX_NAME, MyRequest, NO_LONGER_ADMIN,
    TITLE, day, waiting_text,
};

mod account;
#[cfg(test)]
mod admin_tests;
mod client;
mod flags;
mod owner;
mod people;
mod stopped;
#[cfg(test)]
mod tests;

pub use account::{
    AccountGate, DeleteAccount, DeleteAccountView, Gate, KeepAccountView, SignIn, Step,
};
#[cfg(not(target_arch = "wasm32"))]
pub use client::app;
pub use flags::{
    FlagsAdmin, FlagsView, PersonaSwitcher, PersonaSwitcherView, PersonasAdmin, PersonasView,
    stop_persona,
};
pub use owner::{BecomeAdmin, BecomeAdminView, OwnerState};
pub use stopped::SignInStopped;

use people::{PersonRow, RequestRow};

/// The page's stylesheet, in the design system's tokens. Linked as a file
/// so an app's Content Security Policy needs no inline styles.
pub const ACCESS_CSS: Asset = asset!("/assets/access.css");

/// What the last change did, shown above the lists.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Notice {
    Done(String),
    Failed(String),
}

/// Where **Show current email** asks, and with which access token.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lookup {
    pub url: String,
    pub token: String,
}

/// The People and access page, wired to the app's Worker: `url` is the
/// full address of [`PATH`](crate::wire::PATH) on the app's own origin,
/// and `token` the signed-in admin's access token for the app's API.
///
/// With `email_url`, the full address of
/// [`EMAIL_PATH`](crate::wire::EMAIL_PATH), each person also gets a
/// **Show current email** button.
#[component]
pub fn PeopleAndAccess(url: String, token: String, email_url: Option<String>) -> Element {
    let lookup = email_url.map(|url| Lookup {
        url,
        token: token.clone(),
    });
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
                Err(error) if error == NO_LONGER_ADMIN => page.set(Some(Err(error))),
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
                PeopleAndAccessView { page, busy: busy(), notice: notice(), lookup, on_action }
            },
        }
    }
}

/// The page for `page`. `busy` turns the buttons off while a change is on its
/// way; `on_action` gets what the admin chose. With `lookup`, each person's
/// current email is a button away.
#[component]
pub fn PeopleAndAccessView(
    page: AccessPage,
    busy: bool,
    notice: Option<Notice>,
    lookup: Option<Lookup>,
    on_action: EventHandler<Action>,
) -> Element {
    let levels = page.choices();
    let in_app = page.admins_in_app;
    let one_admin = in_app && page.admin_count() == 1;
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

            AdminChangesNotice { changes: page.admin_changes.clone() }

            h2 { "Asking for access" }
            if page.labels && !page.requests.is_empty() {
                p { class: "access-note",
                    "The email is confirmed; the name is what they typed. Say what to call each person: that is the name you'll see here from now on."
                }
            }
            if page.requests.is_empty() {
                p { class: "access-empty", "Nobody is waiting. When someone signs in without access, their request shows here." }
            } else {
                ul { class: "access-list",
                    for request in page.requests.iter().cloned() {
                        RequestRow { key: "{request.sub}", request, levels: levels.clone(), admins_in_app: in_app, labels: page.labels, busy, on_action }
                    }
                }
            }

            h2 { "People with access" }
            if one_admin {
                p { class: "access-notice access-waiting access-second-admin",
                    "There is only one admin. Make someone else you trust an admin too, so the app can still be managed if you can't sign in."
                }
            }
            ul { class: "access-list",
                if !in_app {
                    li { class: "access-row access-admin",
                        span { class: "access-who", "The admin" }
                        span { class: "access-level", "Everything, and gives access to others" }
                        span { class: "access-note", "Set in the repo, so it can't be changed here." }
                    }
                }
                for person in page.people.iter().cloned() {
                    PersonRow {
                        key: "{person.sub}",
                        who: page.who(&person),
                        labels: page.labels,
                        only_admin: one_admin && person.relation == ADMIN_RELATION,
                        person,
                        levels: levels.clone(),
                        admins_in_app: in_app,
                        lookup: lookup.clone(),
                        busy,
                        on_action,
                    }
                }
            }
            if page.people.len() <= usize::from(in_app) {
                p { class: "access-empty", "Nobody else has access yet." }
            }

            h2 { "What each level can do" }
            dl { class: "access-levels",
                for level in page.levels.iter() {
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

/// What the notice says after `action` worked, worded from the page as it
/// was before (where someone it removes still is).
#[must_use]
pub fn done_text(before: &AccessPage, action: &Action) -> String {
    let who = |sub: &str| {
        let person = before.people.iter().find(|p| p.sub == sub);
        let asked = before.requests.iter().find(|r| r.sub == sub);
        person
            .map(|p| before.who(p))
            .or_else(|| asked.map(|r| r.email.clone()))
            .unwrap_or_else(|| "They".to_owned())
    };
    // Someone just let in goes by their label; their email is gone.
    let let_in = |sub: &str, label: &str| match label.trim() {
        "" if before.labels && before.requests.iter().any(|r| r.sub == sub) => {
            "The person who asked".to_owned()
        }
        "" => who(sub),
        label => label.to_owned(),
    };
    match action {
        Action::Approve {
            sub,
            relation,
            label,
        } => format!(
            "{} now has access as {}.",
            let_in(sub, label),
            before.level_name(relation)
        ),
        Action::Decline { sub } => format!(
            "Declined {}'s request. They can ask again by signing in again.",
            who(sub)
        ),
        Action::ChangeLevel { sub, relation } => {
            format!("{} is now {}.", who(sub), before.level_name(relation))
        }
        Action::MakeAdmin { sub, label } => format!(
            "{} is now an admin. Every admin will see a notice about it.",
            let_in(sub, label)
        ),
        Action::SetLabel { label, .. } => match label.trim() {
            "" => "Saved. They go by their level now.".to_owned(),
            label => format!("Saved. They're called {label} now."),
        },
        Action::Remove { sub } => format!(
            "Removed {}'s access. It stops working the next time they do anything.",
            who(sub)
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
    fn from_answer(answer: &Result<MyRequest, String>) -> Self {
        match answer {
            Ok(MyRequest {
                requested_at: Some(at),
                ..
            }) => Self::Asked(*at),
            Ok(MyRequest {
                requested_at: None, ..
            }) => Self::NotAsked,
            Err(error) => Self::Failed(error.clone()),
        }
    }
}

/// What someone signed in without access sees, wired to the app's
/// Worker: `url` is the full address of
/// [`REQUEST_PATH`](crate::wire::REQUEST_PATH) on the app's own origin
/// and `token` their access token for the app's API. Nothing is recorded
/// until they press **Request access**; then the admin sees the request
/// on People and access, with the email they signed in with and the name
/// they typed, until they answer it. It also shows them their own account
/// ID.
///
/// With `owner_url`, the full address of
/// [`OWNER_PATH`](crate::wire::OWNER_PATH), the app's owner also gets
/// [`BecomeAdmin`] here, for when no admin can sign in.
#[component]
pub fn NoAccess(
    app: String,
    email: Option<String>,
    url: String,
    token: String,
    owner_url: Option<String>,
) -> Element {
    let mut state = use_signal(|| RequestState::Checking);
    let mut account_id = use_signal(|| None::<String>);
    let mut heard = move |answer: Result<MyRequest, String>| {
        state.set(RequestState::from_answer(&answer));
        if let Ok(mine) = answer
            && !mine.account_id.is_empty()
        {
            account_id.set(Some(mine.account_id));
        }
    };

    let (load_url, load_token) = (url.clone(), token.clone());
    use_future(move || {
        let (url, token) = (load_url.clone(), load_token.clone());
        async move {
            heard(client::call_request(&url, &token, None).await);
        }
    });

    let owner = owner_url.map(|url| (app.clone(), url, token.clone()));
    let on_ask = move |name: String| {
        let (url, token) = (url.clone(), token.clone());
        spawn(async move {
            state.set(RequestState::Sending);
            heard(client::call_request(&url, &token, Some(&Ask { name })).await);
        });
    };

    rsx! {
        NoAccessView { app, email, account_id: account_id(), state: state(), on_ask }
        if let Some((app, url, token)) = owner {
            BecomeAdmin { app, url, token }
        }
    }
}

/// The "no access" page for `state` and the person's own `account_id` (once
/// the Worker has said it), with no I/O. `on_ask` is called with the name
/// they typed (or an empty one) when they press **Request access**.
#[component]
pub fn NoAccessView(
    app: String,
    email: Option<String>,
    account_id: Option<String>,
    state: RequestState,
    on_ask: EventHandler<String>,
) -> Element {
    let busy = matches!(state, RequestState::Checking | RequestState::Sending);
    // Kept here, so a request that failed doesn't lose it.
    let name = use_signal(String::new);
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
                    AskForm { app: app.clone(), email, name, busy, on_ask }
                },
                RequestState::Checking | RequestState::NotAsked | RequestState::Sending => rsx! {
                    AskForm { app: app.clone(), email, name, busy, on_ask }
                },
            }
            p { class: "access-note", "If you signed in with the wrong account, sign out and sign in with the right one." }
            if let Some(id) = account_id {
                p { class: "access-note",
                    "Your account ID is "
                    code { class: "access-account-id", "{id}" }
                    ". It stays the same if you change your email. The people who run {app} may ask you for it."
                }
            }
        }
    }
}

#[component]
fn AskForm(
    app: String,
    email: Option<String>,
    mut name: Signal<String>,
    busy: bool,
    on_ask: EventHandler<String>,
) -> Element {
    rsx! {
        p {
            "If you need it, ask for access. {app}'s admins will see your name and the email you signed in with"
            if let Some(email) = email {
                ": " strong { "{email}" }
            }
            ". Both are erased once they answer, or after 30 days."
        }
        label { class: "access-field",
            span { "What should they call you? (optional)" }
            input {
                r#type: "text",
                name: "name",
                autocomplete: "name",
                maxlength: "{MAX_NAME}",
                value: "{name}",
                disabled: busy,
                oninput: move |e| name.set(e.value()),
            }
        }
        button {
            class: "access-approve access-ask",
            disabled: busy,
            onclick: move |_| on_ask.call(name.peek().trim().to_owned()),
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

/// What every admin sees for 14 days after someone becomes an admin or
/// stops being one, so nobody is made an admin quietly: mount it beside
/// [`WaitingNotice`] with the lines from `server::admin_changes` (the
/// app's "who am I" answer). People and access shows it too. Shows nothing
/// when nothing changed.
#[component]
pub fn AdminChangesNotice(changes: Vec<HistoryLine>) -> Element {
    rsx! {
        if !changes.is_empty() {
            document::Link { rel: "stylesheet", href: ACCESS_CSS }
            div { class: "access-notice access-waiting access-admin-changes", role: "status",
                p { "The admins changed in the last 14 days. If you didn't expect this, check who is an admin on {TITLE}." }
                ul {
                    for line in changes.iter() {
                        li { key: "{line.id}", "{day(line.at)}: {line.text}" }
                    }
                }
            }
        }
    }
}
