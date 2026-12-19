//! The jimhillr account control: a small round avatar in every product's
//! header ([plan](../../../standards/docs/plans/2026-11-jimhillr-account.md)).
//!
//! Signed out, it is an outlined person with a small "Sign in" beside it;
//! signed in, it is a filled circle with the person's initial, which opens a
//! small menu with their name and "Sign out". The full "Sign in with
//! jimhillr" words stay as the accessible name and the tooltip carries the
//! one-account hint, so the jimhillr branding is still read out and shown on
//! hover.
//!
//! ```ignore
//! use design_system_dioxus::{AccountButton, AccountState};
//!
//! rsx! {
//!     AccountButton {
//!         state: AccountState::SignedOut,
//!         on_sign_in: move |()| { let _ = provider.login(); },
//!         on_sign_out: move |()| { let _ = provider.logout(); },
//!     }
//! }
//! ```
//!
//! It takes plain values and callbacks, so the design system doesn't depend
//! on `auth_sdk` or any one sign-in provider.

use dioxus::prelude::*;

use crate::icons::{Icon, IconName};

/// The signed-out button's accessible name.
pub const SIGN_IN_LABEL: &str = "Sign in with jimhillr";
/// The small words beside the signed-out avatar.
pub const SIGN_IN_CUE: &str = "Sign in";
/// The signed-out avatar's tooltip.
pub const ACCOUNT_HINT: &str = "One jimhillr account works in every jimhillr app.";
/// The button in the signed-in menu.
pub const SIGN_OUT_LABEL: &str = "Sign out";
/// The line under the name in the signed-in menu, and the avatar's tooltip.
pub const SIGNED_IN_TITLE: &str = "Signed in with your jimhillr account";
/// The class session replay tools leave out of a recording. PostHog drops an
/// element with it, and everything inside, from replays and autocapture, so
/// the signed-in menu (initial, name, and the name in its accessible label)
/// is never recorded. The name is often an email address.
pub const NO_RECORD_CLASS: &str = "ph-no-capture";

/// Where the person's sign-in stands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AccountState {
    /// The app is still finding out (discovery, or finishing a redirect).
    Loading,
    /// Not signed in.
    SignedOut,
    /// Signed in, with the name to show (a name, username or email).
    SignedIn(String),
    /// Sign-in failed. A short message for the person, never technical
    /// detail (`auth_sdk`'s `AuthError::user_message`).
    Error(String),
}

impl AccountState {
    /// Signed in as the first of `name`, `username` and `email` that is set,
    /// or "Signed in" when the provider gave none.
    #[must_use]
    pub fn signed_in(name: Option<&str>, username: Option<&str>, email: Option<&str>) -> Self {
        let shown = [name, username, email]
            .into_iter()
            .flatten()
            .map(str::trim)
            .find(|s| !s.is_empty())
            .unwrap_or("Signed in");
        AccountState::SignedIn(shown.to_string())
    }
}

/// The letter on a signed-in avatar: the first letter or digit of `name`,
/// upper-cased, or `None` when it has none (the avatar then shows the person).
#[must_use]
pub fn initial(name: &str) -> Option<String> {
    name.chars()
        .find(|c| c.is_alphanumeric())
        .map(|c| c.to_uppercase().collect())
}

/// The account control for an app's header: a small avatar that shows
/// whether the person is signed in, with "Sign in" beside it only when they
/// are not.
#[component]
pub fn AccountButton(
    state: AccountState,
    on_sign_in: EventHandler<()>,
    on_sign_out: EventHandler<()>,
) -> Element {
    let state_name = match &state {
        AccountState::Loading => "loading",
        AccountState::SignedOut => "signed-out",
        AccountState::SignedIn(_) => "signed-in",
        AccountState::Error(_) => "error",
    };
    rsx! {
        div { class: "ds-account", "data-state": state_name,
            match state {
                AccountState::Loading => rsx! {
                    button { class: "ds-account-sign-in", disabled: true, aria_busy: "true", aria_label: SIGN_IN_LABEL, title: ACCOUNT_HINT,
                        PersonAvatar {}
                    }
                },
                AccountState::SignedOut => rsx! {
                    button { class: "ds-account-sign-in", aria_label: SIGN_IN_LABEL, title: ACCOUNT_HINT, onclick: move |_| on_sign_in.call(()),
                        PersonAvatar {}
                        span { class: "ds-account-cue", aria_hidden: "true", {SIGN_IN_CUE} }
                    }
                },
                AccountState::SignedIn(name) => rsx! {
                    details { class: "ds-account-menu {NO_RECORD_CLASS}",
                        summary { class: "ds-account-avatar-button", aria_label: "Account: {name}", title: SIGNED_IN_TITLE,
                            match initial(&name) {
                                Some(letter) => rsx! { span { class: "ds-avatar ds-avatar-in", aria_hidden: "true", "{letter}" } },
                                None => rsx! { span { class: "ds-avatar-in-person", PersonAvatar {} } },
                            }
                        }
                        div { class: "ds-account-panel",
                            span { class: "ds-account-name", "{name}" }
                            span { class: "ds-account-hint", {SIGNED_IN_TITLE} }
                            button { class: "ds-account-sign-out", onclick: move |_| on_sign_out.call(()), {SIGN_OUT_LABEL} }
                        }
                    }
                },
                AccountState::Error(message) => rsx! {
                    // The message is read out as a status and is the tooltip;
                    // on screen only the small cue says sign-in needs a retry.
                    span { class: "ds-account-error", role: "status", "{message}" }
                    button { class: "ds-account-sign-in", aria_label: SIGN_IN_LABEL, title: "{message}", onclick: move |_| on_sign_in.call(()),
                        PersonAvatar {}
                        span { class: "ds-account-cue", aria_hidden: "true", {SIGN_IN_CUE} }
                    }
                },
            }
        }
    }
}

/// The outlined person avatar for signed out, loading and error.
#[component]
fn PersonAvatar() -> Element {
    rsx! {
        span { class: "ds-avatar ds-avatar-out", aria_hidden: "true",
            Icon { name: IconName::Account }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[component]
    fn Harness(state: AccountState) -> Element {
        rsx! { AccountButton { state, on_sign_in: |()| {}, on_sign_out: |()| {} } }
    }

    fn render(state: AccountState) -> String {
        let mut dom = VirtualDom::new_with_props(Harness, HarnessProps { state });
        dom.rebuild_in_place();
        dioxus_ssr::render(&dom)
    }

    #[test]
    fn the_words_name_jimhillr() {
        assert!(SIGN_IN_LABEL.contains("jimhillr"));
        assert!(SIGN_IN_LABEL.starts_with(SIGN_IN_CUE));
        assert!(ACCOUNT_HINT.contains("every jimhillr app"));
        assert!(SIGNED_IN_TITLE.contains("jimhillr account"));
    }

    #[test]
    fn signed_in_shows_the_first_name_given() {
        assert_eq!(
            AccountState::signed_in(Some("Jim"), Some("jim"), Some("j@example.com")),
            AccountState::SignedIn("Jim".into())
        );
        assert_eq!(
            AccountState::signed_in(Some("  "), None, Some("j@example.com")),
            AccountState::SignedIn("j@example.com".into())
        );
        assert_eq!(
            AccountState::signed_in(None, None, None),
            AccountState::SignedIn("Signed in".into())
        );
    }

    #[test]
    fn initial_is_the_first_letter_upper_cased() {
        assert_eq!(initial("jim"), Some("J".into()));
        assert_eq!(initial("  @émile"), Some("É".into()));
        assert_eq!(initial("ß"), Some("SS".into()));
        assert_eq!(initial("--"), None);
    }

    #[test]
    fn signed_out_is_a_small_avatar_with_a_short_cue() {
        let html = render(AccountState::SignedOut);
        assert!(
            html.contains(r#"aria-label="Sign in with jimhillr""#),
            "{html}"
        );
        assert!(html.contains(ACCOUNT_HINT), "{html}");
        assert!(html.contains(">Sign in<"), "{html}");
        assert!(!html.contains(SIGN_OUT_LABEL), "{html}");
    }

    #[test]
    fn signed_in_is_an_initial_with_sign_out_in_its_menu() {
        let html = render(AccountState::SignedIn("Jim".into()));
        assert!(html.contains(r#"aria-label="Account: Jim""#), "{html}");
        assert!(html.contains(">J<"), "{html}");
        assert!(html.contains(SIGN_OUT_LABEL), "{html}");
        assert!(!html.contains("ds-account-cue"), "{html}");
    }

    #[test]
    fn session_replay_never_records_the_signed_in_name() {
        let html = render(AccountState::SignedIn("jim@example.com".into()));
        assert!(
            html.contains(r#"class="ds-account-menu ph-no-capture""#),
            "{html}"
        );
        let menu = html.find("ds-account-menu");
        let first_name = html.find("jim@example.com");
        assert!(
            menu.is_some() && first_name > menu,
            "the name only appears inside the menu: {html}"
        );
    }

    #[test]
    fn loading_and_error_keep_the_avatar() {
        let loading = render(AccountState::Loading);
        assert!(loading.contains("disabled"), "{loading}");
        assert!(!loading.contains("ds-account-cue"), "{loading}");
        let error = render(AccountState::Error(
            "Sign-in is unavailable right now".into(),
        ));
        assert!(error.contains(r#"role="status""#), "{error}");
        assert!(error.contains(">Sign in<"), "{error}");
    }
}
