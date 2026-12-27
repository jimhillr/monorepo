//! The owner's way back in, on the "no access" page (decision 0006 item 7):
//! when nobody who is an admin can sign in, the person with the owner's
//! verified email presses **Become an admin**. Everyone else sees nothing.

use dioxus::prelude::*;

use super::client;
use crate::wire::OwnerPage;

/// Where the owner stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OwnerState {
    /// Not the owner, or not known yet: shows nothing.
    Hidden,
    /// They may become an admin.
    Offered,
    /// Their press is on its way.
    Sending,
    /// They are an admin now.
    Done,
    /// The press failed; the words say what to do.
    Failed(String),
}

/// The owner's button, wired to the app's Worker: `url` is the full address
/// of [`OWNER_PATH`](crate::wire::OWNER_PATH) on the app's own origin and
/// `token` their access token. A check that fails shows nothing: the rest
/// of the page says what is wrong.
#[component]
pub fn BecomeAdmin(app: String, url: String, token: String) -> Element {
    let mut state = use_signal(|| OwnerState::Hidden);
    let (ask_url, ask_token) = (url.clone(), token.clone());
    use_future(move || {
        let (url, token) = (ask_url.clone(), ask_token.clone());
        async move {
            if let Ok(OwnerPage {
                may_become_admin: true,
            }) = client::call_owner(&url, &token, false).await
            {
                state.set(OwnerState::Offered);
            }
        }
    });
    let on_press = move |()| {
        let (url, token) = (url.clone(), token.clone());
        spawn(async move {
            state.set(OwnerState::Sending);
            state.set(match client::call_owner(&url, &token, true).await {
                Ok(_) => OwnerState::Done,
                Err(error) => OwnerState::Failed(error),
            });
        });
    };
    rsx! { BecomeAdminView { app, state: state(), on_press } }
}

/// The owner's button for `state`, with no I/O.
#[component]
pub fn BecomeAdminView(app: String, state: OwnerState, on_press: EventHandler<()>) -> Element {
    let sending = state == OwnerState::Sending;
    match state {
        OwnerState::Hidden => rsx! {},
        OwnerState::Done => rsx! {
            section { class: "access access-none",
                p { class: "access-notice access-done", role: "status",
                    "You're an admin of {app} now. Reload this page."
                }
            }
        },
        OwnerState::Offered | OwnerState::Sending | OwnerState::Failed(_) => rsx! {
            section { class: "access access-none",
                if let OwnerState::Failed(error) = &state {
                    p { class: "access-notice access-failed", role: "alert", "{error}" }
                }
                p { "You signed in with the email of {app}'s owner. If none of its admins can sign in, you can become one. Every admin will see that you did." }
                button {
                    class: "access-approve access-ask",
                    disabled: sending,
                    onclick: move |_| on_press.call(()),
                    if sending { "Sending…" } else { "Become an admin" }
                }
            }
        },
    }
}

#[cfg(test)]
mod tests;
