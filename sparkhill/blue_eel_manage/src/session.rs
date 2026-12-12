//! Sign-in in the browser, then asking the app's server who this is.

use auth_sdk::provider::{AuthError, AuthProvider, ProviderConfig};
use auth_sdk::web::{WebAuthProvider, fetch_origin_from_browser};

use crate::access::Access;
use crate::{AUDIENCE, AUTH0_DOMAIN, CLIENT_ID};

/// The sign-in provider, when there is one, and where that leaves the user.
pub struct Session {
    provider: Option<WebAuthProvider>,
    pub access: Access,
}

impl Session {
    /// Send the browser to Auth0 for a token for this app's API.
    pub fn sign_in(&self) {
        if let Some(provider) = &self.provider
            && let Err(error) = provider.login_to_api(AUDIENCE)
        {
            tracing::warn!("sign-in didn't start: {error}");
        }
    }

    /// Forget the token and sign out of Auth0 too, so a shared computer
    /// doesn't keep the expert signed in; Auth0 sends the browser back here.
    pub fn sign_out(&self) {
        if let Some(provider) = &self.provider
            && let Err(error) = provider.logout()
        {
            tracing::warn!("sign-out didn't start: {error}");
        }
    }
}

/// Finish any sign-in on this page load and ask the server about the token.
pub async fn start() -> Session {
    if CLIENT_ID.is_empty() {
        return Session {
            provider: None,
            access: Access::NotConfigured,
        };
    }
    let origin = fetch_origin_from_browser().unwrap_or_default();
    let config = ProviderConfig {
        client_id: CLIENT_ID.into(),
        auth_url: format!("{AUTH0_DOMAIN}authorize"),
        token_url: format!("{AUTH0_DOMAIN}oauth/token"),
        // Always the site root: Auth0 matches callbacks exactly.
        redirect_url: format!("{origin}/"),
        issuer_url: Some(AUTH0_DOMAIN.into()),
    };
    let provider = match WebAuthProvider::new(config).await {
        Ok(provider) => provider,
        Err(error) => {
            tracing::warn!("sign-in failed: {error}");
            let access = match error {
                AuthError::AuthorizationDenied(detail) => Access::refused(&detail),
                // The kind of failure, never its details (which can carry
                // server text): enough for Jim to tell me what broke.
                _ => Access::Unavailable(format!(
                    "Sign-in didn't work ({}). Reload the page and try again.",
                    error.user_message()
                )),
            };
            return Session {
                provider: None,
                access,
            };
        }
    };
    let access = match (provider.access_token(), provider.user()) {
        (Some(token), Some(user)) => {
            let name = user.name.clone().or(user.preferred_username.clone());
            let name = name.unwrap_or_else(|| "an expert".into());
            ask_server(token.secret(), &user.sub, &name).await
        }
        _ => Access::SignedOut,
    };
    Session {
        provider: Some(provider),
        access,
    }
}

/// `GET /api/me` with the access token.
async fn ask_server(token: &str, sub: &str, name: &str) -> Access {
    let origin = fetch_origin_from_browser().unwrap_or_default();
    let response = reqwest::Client::new()
        .get(format!("{origin}/api/me"))
        .bearer_auth(token)
        .send()
        .await;
    match response {
        Ok(response) => {
            let status = response.status().as_u16();
            let body = response.text().await.unwrap_or_default();
            Access::from_me(status, &body, sub, name)
        }
        Err(_) => Access::Unavailable(
            "The management app's server can't be reached. Check your connection.".into(),
        ),
    }
}
