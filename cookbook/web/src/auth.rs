//! Sign-in with the jimhillr account in the header. Nothing on the site
//! needs it yet. The button and its words come from the design system's
//! `AccountButton`, the same in every jimhillr product.

use design_system_dioxus::{AccountButton, AccountState};
use dioxus::prelude::*;

#[cfg(target_arch = "wasm32")]
use auth_sdk::provider::{AuthError, AuthProvider, ProviderConfig};
#[cfg(target_arch = "wasm32")]
use auth_sdk::redirect::redirect_url_for_origin;
#[cfg(target_arch = "wasm32")]
use auth_sdk::web::{WebAuthProvider, fetch_origin_from_browser, silent};

/// Auth0 tenant. `ProviderConfig::auth0` builds the issuer (with the trailing
/// slash OIDC discovery needs), authorize and token URLs from it.
#[cfg(any(target_arch = "wasm32", test))]
pub const AUTH0_DOMAIN: &str = "account.jimhillr.com";
#[cfg(target_arch = "wasm32")]
pub const CLIENT_ID: &str = "savzmZnyHcvewGkQX8aaInwPFonC9k2x";

/// Where this page load's sign-in stands. Only someone who signs in ever
/// needs Auth0, so nothing is asked of it until they do: when they press
/// Sign in, when this page load is Auth0's answer, or when somebody signed in
/// to Cookbook on this browser before and hasn't signed out.
#[cfg(target_arch = "wasm32")]
pub enum Stand {
    /// Nobody has asked to sign in.
    NotAsked,
    /// Auth0 has been asked, and hasn't answered.
    Finding,
    /// Auth0 answered.
    Found(WebAuthProvider),
    /// It didn't, or it refused.
    Failed(AuthError),
}

/// The page's sign-in, in a context every component can reach.
#[cfg(target_arch = "wasm32")]
#[derive(Clone, Copy)]
pub struct Auth(Signal<Stand>);

#[cfg(target_arch = "wasm32")]
impl Auth {
    /// Starts this page load's sign-in from the address' `query`, and
    /// finishes one when that is Auth0's answer. `remembered` is
    /// `silent::remembered` as the app started, which also kept session
    /// replay off this page load.
    pub fn start(query: &str, remembered: bool) -> Self {
        let answer = is_answer(query);
        let first = if answer {
            Stand::Finding
        } else {
            Stand::NotAsked
        };
        let auth = Self(Signal::new(first));
        if answer {
            let query = query.to_string();
            spawn(async move {
                auth.find(&query).await;
            });
        } else if remembered {
            spawn(async move { auth.resume().await });
        }
        auth
    }

    /// Signs in whoever is already signed in to their jimhillr account, from
    /// any app. The button stays as it is meanwhile, and a press of it wins.
    async fn resume(mut self) {
        let Ok(config) = config() else { return };
        if let Some(provider) = silent::resume(config, None).await
            && matches!(&*self.0.peek(), Stand::NotAsked)
        {
            self.0.set(Stand::Found(provider));
        }
    }

    /// Where it stands now; the component that reads it draws again when
    /// that changes.
    pub fn read(&self) -> ReadableRef<'_, Signal<Stand>> {
        self.0.read()
    }

    /// Sends the person to Auth0, for an access token to `api` when a page
    /// needs one. The browser leaves the page; an error leaves the button
    /// saying so, and pressing it again tries again.
    pub fn sign_in(mut self, api: Option<&'static str>) {
        let go = move |auth: Self| {
            let failed = match &*auth.0.peek() {
                Stand::Found(provider) => match api {
                    Some(api) => provider.login_to_api(api),
                    None => provider.login(),
                }
                .err(),
                _ => None,
            };
            let mut stand = auth.0;
            if let Some(error) = failed {
                stand.set(Stand::Failed(error));
            }
        };
        if matches!(&*self.0.peek(), Stand::Found(_)) {
            return go(self);
        }
        self.0.set(Stand::Finding);
        // Outlives the page the button is on.
        dioxus::core::spawn_forever(async move {
            self.find("").await;
            go(self);
        });
    }

    /// Asks Auth0 how to sign in there, and finishes the sign-in `query`
    /// answers, if it does.
    async fn find(mut self, query: &str) {
        let found = match config() {
            Ok(config) => WebAuthProvider::with_query(config, query).await,
            Err(error) => Err(error),
        };
        self.0.set(match found {
            Ok(provider) => Stand::Found(provider),
            Err(error) => Stand::Failed(error),
        });
    }
}

/// Cookbook's sign-in. Auth0 sends people back to the site root always, so it
/// matches the Allowed Callback URLs from any page; the header sends the user
/// back to theirs after.
#[cfg(target_arch = "wasm32")]
fn config() -> Result<ProviderConfig, AuthError> {
    let redirect_url = fetch_origin_from_browser()
        .map(|origin| redirect_url_for_origin(&origin))
        .unwrap_or_default();
    ProviderConfig::auth0(AUTH0_DOMAIN, CLIENT_ID, redirect_url)
}

/// Whether the address' `query` is Auth0's answer to a sign-in: a `code`
/// and `state`, or an `error`.
#[cfg_attr(not(any(target_arch = "wasm32", test)), allow(dead_code))]
pub fn is_answer(query: &str) -> bool {
    query
        .trim_start_matches('?')
        .split('&')
        .filter_map(|pair| pair.split('=').next())
        .any(|name| matches!(name, "code" | "state" | "error"))
}

/// The account state to show for where the sign-in stands.
#[cfg(target_arch = "wasm32")]
fn account_state(stand: &Stand) -> AccountState {
    match stand {
        Stand::NotAsked => AccountState::SignedOut,
        Stand::Finding => AccountState::Loading,
        Stand::Failed(error) => AccountState::Error(error.user_message().into()),
        Stand::Found(provider) => match provider.user() {
            Some(user) if provider.is_authenticated() => AccountState::signed_in(
                user.name.as_deref(),
                user.preferred_username.as_deref(),
                user.email.as_deref(),
            ),
            _ => AccountState::SignedOut,
        },
    }
}

#[cfg(target_arch = "wasm32")]
pub fn render_auth_section() -> Element {
    let auth = use_context::<Auth>();

    // After a sign-in redirect the app loads at `/`; put the user back on the
    // page they clicked Login from.
    use_effect(move || {
        if let Stand::Found(provider) = &*auth.read()
            && let Some(route) = provider.return_to().and_then(crate::return_route)
        {
            navigator().replace(route);
        }
    });

    let state = account_state(&auth.read());
    rsx! {
        AccountButton {
            state,
            on_sign_in: move |()| auth.sign_in(None),
            on_sign_out: move |()| {
                if let Stand::Found(provider) = &*auth.read() {
                    let _ = provider.logout();
                }
            },
        }
    }
}

/// Native builds (tests, prerendering) have no sign-in: show the
/// signed-out button so the header looks the same.
#[cfg(not(target_arch = "wasm32"))]
pub fn render_auth_section() -> Element {
    rsx! {
        AccountButton {
            state: AccountState::SignedOut,
            on_sign_in: |()| {},
            on_sign_out: |()| {},
        }
    }
}

#[cfg(test)]
mod tests {
    use super::is_answer;

    #[test]
    fn only_auth0s_answer_counts_as_one() {
        for query in ["?code=a&state=b", "?error=access_denied", "state=b"] {
            assert!(is_answer(query), "{query}");
        }
        for query in ["", "?", "?from=plan", "?q=code"] {
            assert!(!is_answer(query), "{query}");
        }
    }
}
