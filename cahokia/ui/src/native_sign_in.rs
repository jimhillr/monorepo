//! What the desktop and mobile apps' sign-in share: the Auth0 tenant and
//! client, the provider settings, and the words people see. Each app keeps
//! how the browser comes back to it (a loopback port on desktop, a URL
//! scheme on mobile) in its own `src/auth.rs`. The website doesn't use this.
//!
//! Plan: `auth_sdk/docs/plans/2026-11-native-sign-in.md`.

use auth_sdk::provider::{AuthError, ProviderConfig, User};

/// The Auth0 tenant cahokia signs in with, the same one as the web app. The
/// trailing slash matters: discovery checks the issuer exactly.
pub const AUTH0_ISSUER: &str = "https://account.jimhillr.com/";

/// The public client ID of cahokia's native Auth0 application, one for the
/// desktop and mobile apps. Native sign-in phase 3
/// (`infra/issues/native-sign-in-phase-3-auth0-native-app.md`) creates the
/// application; until then a build can pass one in with
/// `CAHOKIA_NATIVE_CLIENT_ID`, and without one Login says sign-in isn't set
/// up. It is public, like the web app's, so it is not a secret.
pub const NATIVE_CLIENT_ID: Option<&str> = option_env!("CAHOKIA_NATIVE_CLIENT_ID");

/// The provider settings for `client_id`, or a config error when this build
/// has no client ID. `redirect_url` is where the browser returns to; leave it
/// empty when a loopback listener fills it in.
///
/// # Errors
///
/// [`AuthError::ConfigError`] when `client_id` is `None` or empty.
pub fn provider_config(
    client_id: Option<&str>,
    issuer: &str,
    redirect_url: &str,
) -> Result<ProviderConfig, AuthError> {
    let client_id = client_id
        .filter(|id| !id.is_empty())
        .ok_or_else(|| AuthError::ConfigError("no native client ID in this build".to_string()))?;
    Ok(ProviderConfig {
        client_id: client_id.to_string(),
        auth_url: String::new(),
        token_url: String::new(),
        redirect_url: redirect_url.to_string(),
        issuer_url: Some(issuer.to_string()),
    })
}

/// The name to show for a signed-in user: their name, else their username,
/// else their email. The `sub` (such as `auth0|64f...`) means nothing to a
/// person, so it is never shown.
#[must_use]
pub fn display_name(user: &User) -> String {
    [&user.name, &user.preferred_username, &user.email]
        .into_iter()
        .flatten()
        .map(|s| s.trim())
        .find(|s| !s.is_empty())
        .unwrap_or("you")
        .to_string()
}

/// A short message for a failed sign-in, in words a user can act on. The
/// full error goes to the log.
#[must_use]
pub fn error_message(error: &AuthError) -> String {
    match error {
        AuthError::ConfigError(_) => "Sign-in isn't set up in this build yet.",
        AuthError::SignInTimedOut(_) => "Sign-in timed out. Try again.",
        AuthError::AuthorizationDenied(_) => "Sign-in was cancelled.",
        AuthError::BrowserApiError(_) => "Couldn't open your browser to sign in.",
        AuthError::OidcDiscoveryFailed(_)
        | AuthError::HttpClientError(_)
        | AuthError::Unreachable(_) => {
            "Couldn't reach the sign-in service. Check your connection and try again."
        }
        AuthError::LoopbackError(_) => {
            "Couldn't start sign-in: another app is using the sign-in ports."
        }
        _ => "Sign-in failed. Try again.",
    }
    .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn user() -> User {
        User {
            sub: "auth0|abc123".to_string(),
            name: None,
            email: None,
            email_verified: None,
            picture: None,
            preferred_username: None,
        }
    }

    #[test]
    fn the_name_falls_back_to_username_then_email_never_the_sub() {
        let mut u = user();
        assert_eq!(display_name(&u), "you");
        u.email = Some("ada@example.com".to_string());
        assert_eq!(display_name(&u), "ada@example.com");
        u.preferred_username = Some("ada".to_string());
        assert_eq!(display_name(&u), "ada");
        u.name = Some("  ".to_string());
        assert_eq!(display_name(&u), "ada");
        u.name = Some("Ada Hill".to_string());
        assert_eq!(display_name(&u), "Ada Hill");
    }

    #[test]
    fn errors_become_short_messages() {
        let detail = || "detail-123".to_string();
        let cases = [
            (AuthError::ConfigError(detail()), "isn't set up"),
            (AuthError::SignInTimedOut(detail()), "timed out"),
            (
                AuthError::AuthorizationDenied("detail-123".into()),
                "cancelled",
            ),
            (AuthError::BrowserApiError(detail()), "open your browser"),
            (
                AuthError::OidcDiscoveryFailed(detail()),
                "Check your connection",
            ),
            (
                AuthError::HttpClientError(detail()),
                "Check your connection",
            ),
            (AuthError::Unreachable(detail()), "Check your connection"),
            (AuthError::LoopbackError(detail()), "sign-in ports"),
            (AuthError::CallbackMismatch(detail()), "Sign-in failed"),
            (AuthError::CsrfValidationFailed, "Sign-in failed"),
        ];
        for (error, expected) in cases {
            let message = error_message(&error);
            assert!(message.contains(expected), "{error:?}: {message}");
            assert!(!message.contains("detail-123"), "leaks detail: {message}");
        }
    }

    #[test]
    fn no_client_id_is_a_config_error() {
        for id in [None, Some("")] {
            assert!(matches!(
                provider_config(id, AUTH0_ISSUER, ""),
                Err(AuthError::ConfigError(_))
            ));
        }
        let config = provider_config(Some("abc"), AUTH0_ISSUER, "app://callback")
            .unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(config.client_id, "abc");
        assert_eq!(config.issuer_url.as_deref(), Some(AUTH0_ISSUER));
        assert_eq!(config.redirect_url, "app://callback");
    }

    #[test]
    fn the_issuer_is_the_web_apps_tenant_with_its_trailing_slash() {
        assert!(AUTH0_ISSUER.starts_with("https://"));
        assert!(AUTH0_ISSUER.ends_with(".jimhillr.com/"));
    }
}
