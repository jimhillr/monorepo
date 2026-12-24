//! **Delete my account** and **Keep my account** (decision 0008).
//!
//! - [`DeleteAccount`]: the button, for the account page and **Privacy
//!   choices**, and its one confirm screen.
//! - [`AccountGate`]: wraps everything an app shows somebody signed in,
//!   so a deleted account sees only **Keep my account**.
//!
//! Each has a view that draws it with no I/O, tested with server-side
//! rendering.

use dioxus::prelude::*;

use super::{ACCESS_CSS, client};
use crate::wire::account::{
    AccountState, Action, Ask, DELETE, ERASE_NOW, ERASING, KEEP, NO_UNDO, Refused, STALE,
    deleted_text, what_goes, when,
};

#[cfg(test)]
mod tests;

/// The tokens of this page load's sign-in, and where the app's own Worker
/// answers [`PATH`](crate::wire::account::PATH).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SignIn {
    pub url: String,
    pub access_token: String,
    /// `WebAuthProvider::id_token`.
    pub id_token: Option<String>,
}

/// Where the button stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Step {
    /// Only the button.
    Idle,
    /// The confirm screen; the words of the last failure, if any.
    Confirm(Option<String>),
    /// Their sign-in is too old for this.
    SignInAgain,
    /// On its way.
    Sending,
    /// Done: what the account is now.
    Done(AccountState),
}

impl Step {
    fn from_answer(answer: Result<AccountState, Refused>) -> Self {
        match answer {
            Ok(state) => Self::Done(state),
            Err(Refused {
                sign_in_again: true,
                ..
            }) => Self::SignInAgain,
            Err(refused) => Self::Confirm(Some(refused.error)),
        }
    }
}

/// The button and its confirm screen, wired to the app's Worker.
///
/// `app` is the app's name, `export` the address of its **Download my
/// data** page when it has one. `children` is anything the app must add to
/// the confirm screen, such as what doesn't come back when the account is
/// kept. `on_sign_in_again` calls
/// `WebAuthProvider::sign_in_again` with an hour; `on_done` hears that the
/// account is deleted, so the app can forget what it holds in memory.
#[component]
pub fn DeleteAccount(
    app: String,
    sign_in: SignIn,
    export: Option<String>,
    on_sign_in_again: EventHandler<()>,
    on_done: EventHandler<AccountState>,
    children: Element,
) -> Element {
    let mut step = use_signal(|| Step::Idle);
    let on_ask = move |action: Action| {
        let sign_in = sign_in.clone();
        spawn(async move {
            step.set(Step::Sending);
            let answer = client::call_account(&sign_in, Some(action)).await;
            if let Ok(state) = answer {
                on_done.call(state);
            }
            step.set(Step::from_answer(answer));
        });
    };
    rsx! {
        DeleteAccountView {
            app,
            export,
            step: step(),
            on_open: move |open| step.set(if open { Step::Confirm(None) } else { Step::Idle }),
            on_ask,
            on_sign_in_again,
            {children}
        }
    }
}

/// [`DeleteAccount`] at `step`. `on_open` opens (`true`) and leaves
/// (`false`) the confirm screen.
#[component]
pub fn DeleteAccountView(
    app: String,
    export: Option<String>,
    step: Step,
    on_open: EventHandler<bool>,
    on_ask: EventHandler<Action>,
    on_sign_in_again: EventHandler<()>,
    children: Element,
) -> Element {
    let busy = step == Step::Sending;
    rsx! {
        document::Link { rel: "stylesheet", href: ACCESS_CSS }
        section { class: "access access-account", aria_busy: if busy { "true" } else { "false" },
            match step {
                Step::Idle => rsx! {
                    button { class: "access-remove", onclick: move |_| on_open.call(true), {DELETE} }
                },
                Step::SignInAgain => rsx! {
                    p { role: "status", {STALE} }
                    div { class: "access-choices",
                        button { class: "access-approve", onclick: move |_| on_sign_in_again.call(()), "Sign in again" }
                        button { onclick: move |_| on_open.call(false), "Cancel" }
                    }
                },
                Step::Done(state) => rsx! { AccountStateText { state } },
                Step::Confirm(_) | Step::Sending => rsx! {
                    h2 { "Delete your account?" }
                    if let Step::Confirm(Some(error)) = step {
                        p { class: "access-notice access-failed", role: "alert", "{error}" }
                    }
                    p { {what_goes(&app)} }
                    p { {when()} }
                    {children}
                    if let Some(export) = export {
                        p {
                            a { href: "{export}", "Download my data" }
                            " first if you want a copy."
                        }
                    }
                    div { class: "access-choices",
                        button { class: "access-remove", disabled: busy, onclick: move |_| on_ask.call(Action::Delete), {DELETE} }
                        button { disabled: busy, onclick: move |_| on_open.call(false), "Cancel" }
                    }
                    p { class: "access-note", {NO_UNDO} }
                    div { class: "access-choices",
                        button { class: "access-remove", disabled: busy, onclick: move |_| on_ask.call(Action::EraseNow), {ERASE_NOW} }
                    }
                },
            }
        }
    }
}

#[component]
fn AccountStateText(state: AccountState) -> Element {
    let text = match state {
        AccountState::Open => return rsx! {},
        AccountState::Deleted { erase_at } => deleted_text(erase_at),
        AccountState::Erasing => ERASING.to_owned(),
    };
    rsx! { p { role: "status", "{text}" } }
}

/// What the gate knows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Gate {
    /// Asking the Worker.
    Checking,
    /// The account's state, and the words of the last failure.
    Known(AccountState, Option<String>),
    /// Their sign-in is too old to erase now.
    SignInAgain(AccountState),
}

/// Shows `children` unless the signed-in account is deleted; then only
/// **Keep my account** and **Erase now instead**.
///
/// When the state can't be read it shows `children`: the app's Worker
/// refuses a deleted account's calls whatever the page shows.
#[component]
pub fn AccountGate(
    sign_in: SignIn,
    on_sign_in_again: EventHandler<()>,
    children: Element,
) -> Element {
    let mut gate = use_signal(|| Gate::Checking);
    let first = sign_in.clone();
    use_future(move || {
        let sign_in = first.clone();
        async move {
            let state = client::call_account(&sign_in, None).await;
            gate.set(Gate::Known(state.unwrap_or(AccountState::Open), None));
        }
    });
    let mut busy = use_signal(|| false);
    let on_ask = move |action: Action| {
        let sign_in = sign_in.clone();
        spawn(async move {
            let before = match &*gate.peek() {
                Gate::Known(state, _) | Gate::SignInAgain(state) => *state,
                Gate::Checking => return,
            };
            busy.set(true);
            let answer = client::call_account(&sign_in, Some(action)).await;
            gate.set(match Step::from_answer(answer) {
                Step::Done(state) => Gate::Known(state, None),
                Step::SignInAgain => Gate::SignInAgain(before),
                Step::Confirm(error) => Gate::Known(before, error),
                Step::Idle | Step::Sending => Gate::Known(before, None),
            });
            busy.set(false);
        });
    };
    rsx! {
        if matches!(gate(), Gate::Known(AccountState::Open, _)) {
            {children}
        } else {
            KeepAccountView { gate: gate(), busy: busy(), on_ask, on_sign_in_again }
        }
    }
}

/// All a deleted account sees.
#[component]
pub fn KeepAccountView(
    gate: Gate,
    busy: bool,
    on_ask: EventHandler<Action>,
    on_sign_in_again: EventHandler<()>,
) -> Element {
    let (state, error, stale) = match gate {
        Gate::Checking => {
            return rsx! { p { class: "access-loading", role: "status", "Opening your account…" } };
        }
        Gate::Known(state, error) => (state, error, false),
        Gate::SignInAgain(state) => (state, None, true),
    };
    rsx! {
        document::Link { rel: "stylesheet", href: ACCESS_CSS }
        section { class: "access access-account", aria_busy: if busy { "true" } else { "false" },
            h1 { "This account is deleted" }
            AccountStateText { state }
            if let Some(error) = error {
                p { class: "access-notice access-failed", role: "alert", "{error}" }
            }
            if matches!(state, AccountState::Deleted { .. }) {
                div { class: "access-choices",
                    button { class: "access-approve", disabled: busy, onclick: move |_| on_ask.call(Action::Keep), {KEEP} }
                }
                p { class: "access-note", {NO_UNDO} }
                if stale {
                    p { role: "status", {STALE} }
                    div { class: "access-choices",
                        button { onclick: move |_| on_sign_in_again.call(()), "Sign in again" }
                    }
                } else {
                    div { class: "access-choices",
                        button { class: "access-remove", disabled: busy, onclick: move |_| on_ask.call(Action::EraseNow), {ERASE_NOW} }
                    }
                }
            }
        }
    }
}

/// The body of the call for `action`, with the ID token only when the
/// action needs one.
pub(super) fn ask(sign_in: &SignIn, action: Action) -> Ask {
    let id_token = sign_in.id_token.clone();
    Ask {
        action,
        id_token: id_token.filter(|_| action.needs_recent_sign_in()),
    }
}
