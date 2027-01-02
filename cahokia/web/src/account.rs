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
use auth_sdk::web::{WebAuthProvider, fetch_origin_from_browser, fetch_query_from_browser, silent};

/// Auth0 tenant. `ProviderConfig::auth0` builds the issuer (with the trailing
/// slash OIDC discovery needs), authorize and token URLs from it.
#[cfg(any(target_arch = "wasm32", test))]
pub const AUTH0_DOMAIN: &str = "account.jimhillr.com";
#[cfg(target_arch = "wasm32")]
const CLIENT_ID: &str = "6CHDECRfCsyYdCFq1hwqKNwCHxxmum3E";

/// Where this page load's sign-in stands. Only someone who signs in needs
/// Auth0, so nothing is asked of it until they press Sign in, or this page
/// load is Auth0's answer, or somebody signed in to Cahokia on this browser
/// before and hasn't signed out.
#[cfg(target_arch = "wasm32")]
enum Stand {
    /// Nobody has asked to sign in.
    NotAsked,
    /// Auth0 has been asked, and hasn't answered.
    Finding,
    /// Auth0 answered.
    Found(WebAuthProvider),
    /// It didn't, or it refused.
    Failed(AuthError),
}

/// The page's sign-in, in a context the header can reach.
#[cfg(target_arch = "wasm32")]
#[derive(Clone, Copy)]
struct SignIn(Signal<Stand>);

#[cfg(target_arch = "wasm32")]
impl SignIn {
    /// Starts this page load's sign-in, and finishes one when the address'
    /// `query` is Auth0's answer.
    fn start(query: String) -> Self {
        let answer = is_answer(&query);
        let sign_in = Self(Signal::new(if answer {
            Stand::Finding
        } else {
            Stand::NotAsked
        }));
        if answer {
            spawn(async move { sign_in.find(&query).await });
        } else if silent::remembered() {
            spawn(async move { sign_in.resume().await });
        }
        sign_in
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

    /// Sends the person to Auth0. The browser leaves the page; an error
    /// leaves the button saying so, and pressing it again tries again.
    fn press(mut self) {
        if matches!(&*self.0.peek(), Stand::Found(_)) {
            return self.leave();
        }
        self.0.set(Stand::Finding);
        // In the whole app's care, not the header's.
        dioxus::core::spawn_forever(async move {
            self.find("").await;
            self.leave();
        });
    }

    /// Goes to Auth0's sign-in page, once Auth0 has said where it is.
    fn leave(mut self) {
        let failed = match &*self.0.peek() {
            Stand::Found(provider) => provider.login().err(),
            _ => None,
        };
        if let Some(error) = failed {
            self.0.set(Stand::Failed(error));
        }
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

/// Cahokia's sign-in. Auth0 sends people back to the site root always, so it
/// matches the Allowed Callback URLs from any page; the user is sent back to
/// their page after.
#[cfg(target_arch = "wasm32")]
fn config() -> Result<ProviderConfig, AuthError> {
    let redirect_url = fetch_origin_from_browser()
        .map(|origin| redirect_url_for_origin(&origin))
        .unwrap_or_default();
    ProviderConfig::auth0(AUTH0_DOMAIN, CLIENT_ID, redirect_url)
}

/// Whether the address' `query` is Auth0's answer to a sign-in. Every answer,
/// a code or a refusal, carries the `state` it was asked with, and `auth_sdk`
/// takes none without it.
#[cfg(any(target_arch = "wasm32", test))]
fn is_answer(query: &str) -> bool {
    query
        .trim_start_matches('?')
        .split('&')
        .any(|pair| pair.starts_with("state="))
}

/// Gives the components below the page's sign-in. Call it above the router,
/// which rewrites `/?code=...` to `/` before a future first runs.
#[cfg(target_arch = "wasm32")]
pub fn use_sign_in() {
    use_context_provider(|| SignIn::start(fetch_query_from_browser().unwrap_or_default()));
}

/// The account button, and after a sign-in the way back to the page it
/// started from.
#[cfg(target_arch = "wasm32")]
#[component]
pub fn Account() -> Element {
    let sign_in = use_context::<SignIn>();

    // After a sign-in redirect the app loads at `/`; put the user back on the
    // page they signed in from.
    use_effect(move || {
        if let Stand::Found(provider) = &*sign_in.0.read()
            && let Some(route) = provider.return_to().and_then(crate::return_route)
        {
            navigator().replace(route);
        }
    });

    let state = account_state(&sign_in.0.read());
    rsx! {
        AccountButton {
            state,
            on_sign_in: move |()| sign_in.press(),
            on_sign_out: move |()| {
                if let Stand::Found(provider) = &*sign_in.0.peek()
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
        AccountButton { state: AccountState::SignedOut, on_sign_in: |()| {}, on_sign_out: |()| {} }
    }
}

/// The jimhillr account state to show for where the sign-in stands.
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

#[cfg(test)]
mod tests {
    use super::is_answer;

    #[test]
    fn only_auth0s_answer_counts_as_one() {
        for query in ["?code=a&state=b", "?error=access_denied&state=b"] {
            assert!(is_answer(query), "{query}");
        }
        for query in ["", "?", "?tab=state", "?code=a", "?estate=b"] {
            assert!(!is_answer(query), "{query}");
        }
    }
}
