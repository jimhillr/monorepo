//! Mobile sign-in through an address of the app's own (RFC 8252 section
//! 7.1), such as `com.example.app://callback`: a phone or tablet may put the
//! app to sleep while its browser is in front, so it can't be sure of
//! hearing an answer on `127.0.0.1` as `loopback` does.
//!
//! [`sign_in_with`] is the whole sign-in but for two things only the app can
//! do: open an address in the system's browser, and pass on each address the
//! system opens the app with. On Android those are `startActivity` and
//! `onNewIntent`; on iOS, opening a URL and being opened with one.
//!
//! **Any app or page can open the app's address**, so one is only believed
//! when it carries this sign-in's own `state`. Anything else is passed over,
//! and the sign-in goes on waiting. Another app could claim the same scheme
//! and be handed the code; without this sign-in's PKCE verifier, which never
//! leaves the app, the code is of no use to it.
//!
//! ```no_run
//! # async fn example(
//! #     config: auth_sdk::provider::ProviderConfig,
//! #     open: impl Fn(&str) -> Result<(), auth_sdk::provider::AuthError>,
//! #     mut opened_with: tokio::sync::mpsc::UnboundedReceiver<String>,
//! # ) -> Result<(), auth_sdk::provider::AuthError> {
//! use auth_sdk::native::Ask;
//! use auth_sdk::native::app_link::{AppLink, sign_in_with};
//!
//! let link = AppLink {
//!     callback: "com.example.app://callback".to_string(),
//!     signed_in: Some("com.example.app://signed-in".to_string()),
//!     ask: Ask::default(),
//! };
//! let signed_in = sign_in_with(config, &link, open, |cx| opened_with.poll_recv(cx)).await?;
//! println!("signed in as {}", signed_in.user.sub);
//! # Ok(())
//! # }
//! ```

use std::future::poll_fn;
use std::task::{Context, Poll};

use oauth2::url::Url;

use super::{Ask, NativeAuthClient, SignedIn};
use crate::flow::same_place;
use crate::provider::{AuthError, ProviderConfig};
use crate::redirect::browser_logout_url;

/// How a mobile sign-in goes: where it comes back to, and what it asks for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppLink {
    /// The app's own address for the provider's answer. It must be an
    /// Allowed Callback URL of the provider's application.
    pub callback: String,
    /// Where the browser goes once it is signed out of Auth0, which is as
    /// soon as the app has its tokens. Otherwise it stays signed in there
    /// after the app signs out, for whoever uses the browser next. An
    /// address of the app's own too, so the app is in front again, and it
    /// must be an Allowed Logout URL. `None` leaves the browser signed in.
    pub signed_in: Option<String>,
    /// What the sign-in asks the provider for.
    pub ask: Ask,
}

impl AppLink {
    /// Whether `address` is an answer to a sign-in, this one or another.
    /// With no sign-in waiting, it is to one the system closed the app
    /// during: its secrets are gone, so nobody can finish it.
    #[must_use]
    pub fn is_callback(&self, address: &str) -> bool {
        parsed(&self.callback)
            .zip(parsed(address))
            .is_some_and(|(ours, address)| same_place(&ours, &address))
    }

    /// The address that signs the browser out of `config`'s Auth0 and comes
    /// back to the app, if this link asks for that. [`sign_in_with`] opens
    /// it by itself.
    ///
    /// # Errors
    ///
    /// [`AuthError::ConfigError`] when the issuer isn't a URL.
    pub fn sign_out(&self, config: &ProviderConfig) -> Result<Option<String>, AuthError> {
        let (Some(issuer), Some(signed_in)) = (&config.issuer_url, &self.signed_in) else {
            return Ok(None);
        };
        browser_logout_url(issuer, &config.client_id, signed_in).map(Some)
    }
}

/// Sign in on a phone or tablet: `open` the system's browser, and finish
/// from the address the app is opened with.
///
/// `returned` answers with each such address, as a channel's `poll_recv`
/// does, and `None` when there will be no more. It waits as long as they
/// take, since a browser says nothing when it is closed: drop the future to
/// give up. `config.redirect_url` is replaced with the link's callback.
///
/// # Errors
///
/// Any error of [`NativeAuthClient::new`] or
/// [`NativeAuthClient::complete_login`], whatever `open` returns for the
/// sign-in page, and [`AuthError::BrowserApiError`] when `returned` ends.
pub async fn sign_in_with(
    mut config: ProviderConfig,
    link: &AppLink,
    open: impl Fn(&str) -> Result<(), AuthError>,
    mut returned: impl FnMut(&mut Context<'_>) -> Poll<Option<String>>,
) -> Result<SignedIn, AuthError> {
    config.redirect_url.clone_from(&link.callback);
    let sign_out = link.sign_out(&config)?;
    let client = NativeAuthClient::new(config).await?;
    let request = client.begin_login_for(&link.ask);
    open(&request.authorize_url)?;
    let callback = loop {
        let address = poll_fn(&mut returned).await.ok_or_else(|| {
            AuthError::BrowserApiError("the app was never opened again".to_string())
        })?;
        if link.is_callback(&address) && has_state(&address, &request.pending.csrf_token) {
            break address;
        }
        tracing::warn!("passed over an address that doesn't answer this sign-in");
    };
    // The code is used first, while the provider still knows the browser.
    // One that was refused is signed out too: it may be signed in there.
    let signed_in = client.complete_login(request.pending, &callback).await;
    if let Some(Err(e)) = sign_out.map(|address| open(&address)) {
        tracing::warn!("the browser wasn't signed out: {e}");
    }
    signed_in
}

fn parsed(address: &str) -> Option<Url> {
    Url::parse(address).ok()
}

/// Whether `address` carries `state`, as the provider's refusals do too.
fn has_state(address: &str, state: &str) -> bool {
    !state.is_empty()
        && parsed(address).is_some_and(|address| {
            let mut states = address.query_pairs().filter(|(name, _)| name == "state");
            states.next().is_some_and(|(_, value)| value == state) && states.next().is_none()
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::native::tests::{config, fake_provider};
    use std::sync::Mutex;
    use tokio::sync::mpsc::{UnboundedSender, unbounded_channel};

    const CALLBACK: &str = "com.example.app://callback";

    fn link() -> AppLink {
        AppLink {
            callback: CALLBACK.to_string(),
            signed_in: Some("com.example.app://signed-in".to_string()),
            ask: Ask::default(),
        }
    }

    /// Signs in with a browser that answers its first page with what
    /// `answers` makes of the page's `state`. Returns what became of it and
    /// every page opened.
    async fn sign_in(
        link: &AppLink,
        answers: impl Fn(&str, &UnboundedSender<String>),
    ) -> (Result<SignedIn, AuthError>, Vec<String>) {
        let config = config(fake_provider(200, "{}").await);
        let (send, mut returned) = unbounded_channel();
        let send = Mutex::new(Some(send));
        let opened = Mutex::new(Vec::new());
        let open = |url: &str| {
            opened.lock().unwrap().push(url.to_string());
            // Dropped after the first page, so waiting on would end.
            if let Some(send) = send.lock().unwrap().take() {
                answers(&query(url, "state"), &send);
            }
            Ok(())
        };
        let result = sign_in_with(config, link, open, |cx| returned.poll_recv(cx)).await;
        (result, opened.into_inner().unwrap())
    }

    fn query(url: &str, name: &str) -> String {
        let url = Url::parse(url).unwrap();
        let found = url.query_pairs().find(|(n, _)| n == name);
        found.map(|(_, value)| value.into_owned()).unwrap()
    }

    #[tokio::test]
    async fn the_answer_is_used_and_the_browser_signed_out() {
        let (result, opened) = sign_in(&link(), |state, send| {
            let _ = send.send(format!("{CALLBACK}?code=c&state={state}"));
        })
        .await;
        // The code reached the token endpoint, which gave no token here.
        assert!(
            matches!(result, Err(AuthError::TokenExchangeError(_))),
            "{result:?}"
        );
        assert_eq!(opened.len(), 2, "{opened:?}");
        assert_eq!(query(&opened[0], "redirect_uri"), CALLBACK);
        assert!(opened[1].contains("/v2/logout?"), "{}", opened[1]);
        assert_eq!(query(&opened[1], "returnTo"), "com.example.app://signed-in");
    }

    #[tokio::test]
    async fn an_address_that_does_not_answer_this_sign_in_is_passed_over() {
        let (result, opened) = sign_in(&link(), |state, send| {
            for other in [
                format!("{CALLBACK}?code=c&state=forged"),
                format!("{CALLBACK}?error=access_denied"),
                format!("{CALLBACK}?error=access_denied&state="),
                format!("{CALLBACK}?code=c&state=forged&state={state}"),
                format!("{CALLBACK}?code=c&state={state}&state=forged"),
                format!("com.example.app://signed-in?code=c&state={state}"),
                format!("com.example.other://callback?code=c&state={state}"),
                "com.example.app://signed-in".to_string(),
                "not an address".to_string(),
            ] {
                let _ = send.send(other);
            }
            let _ = send.send(format!("{CALLBACK}?error=access_denied&state={state}"));
        })
        .await;
        assert!(
            matches!(result, Err(AuthError::AuthorizationDenied(ref no)) if no.code == "access_denied"),
            "{result:?}"
        );
        assert_eq!(opened.len(), 2, "a refused browser is signed out too");
    }

    #[tokio::test]
    async fn it_ends_when_the_app_will_not_be_opened_again() {
        let (result, opened) = sign_in(&link(), |_, _| {}).await;
        assert!(matches!(result, Err(AuthError::BrowserApiError(_))));
        assert_eq!(opened.len(), 1);
    }

    #[tokio::test]
    async fn a_browser_may_stay_signed_in() {
        let link = AppLink {
            signed_in: None,
            ..link()
        };
        let (_, opened) = sign_in(&link, |state, send| {
            let _ = send.send(format!("{CALLBACK}?error=access_denied&state={state}"));
        })
        .await;
        assert_eq!(opened.len(), 1);
    }

    #[test]
    fn a_callback_is_known_by_its_address() {
        for (address, is) in [
            ("com.example.app://callback", true),
            ("com.example.app://callback?code=c&state=s", true),
            ("com.example.app://signed-in", false),
            ("com.example.app://callback/more", false),
            ("https://callback?code=c", false),
            ("", false),
        ] {
            assert_eq!(link().is_callback(address), is, "{address}");
        }
    }
}
