//! Who is signed in. Cued never sends anyone to the sign-in page by itself:
//! only a press of Sign in does. The token stays in memory, so a reload
//! signs in again (standards decision 0044 item 3).

use auth_sdk_access_ui::{ui::SignIn, wire};
use design_system_dioxus::AccountState;
use dioxus::prelude::*;

/// The sign-in page's address, which is in the CSP too.
#[cfg(any(target_arch = "wasm32", test))]
pub const AUTH0_DOMAIN: &str = "account.jimhillr.com";

/// Cued's application at Auth0. Not made yet: infra makes it when Cued goes
/// live and its ID goes here (../../issues/mvp-go-live.md).
#[cfg(target_arch = "wasm32")]
const CLIENT_ID: &str = "cued-has-no-client-yet";

/// The API a token must be for, as the Worker's (both `build.rs` files).
#[cfg(target_arch = "wasm32")]
const AUDIENCE: &str = env!("CUED_AUDIENCE");

/// Where the person's sign-in stands.
// Native builds (tests) are always signed out.
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Session {
    /// Still finding out, or finishing a sign-in.
    Loading,
    SignedOut,
    /// Signed in: the token to send, and the name to show.
    In {
        token: String,
        /// Proves a recent sign-in, for erasing an account.
        id_token: Option<String>,
        name: String,
    },
    /// Sign-in failed, in words to show.
    Failed(String),
}

impl Session {
    /// What the header's account button shows.
    pub fn account(&self) -> AccountState {
        match self {
            Self::Loading => AccountState::Loading,
            Self::SignedOut => AccountState::SignedOut,
            Self::In { name, .. } => AccountState::SignedIn(name.clone()),
            Self::Failed(words) => AccountState::Error(words.clone()),
        }
    }

    /// What deleting or keeping the account sends. `None` signed out.
    pub fn sign_in(&self) -> Option<SignIn> {
        match self {
            Self::In {
                token, id_token, ..
            } => Some(SignIn {
                url: format!("{}{}", crate::api::origin(), wire::account::PATH),
                access_token: token.clone(),
                id_token: id_token.clone(),
            }),
            _ => None,
        }
    }
}

/// The session, and how to change it.
#[derive(Clone, Copy, PartialEq)]
pub struct Signing {
    pub session: ReadSignal<Session>,
    pub sign_in: Callback<()>,
    /// Signs in again when the last time was over an hour ago, which
    /// erasing an account asks for.
    pub sign_in_again: Callback<()>,
    pub sign_out: Callback<()>,
}

pub fn use_sign() -> Signing {
    use_context()
}

/// Gives every page the [`Signing`] of this page load.
#[cfg(target_arch = "wasm32")]
pub fn provide() {
    use auth_sdk::provider::{AuthError, AuthProvider, ProviderConfig};
    use auth_sdk::redirect::redirect_url_for_origin;
    use auth_sdk::web::{WebAuthProvider, fetch_origin_from_browser, fetch_query_from_browser};

    // Read now, before the router rewrites `/?code=...` to `/`.
    let query = use_hook(|| fetch_query_from_browser().unwrap_or_default());
    let auth: Resource<Result<WebAuthProvider, AuthError>> = use_resource(move || {
        let query = query.clone();
        async move {
            // Always the site root, the one address Auth0 sends people back
            // to; `frame::Frame` then puts them on the page they came from.
            let redirect = fetch_origin_from_browser()
                .map_or_default(|origin| redirect_url_for_origin(&origin));
            let config = ProviderConfig::auth0(AUTH0_DOMAIN, CLIENT_ID, redirect)?;
            WebAuthProvider::with_query(config, &query).await
        }
    });
    let session = use_memo(move || match &*auth.read() {
        None => Session::Loading,
        Some(Err(error)) => Session::Failed(error.user_message().into()),
        Some(Ok(provider)) => match provider.access_token().zip(provider.user()) {
            None => Session::SignedOut,
            Some((token, user)) => Session::In {
                token: token.secret().to_owned(),
                id_token: provider.id_token().map(ToOwned::to_owned),
                name: shown_name(
                    user.name.as_deref(),
                    user.preferred_username.as_deref(),
                    user.email.as_deref(),
                ),
            },
        },
    });
    // Either sends the browser away; an error leaves the page as it is.
    let sign_in = use_callback(move |()| {
        if let Some(Ok(provider)) = &*auth.peek() {
            let _ = provider.login_to_api(AUDIENCE);
        }
    });
    let sign_in_again = use_callback(move |()| {
        if let Some(Ok(provider)) = &*auth.peek() {
            let _ = provider.sign_in_again(AUDIENCE, std::time::Duration::from_secs(3600));
        }
    });
    let sign_out = use_callback(move |()| {
        if let Some(Ok(provider)) = &*auth.peek() {
            let _ = provider.logout();
        }
    });
    let came_from = use_memo(move || match &*auth.read() {
        Some(Ok(provider)) => provider.return_to().and_then(crate::return_route),
        _ => None,
    });
    use_context_provider(|| CameFrom(came_from.into()));
    use_context_provider(|| Signing {
        session: session.into(),
        sign_in,
        sign_in_again,
        sign_out,
    });
}

/// Native builds (tests) have no sign-in: everyone is signed out.
#[cfg(not(target_arch = "wasm32"))]
pub fn provide() {
    let session = use_signal(|| Session::SignedOut);
    let nothing = use_callback(|()| {});
    let nowhere = use_signal(|| None);
    use_context_provider(|| CameFrom(nowhere.into()));
    use_context_provider(|| Signing {
        session: session.into(),
        sign_in: nothing,
        sign_in_again: nothing,
        sign_out: nothing,
    });
}

/// The page Sign in was pressed on, once a sign-in has finished.
#[derive(Clone, Copy)]
pub struct CameFrom(pub ReadSignal<Option<crate::Route>>);

#[cfg(target_arch = "wasm32")]
fn shown_name(name: Option<&str>, username: Option<&str>, email: Option<&str>) -> String {
    match AccountState::signed_in(name, username, email) {
        AccountState::SignedIn(name) => name,
        _ => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_worker_takes_tokens_from_the_sign_in_this_app_uses() {
        let worker = include_str!("../../worker/wrangler.toml");
        let issuer = format!("AUTH0_ISSUER = \"https://{AUTH0_DOMAIN}/\"");
        assert!(worker.lines().any(|line| line == issuer), "{issuer}");
    }
}
