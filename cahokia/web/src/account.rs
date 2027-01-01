//! Sign-in with the jimhillr account, at the top right of every page. The
//! button and its words are the design system's `AccountButton`, the same in
//! every jimhillr product.

use design_system_dioxus::{AccountButton, AccountState};
use dioxus::prelude::*;

#[cfg(target_arch = "wasm32")]
use auth_sdk::provider::{AuthError, AuthProvider, ProviderConfig};
#[cfg(target_arch = "wasm32")]
use auth_sdk::redirect::redirect_url_for_origin;
#[cfg(target_arch = "wasm32")]
use auth_sdk::web::{WebAuthProvider, fetch_origin_from_browser, fetch_query_from_browser};

/// Auth0 tenant. `ProviderConfig::auth0` builds the issuer (with the trailing
/// slash OIDC discovery needs), authorize and token URLs from it.
#[cfg(any(target_arch = "wasm32", test))]
pub const AUTH0_DOMAIN: &str = "account.jimhillr.com";
#[cfg(target_arch = "wasm32")]
const CLIENT_ID: &str = "6CHDECRfCsyYdCFq1hwqKNwCHxxmum3E";

#[cfg(target_arch = "wasm32")]
type SignIn = Resource<Result<WebAuthProvider, AuthError>>;

/// Gives the components below the page's sign-in. Call it above the router,
/// which rewrites `/?code=...` to `/` before a future first runs.
#[cfg(target_arch = "wasm32")]
pub fn use_sign_in_provider() {
    let query = use_hook(|| fetch_query_from_browser().unwrap_or_default());
    let auth: SignIn = use_resource(move || {
        let query = query.clone();
        async move {
            // Always the site root, so it matches Auth0's Allowed Callback URLs
            // from any page; the user is sent back to their page after.
            let redirect_url = fetch_origin_from_browser()
                .map(|origin| redirect_url_for_origin(&origin))
                .unwrap_or_default();
            match ProviderConfig::auth0(AUTH0_DOMAIN, CLIENT_ID, redirect_url) {
                Ok(config) => WebAuthProvider::with_query(config, &query).await,
                Err(error) => Err(error),
            }
        }
    });
    use_context_provider(|| auth);
}

/// The account button, and after a sign-in the way back to the page it
/// started from.
#[cfg(target_arch = "wasm32")]
#[component]
pub fn Account() -> Element {
    let auth = use_context::<SignIn>();
    let auth_state = auth.read();

    // After a sign-in redirect the app loads at `/`; put the user back on the
    // page they signed in from.
    use_effect(move || {
        if let Some(Ok(provider)) = &*auth.read()
            && let Some(route) = provider.return_to().and_then(crate::return_route)
        {
            navigator().replace(route);
        }
    });

    rsx! {
        AccountButton {
            state: account_state(auth_state.as_ref()),
            on_sign_in: move |()| {
                if let Some(Ok(provider)) = &*auth.peek()
                    && let Err(e) = provider.login()
                {
                    eprintln!("Sign-in error: {e}");
                }
            },
            on_sign_out: move |()| {
                if let Some(Ok(provider)) = &*auth.peek()
                    && let Err(e) = provider.logout()
                {
                    eprintln!("Sign-out error: {e}");
                }
            },
        }
    }
}

/// Outside a browser nobody signs in. The button looks as it does in the
/// app's first moment, so nothing moves when the app takes over.
#[cfg(not(target_arch = "wasm32"))]
#[component]
pub fn Account() -> Element {
    rsx! {
        AccountButton { state: AccountState::Loading, on_sign_in: |()| {}, on_sign_out: |()| {} }
    }
}

/// The jimhillr account state to show for the provider's state.
#[cfg(target_arch = "wasm32")]
fn account_state(auth: Option<&Result<WebAuthProvider, AuthError>>) -> AccountState {
    match auth {
        None => AccountState::Loading,
        Some(Err(err)) => AccountState::Error(err.user_message().into()),
        Some(Ok(provider)) => match provider.user() {
            Some(user) if provider.is_authenticated() => AccountState::signed_in(
                user.name.as_deref(),
                user.preferred_username.as_deref(),
                user.email.as_deref(),
            ),
            _ => AccountState::SignedOut,
        },
    }
}
