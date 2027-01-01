//! The sign-in, wired to the browser. It starts only when the person
//! presses **Sign in** (standards decision 0051), never by itself.

use dioxus::prelude::*;

use crate::account::Standing;

/// Auth0's address for every jimhillr app.
#[cfg(target_arch = "wasm32")]
const AUTH0_DOMAIN: &str = "account.jimhillr.com";
/// The Bear Down application in Auth0. Public: every browser that signs in
/// sends it. From `chores creds runs --run <id> --plan` (infra/README.md).
#[cfg(any(target_arch = "wasm32", test))]
const CLIENT_ID: &str = "7ChYLxi7X28mLMOCuGWvL6CtEPTXc4no";
/// The API the token is for, `AUTH0_AUDIENCE` in `../live/wrangler.toml`:
/// `/admin` on the product's API host (`docs/product.toml`).
#[cfg(any(target_arch = "wasm32", test))]
fn audience() -> String {
    let host = include_str!("../../docs/product.toml")
        .lines()
        .find_map(|line| line.strip_prefix("api_host = "))
        .unwrap_or_default();
    format!("https://{}/admin", host.trim_matches('"'))
}
/// Where Auth0 sends the person back to, on this site: `signing_in_at` in
/// `infra/src/stacks/mod.rs`.
#[cfg(any(target_arch = "wasm32", test))]
const PATH: &str = "/admin";

/// Where the person stands, and what they can do about it.
pub struct Session {
    pub standing: Standing,
    pub on_sign_in: EventHandler<()>,
    pub on_sign_out: EventHandler<()>,
}

/// `path` on this site, as the full address the shared pages call.
#[cfg(target_arch = "wasm32")]
pub fn here(path: &str) -> String {
    let origin = auth_sdk::web::fetch_origin_from_browser().unwrap_or_default();
    format!("{origin}{path}")
}

#[cfg(not(target_arch = "wasm32"))]
pub fn here(path: &str) -> String {
    format!("https://bear-down.example{path}")
}

/// Seconds since 1970, by the browser's clock.
#[cfg(target_arch = "wasm32")]
pub fn now() -> u64 {
    (js_sys::Date::now() / 1000.0) as u64
}

#[cfg(not(target_arch = "wasm32"))]
pub fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |since| since.as_secs())
}

/// Leaves for another page of the site.
#[cfg(target_arch = "wasm32")]
pub fn go(path: &str) {
    if let Some(window) = web_sys::window() {
        // Only fails for an address that doesn't parse; these all do.
        let _ = window.location().set_href(path);
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub fn go(_path: &str) {}

#[cfg(target_arch = "wasm32")]
pub fn use_session() -> Session {
    use auth_sdk::provider::{AuthError, AuthProvider, ProviderConfig};
    use auth_sdk::web::{WebAuthProvider, fetch_query_from_browser};

    async fn provider(query: &str) -> Result<WebAuthProvider, AuthError> {
        let config = ProviderConfig::auth0(AUTH0_DOMAIN, CLIENT_ID, here(PATH))?;
        WebAuthProvider::with_query(config, query).await
    }

    let query = use_hook(|| fetch_query_from_browser().unwrap_or_default());
    let auth = use_resource(move || {
        let query = query.clone();
        async move { provider(&query).await }
    });
    // The Worker's answer for this page load's token.
    let answer = use_resource(move || async move {
        let token = match &*auth.read() {
            Some(Ok(provider)) => provider.access_token()?,
            _ => return None,
        };
        Some(ask(token.secret()).await)
    });
    let mut pressed_too_early = use_signal(|| None::<AuthError>);

    let standing = match (&*pressed_too_early.read(), &*auth.read()) {
        (Some(error), _) | (None, Some(Err(error))) => {
            Standing::Stopped(crate::account::stopped(error))
        }
        (None, None) => Standing::Loading,
        (None, Some(Ok(provider))) if provider.is_authenticated() => {
            answer.read().clone().flatten().unwrap_or(Standing::Loading)
        }
        (None, Some(Ok(_))) => Standing::SignedOut,
    };
    Session {
        standing,
        on_sign_in: EventHandler::new(move |()| {
            spawn(async move {
                // Afresh, so it also works after a sign-in that stopped.
                let started = match provider("").await {
                    Ok(provider) => provider.login_to_api(&audience()),
                    Err(error) => Err(error),
                };
                pressed_too_early.set(started.err());
            });
        }),
        on_sign_out: EventHandler::new(move |()| {
            if let Some(Ok(provider)) = &*auth.read() {
                // The browser leaves; an error leaves the page as it is.
                let _ = provider.logout();
            }
        }),
    }
}

/// Asks the Worker who the holder of `token` is.
#[cfg(target_arch = "wasm32")]
async fn ask(token: &str) -> Standing {
    use crate::account::{Token, UNREADABLE};

    let sent = reqwest::Client::new()
        .get(here("/api/me"))
        .bearer_auth(token)
        .send()
        .await;
    let Ok(answer) = sent else {
        return Standing::Unavailable(UNREADABLE.into());
    };
    let status = answer.status().as_u16();
    let body = answer.text().await.unwrap_or_default();
    Standing::from_answer(status, &body, Token(token.to_owned()))
}

/// Native builds (tests) have no sign-in: everyone is signed out.
#[cfg(not(target_arch = "wasm32"))]
pub fn use_session() -> Session {
    Session {
        standing: Standing::SignedOut,
        on_sign_in: EventHandler::new(|()| {}),
        on_sign_out: EventHandler::new(|()| {}),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Auth0's client IDs are 32 letters and digits. Its secrets are 64 long.
    #[test]
    fn the_client_id_is_an_id_and_no_secret() {
        assert_eq!(CLIENT_ID.len(), 32);
        assert!(CLIENT_ID.chars().all(|c| c.is_ascii_alphanumeric()));
    }

    #[test]
    fn the_token_is_for_the_api_the_worker_checks() {
        let wrangler = include_str!("../../live/wrangler.toml");
        assert!(wrangler.contains(&format!("AUTH0_AUDIENCE = \"{}\"", audience())));
    }

    #[test]
    fn auth0_sends_people_back_to_this_page_and_no_other() {
        let host = include_str!("../../docs/product.toml")
            .lines()
            .find_map(|line| line.strip_prefix("site_host = "))
            .map(|host| host.trim_matches('"'));
        let site = format!("https://{}", host.unwrap_or_default());
        let made = include_str!("../../../infra/out/auth0/main.tf.json");
        assert!(made.contains(&format!("\"{site}{PATH}\"")));
        assert!(!made.contains(&format!("\"{site}/\"")));
    }
}
