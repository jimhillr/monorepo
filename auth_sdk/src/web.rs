pub mod silent;

use std::time::Duration;

use web_sys::UrlSearchParams;

use crate::flow::{self, Ask, OidcClient, PendingLogin, SignedIn};
use crate::page_cache;
use crate::provider::{
    AccessToken, AppState, AuthError, AuthProvider, CsrfTokenState, CsrfTokenWrapper, NonceWrapper,
    PkceVerifierWrapper, ProviderConfig, Refusal, User,
};
use crate::redirect::{logout_url, safe_return_path, strip_authorization_response};

const DEFAULT_APP_STATE_STORAGE_KEY: &str = "auth_app_state";

#[derive(Clone)]
pub struct WebAuthProvider {
    client: OidcClient,
    issuer_url: String,
    client_id: String,
    access_token: Option<AccessToken>,
    id_token: Option<String>,
    user: Option<User>,
    return_to: Option<String>,
}

impl WebAuthProvider {
    /// Discover the provider and, when this page load is a sign-in callback,
    /// finish that sign-in.
    ///
    /// # Errors
    ///
    /// Any error of OIDC discovery, or of finishing the sign-in when the page
    /// URL carries an authorization response.
    pub async fn new(config: ProviderConfig) -> Result<WebAuthProvider, AuthError> {
        let query = fetch_query_from_browser().unwrap_or_default();
        Self::with_query(config, &query).await
    }

    /// Like [`WebAuthProvider::new`], with the page's `query` as
    /// [`fetch_query_from_browser`] read it when the app started.
    ///
    /// An app with a router needs this: Dioxus' router rewrites an address
    /// its routes don't spell exactly, so `/?code=...` is `/` by the time a
    /// future first runs, and `new` would miss the sign-in without an error.
    ///
    /// # Errors
    ///
    /// As [`WebAuthProvider::new`].
    pub async fn with_query(
        config: ProviderConfig,
        query: &str,
    ) -> Result<WebAuthProvider, AuthError> {
        let client = flow::discover(&config).await?;
        let issuer_url = config.issuer_url.clone().unwrap_or_default();

        // The provider refused the sign-in (the person cancelled, a
        // multi-factor step failed, an Action denied it): say so, rather
        // than land on the signed-out page as if nothing had happened.
        if let Some(refusal) = error_in_query(query) {
            clear_authorization_response_from_browser();
            remove_app_state_from_browser();
            return Err(refusal);
        }

        let (signed_in, return_to) =
            if let Ok((authorization_code, state)) = code_and_state_in_query(query) {
                let result = handle_redirect(&client, authorization_code, state).await;
                // The code is single-use: take it (and the state) out of the
                // address bar and drop the stored login state whether or not
                // the exchange worked, so a reload doesn't replay it.
                clear_authorization_response_from_browser();
                let app_state = fetch_app_state_from_browser().ok();
                remove_app_state_from_browser();
                let signed_in = result?;
                silent::remember();
                let return_to =
                    safe_return_path(app_state.as_ref().and_then(|s| s.return_to.as_deref()));
                (Some(signed_in), Some(return_to))
            } else {
                (None, None)
            };

        let (access_token, id_token, user) = match signed_in {
            Some(s) => (Some(s.access_token), Some(s.id_token), Some(s.user)),
            None => (None, None, None),
        };
        Ok(WebAuthProvider {
            client,
            issuer_url,
            client_id: config.client_id,
            access_token,
            id_token,
            user,
            return_to,
        })
    }

    /// Somebody [`silent::resume`] found already signed in.
    fn resumed(client: OidcClient, config: ProviderConfig, signed_in: SignedIn) -> Self {
        Self {
            client,
            issuer_url: config.issuer_url.unwrap_or_default(),
            client_id: config.client_id,
            access_token: Some(signed_in.access_token),
            id_token: Some(signed_in.id_token),
            user: Some(signed_in.user),
            return_to: None,
        }
    }

    /// The same-origin path the user was on when they clicked Login.
    ///
    /// `Some` only on the page load that completed a sign-in redirect. The
    /// redirect URI is always the site root, so the app navigates here to
    /// put the user back where they started.
    #[must_use]
    pub fn return_to(&self) -> Option<&str> {
        self.return_to.as_deref()
    }

    /// Like [`AuthProvider::login`], but asks for an access token for the
    /// API `audience`: a JWT that API's server verifies, carrying the
    /// user's permissions there (Auth0's `audience` parameter).
    ///
    /// # Errors
    ///
    /// When session storage can't keep the sign-in state, or the browser
    /// can't be sent to the provider.
    pub fn login_to_api(&self, audience: &str) -> Result<(), AuthError> {
        self.start_login(&Ask {
            audience: Some(audience.to_string()),
            ..Ask::default()
        })
    }

    /// Like [`WebAuthProvider::login_to_api`], for a step that needs a
    /// sign-in no older than `max_age`, such as deleting the
    /// account (decision 0008). Auth0 asks for the password or passkey
    /// again only when the last sign-in is older.
    ///
    /// # Errors
    ///
    /// As [`WebAuthProvider::login_to_api`].
    pub fn sign_in_again(&self, audience: &str, max_age: Duration) -> Result<(), AuthError> {
        self.start_login(&Ask {
            audience: Some(audience.to_string()),
            max_age: Some(max_age),
            ..Ask::default()
        })
    }

    /// The ID token of this page load's sign-in, for an API that has to
    /// check when the person signed in. Never store it.
    #[must_use]
    pub fn id_token(&self) -> Option<&str> {
        self.id_token.as_deref()
    }

    fn start_login(&self, ask: &Ask) -> Result<(), AuthError> {
        tracing::info!("Initiating OIDC login flow with nonce validation");

        let (auth_url, pending) = flow::begin(&self.client, ask);
        tracing::debug!("Generated PKCE verifier, CSRF token and nonce for login");

        store_app_state_in_browser(&AppState {
            return_to: fetch_current_path_from_browser(),
            csrf_token: Some(CsrfTokenWrapper::new(pending.csrf_token)),
            pkce_verifier: Some(PkceVerifierWrapper::new(pending.pkce_verifier)),
            nonce: Some(NonceWrapper::new(pending.nonce)),
        })?;

        tracing::debug!("Stored authentication state with nonce in browser session storage");

        redirect_browser(auth_url.as_ref())
    }
}

impl AuthProvider for WebAuthProvider {
    /// Signed in on this page load. Tokens live in memory only; an app that
    /// calls [`silent::resume`] as it starts signs the person back in after a
    /// reload, and any other waits for the button.
    fn is_authenticated(&self) -> bool {
        self.access_token.is_some()
    }

    /// Always false: [`WebAuthProvider::new`] finishes everything before it
    /// returns, so the app's own resource state is the loading state.
    fn is_loading(&self) -> bool {
        false
    }

    /// Always `None`: errors come back from [`WebAuthProvider::new`].
    fn error(&self) -> Option<crate::provider::AuthError> {
        None
    }

    fn login(&self) -> Result<(), AuthError> {
        self.start_login(&Ask::default())
    }

    /// Drop the stored sign-in state and send the browser to the
    /// provider's logout endpoint, which returns to the site's origin. The
    /// page left behind never comes back signed in, not even with the
    /// browser's Back button.
    fn logout(&self) -> Result<(), AuthError> {
        silent::forget();
        remove_app_state_from_browser();
        let origin = fetch_origin_from_browser()
            .ok_or_else(|| AuthError::BrowserApiError("no page origin".to_string()))?;
        let url = logout_url(&self.issuer_url, &self.client_id, &origin)?;
        if let Err(error) = page_cache::never_restore() {
            // Signing out matters more: leave the page anyway.
            tracing::warn!("the signed-out page may stay in the browser's memory: {error}");
        }
        redirect_browser(&url)
    }

    fn user(&self) -> Option<crate::provider::User> {
        self.user.clone()
    }

    fn access_token(&self) -> Option<crate::provider::AccessToken> {
        self.access_token.clone()
    }
}

#[must_use]
pub fn fetch_current_location_from_browser() -> Option<String> {
    if let Some(window) = web_sys::window() {
        return window.location().href().ok();
    }
    None
}
/// The site origin, such as `https://jimhillr-cahokia.pages.dev`.
///
/// Pass it to [`crate::redirect::redirect_url_for_origin`] for a stable
/// `redirect_url`.
#[must_use]
pub fn fetch_origin_from_browser() -> Option<String> {
    web_sys::window()?.location().origin().ok()
}

/// The current page as a same-origin path: pathname, query and hash.
fn fetch_current_path_from_browser() -> Option<String> {
    let location = web_sys::window()?.location();
    Some(format!(
        "{}{}{}",
        location.pathname().ok()?,
        location.search().ok()?,
        location.hash().ok()?
    ))
}

/// Replace the current history entry with the same URL minus the
/// authorization response (`code`, `state`, `error`, `error_description`).
fn clear_authorization_response_from_browser() {
    let Some(window) = web_sys::window() else {
        return;
    };
    let location = window.location();
    let (Ok(pathname), Ok(search), Ok(hash)) =
        (location.pathname(), location.search(), location.hash())
    else {
        return;
    };
    let url = format!("{pathname}{}{hash}", strip_authorization_response(&search));
    if let Ok(history) = window.history()
        && history
            .replace_state_with_url(&web_sys::wasm_bindgen::JsValue::NULL, "", Some(&url))
            .is_err()
    {
        tracing::warn!("failed to clear the authorization response from the URL");
    }
}

fn remove_app_state_from_browser() {
    if let Some(Ok(Some(storage))) = web_sys::window().map(|w| w.session_storage()) {
        let _ = storage.remove_item(DEFAULT_APP_STATE_STORAGE_KEY);
    }
}

/// The page's query string, such as `?code=...&state=...` on a sign-in
/// callback. An app with a router reads it before the router starts, for
/// [`WebAuthProvider::with_query`].
#[must_use]
pub fn fetch_query_from_browser() -> Option<String> {
    web_sys::window()?.location().search().ok()
}

/// The `error` of an authorization response in the page's `query`, as
/// [`AuthError::AuthorizationDenied`] with its `error_description`. Only
/// with a `state` too, as the provider sends it, so a page's own `error`
/// parameter is never mistaken for one.
fn error_in_query(query: &str) -> Option<AuthError> {
    let params = UrlSearchParams::new_with_str(query).ok()?;
    params.get("state")?;
    Some(AuthError::AuthorizationDenied(Refusal {
        code: params.get("error")?,
        description: params.get("error_description"),
    }))
}

fn code_and_state_in_query(query: &str) -> Result<(String, CsrfTokenState), AuthError> {
    let params = UrlSearchParams::new_with_str(query)
        .map_err(|_| AuthError::BrowserApiError("failed to parse URL search params".to_string()))?;
    let code = params
        .get("code")
        .ok_or_else(|| AuthError::MissingUrlParameter("code".to_string()))?;
    let state = params
        .get("state")
        .ok_or_else(|| AuthError::MissingUrlParameter("state".to_string()))?;
    Ok((code, CsrfTokenState::new(state)))
}

fn redirect_browser(url: &str) -> Result<(), AuthError> {
    let window = web_sys::window()
        .ok_or_else(|| AuthError::BrowserApiError("window object not available".to_string()))?;
    window
        .open_with_url_and_target_and_features(url, "_self", "")
        .map(|_| ())
        .map_err(|_| AuthError::BrowserApiError("failed to redirect browser".to_string()))
}

fn store_app_state_in_browser(app_state: &AppState) -> Result<(), AuthError> {
    let window = web_sys::window()
        .ok_or_else(|| AuthError::BrowserApiError("window object not available".to_string()))?;
    let storage = window
        .session_storage()
        .map_err(|_| AuthError::BrowserApiError("failed to access session storage".to_string()))?
        .ok_or_else(|| AuthError::BrowserApiError("session storage not available".to_string()))?;
    let json = serde_json::to_string(app_state).map_err(|e| {
        AuthError::SerializationError(format!("failed to serialize app state: {e}"))
    })?;
    storage
        .set_item(DEFAULT_APP_STATE_STORAGE_KEY, &json)
        .map_err(|_| {
            AuthError::BrowserApiError("failed to store app state in session storage".to_string())
        })
}

fn fetch_app_state_from_browser() -> Result<AppState, AuthError> {
    let window = web_sys::window()
        .ok_or_else(|| AuthError::BrowserApiError("window object not available".to_string()))?;
    let storage = window
        .session_storage()
        .map_err(|_| AuthError::BrowserApiError("failed to access session storage".to_string()))?
        .ok_or_else(|| AuthError::BrowserApiError("session storage not available".to_string()))?;
    let item = storage
        .get_item(DEFAULT_APP_STATE_STORAGE_KEY)
        .map_err(|_| {
            AuthError::BrowserApiError(
                "failed to retrieve app state from session storage".to_string(),
            )
        })?;
    match item {
        Some(json) => serde_json::from_str(&json).map_err(|e| {
            AuthError::SerializationError(format!("failed to deserialize app state: {e}"))
        }),
        _ => Err(AuthError::MissingStateData(
            "app state not found in session storage".to_string(),
        )),
    }
}

async fn handle_redirect(
    client: &OidcClient,
    authorization_code: String,
    state: CsrfTokenState,
) -> Result<SignedIn, AuthError> {
    tracing::info!("Processing OIDC redirect callback");

    let app_state = fetch_app_state_from_browser()?;
    let pending = PendingLogin {
        csrf_token: app_state
            .csrf_token
            .ok_or_else(|| AuthError::MissingStateData("csrf_token".to_string()))?
            .0,
        pkce_verifier: app_state
            .pkce_verifier
            .ok_or_else(|| AuthError::MissingStateData("pkce_verifier".to_string()))?
            .0,
        nonce: app_state
            .nonce
            .ok_or_else(|| AuthError::MissingStateData("nonce".to_string()))?
            .0,
    };

    // flow::finish checks the state, sends the PKCE verifier, requires an
    // ID token and validates its nonce.
    flow::finish(client, &authorization_code, &state.0, pending).await
}

#[cfg(test)]
mod tests {
    use super::*;

    // The flow itself is tested natively in `flow` and `native`; this only
    // checks that the web provider rejects a config with no issuer.
    #[tokio::test]
    async fn new_needs_an_issuer_url() {
        let config = ProviderConfig {
            client_id: "test_client_id".to_string(),
            auth_url: "https://example.com/authorize".to_string(),
            token_url: "https://example.com/token".to_string(),
            redirect_url: "https://example.com/callback".to_string(),
            issuer_url: None,
        };
        assert!(matches!(
            WebAuthProvider::new(config).await,
            Err(AuthError::ConfigError(_))
        ));
    }
}
