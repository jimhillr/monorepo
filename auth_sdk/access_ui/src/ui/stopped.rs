//! The card for a sign-in that didn't finish (decision 0009 item 1): what
//! happened, and the next step as a button. It draws an [`Outcome`] with
//! no I/O; the words and the rule that picks them are in
//! [`wire::sign_in`](crate::wire::sign_in).

use dioxus::prelude::*;

use super::ACCESS_CSS;
use crate::wire::sign_in::{GET_HELP, Outcome};

#[cfg(test)]
mod tests;

/// Shown in the page's main area, in place of the page the person came back
/// to, and announced to screen readers.
///
/// `on_sign_in` starts the sign-in again, `on_leave` goes back to the
/// app and `on_help` opens the app's own way to ask for help. `blocked` is
/// what the app tells the owner of a blocked account: why it blocks
/// accounts, and who to ask. `children` is
/// anything the app offers under the card, such as carrying on as a guest.
#[component]
pub fn SignInStopped(
    outcome: Outcome,
    on_sign_in: EventHandler<()>,
    on_leave: EventHandler<()>,
    on_help: EventHandler<()>,
    blocked: Element,
    children: Element,
) -> Element {
    let is_blocked = outcome == Outcome::Blocked;
    let button = outcome.button();
    rsx! {
        document::Link { rel: "stylesheet", href: ACCESS_CSS }
        div { class: "access access-stopped",
            section { class: "access-card", role: "alert",
                span { class: "access-tag", {outcome.label()} }
                h1 { {outcome.heading()} }
                p {
                    if let Some(says) = outcome.says() {
                        {says}
                    } else {
                        {blocked}
                    }
                    if let Outcome::Other(Some(code)) = &outcome {
                        " "
                        code { "{code}" }
                    }
                }
                if is_blocked {
                    button { r#type: "button", onclick: move |_| on_leave.call(()), {button} }
                } else {
                    button { r#type: "button", class: "access-approve", onclick: move |_| on_sign_in.call(()), {button} }
                }
                if matches!(outcome, Outcome::Other(_)) {
                    button { r#type: "button", onclick: move |_| on_help.call(()), {GET_HELP} }
                }
            }
            {children}
        }
    }
}
