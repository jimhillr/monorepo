use serde::{Deserialize, Serialize};
use thiserror::Error;

/// What the provider sent when it refused: its `error` code, and the
/// `error_description` beside it, for an app that knows its provider's
/// sentences. Never show the description: on a callback, anybody could have
/// written it into the address.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Refusal {
    pub code: String,
    pub description: Option<String>,
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.code)?;
        match &self.description {
            Some(description) => write!(f, ": {description}"),
            None => Ok(()),
        }
    }
}

/// A refusal with only a code.
impl From<&str> for Refusal {
    fn from(code: &str) -> Self {
        Self {
            code: code.to_string(),
            description: None,
        }
    }
}

#[derive(Error, Debug, Clone)]
pub enum AuthError {
    #[error("parse error")]
    ParseError,
    #[error("token exchange error: {0}")]
    TokenExchangeError(String),
    /// The provider answered the token request with a refusal.
    #[error("the token request was refused: {0}")]
    TokenRefused(Refusal),
    /// The provider gave no answer: there is no connection to it.
    #[error("the provider can't be reached: {0}")]
    Unreachable(String),
    #[error("browser API error: {0}")]
    BrowserApiError(String),
    #[error("missing URL parameter: {0}")]
    MissingUrlParameter(String),
    #[error("serialization error: {0}")]
    SerializationError(String),
    #[error("missing state data: {0}")]
    MissingStateData(String),
    #[error("CSRF token validation failed")]
    CsrfValidationFailed,
    #[error("OIDC discovery failed: {0}")]
    OidcDiscoveryFailed(String),
    #[error("ID token validation failed: {0}")]
    IdTokenValidationFailed(String),
    #[error("HTTP client configuration error: {0}")]
    HttpClientError(String),
    #[error("configuration error: {0}")]
    ConfigError(String),
    #[error("sign-in was refused: {0}")]
    AuthorizationDenied(Refusal),
    #[error("callback URL mismatch: {0}")]
    CallbackMismatch(String),
    #[error("loopback listener error: {0}")]
    LoopbackError(String),
    #[error("sign-in timed out: {0}")]
    SignInTimedOut(String),
    #[error("unknown error")]
    Unknown,
}

impl AuthError {
    /// A short message to show the person signing in, with no technical
    /// detail. Every app shows these words, so sign-in reads the same in
    /// every jimhillr product.
    #[must_use]
    pub fn user_message(&self) -> &'static str {
        match self {
            AuthError::ParseError
            | AuthError::SerializationError(_)
            | AuthError::LoopbackError(_) => "Unable to process sign-in",
            AuthError::TokenExchangeError(_) | AuthError::TokenRefused(_) => {
                "Sign-in failed. Please try again"
            }
            AuthError::BrowserApiError(_) => "Browser compatibility issue",
            AuthError::MissingUrlParameter(_)
            | AuthError::MissingStateData(_)
            | AuthError::CallbackMismatch(_) => "Sign-in incomplete. Please try again",
            AuthError::CsrfValidationFailed => "Security check failed. Please try again",
            AuthError::OidcDiscoveryFailed(_) => "Sign-in is unavailable right now",
            AuthError::IdTokenValidationFailed(_) => "Sign-in verification failed",
            AuthError::HttpClientError(_) | AuthError::Unreachable(_) => {
                "Network error. Please check your connection"
            }
            AuthError::ConfigError(_) => "Sign-in is not set up",
            AuthError::AuthorizationDenied(_) => "Sign-in was cancelled",
            AuthError::SignInTimedOut(_) => "Sign-in timed out. Please try again",
            AuthError::Unknown => "An unexpected error occurred",
        }
    }
}

pub trait AuthProvider {
    fn is_authenticated(&self) -> bool;
    fn is_loading(&self) -> bool;
    fn error(&self) -> Option<AuthError>;
    fn login(&self) -> Result<(), AuthError>;
    fn logout(&self) -> Result<(), AuthError>;
    fn user(&self) -> Option<User>;
    fn access_token(&self) -> Option<AccessToken>;
}

#[derive(Debug)]
pub struct ProviderConfig {
    pub client_id: String,
    pub auth_url: String,
    pub token_url: String,
    pub redirect_url: String,
    /// Optional issuer URL for OIDC discovery.
    /// When provided, the provider can use OIDC discovery to automatically
    /// fetch endpoints from {issuer_url}/.well-known/openid-configuration
    /// This is preferred over explicit endpoint URLs for OIDC providers like Auth0.
    pub issuer_url: Option<String>,
}

/// Internal wrapper for CSRF token that doesn't expose oauth2 types
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CsrfTokenWrapper(pub(crate) String);

impl CsrfTokenWrapper {
    #[allow(dead_code)]
    pub(crate) fn new(value: String) -> Self {
        CsrfTokenWrapper(value)
    }
}

/// Internal wrapper for PKCE code verifier that doesn't expose oauth2 types
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PkceVerifierWrapper(pub(crate) String);

impl PkceVerifierWrapper {
    #[allow(dead_code)]
    pub(crate) fn new(value: String) -> Self {
        PkceVerifierWrapper(value)
    }
}

/// Internal wrapper for nonce that doesn't expose how it is made
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NonceWrapper(pub(crate) String);

impl NonceWrapper {
    #[allow(dead_code)]
    pub(crate) fn new(value: String) -> Self {
        NonceWrapper(value)
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AppState {
    pub return_to: Option<String>,
    pub csrf_token: Option<CsrfTokenWrapper>,
    pub pkce_verifier: Option<PkceVerifierWrapper>,
    pub nonce: Option<NonceWrapper>,
}

/// User information extracted from OIDC ID token claims.
///
/// This struct contains standard OIDC claims that are commonly available
/// from identity providers. Fields are optional as not all providers
/// return all claims.
#[derive(Debug, Clone, PartialEq)]
pub struct User {
    /// Subject identifier - unique identifier for the user (required)
    pub sub: String,
    /// Full name of the user
    pub name: Option<String>,
    /// Email address of the user
    pub email: Option<String>,
    /// Whether the email address has been verified
    pub email_verified: Option<bool>,
    /// URL of the user's profile picture
    pub picture: Option<String>,
    /// Preferred username (may be different from email)
    pub preferred_username: Option<String>,
}

pub struct CsrfTokenState(
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))] pub(crate) String,
);

impl CsrfTokenState {
    pub fn new(state: String) -> CsrfTokenState {
        CsrfTokenState(state)
    }
}

#[derive(Clone)]
pub struct AccessToken(String);

impl AccessToken {
    pub fn new(value: String) -> AccessToken {
        AccessToken(value)
    }

    /// Returns the secret access token string.
    pub fn secret(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn user_messages_hide_technical_detail() {
        let detail = "invalid_grant: code abc123 at https://tenant.us.auth0.com/oauth/token";
        for error in [
            AuthError::TokenExchangeError(detail.into()),
            AuthError::TokenRefused(detail.into()),
            AuthError::Unreachable(detail.into()),
            AuthError::OidcDiscoveryFailed(detail.into()),
            AuthError::IdTokenValidationFailed(detail.into()),
            AuthError::HttpClientError(detail.into()),
            AuthError::ConfigError(detail.into()),
        ] {
            let message = error.user_message();
            assert!(message.len() < 60, "{message:?} is too long");
            assert!(!message.contains("abc123") && !message.contains("http"));
            assert!(!message.to_lowercase().contains("oidc"));
        }
        assert_eq!(
            AuthError::AuthorizationDenied(detail.into()).user_message(),
            "Sign-in was cancelled"
        );
    }

    #[test]
    fn test_auth_error_parse_error() {
        let error = AuthError::ParseError;
        assert_eq!(error.to_string(), "parse error");
    }

    #[test]
    fn test_auth_error_token_exchange_error_preserves_message() {
        let error_msg = "invalid_grant: The provided authorization code is invalid";
        let error = AuthError::TokenExchangeError(error_msg.to_string());
        assert_eq!(
            error.to_string(),
            format!("token exchange error: {}", error_msg)
        );
    }

    #[test]
    fn test_auth_error_unknown() {
        let error = AuthError::Unknown;
        assert_eq!(error.to_string(), "unknown error");
    }

    #[test]
    fn test_auth_error_can_be_cloned() {
        let error = AuthError::TokenExchangeError("test error".to_string());
        let cloned = error.clone();
        assert_eq!(error.to_string(), cloned.to_string());
    }

    #[test]
    fn test_auth_error_browser_api_error() {
        let error = AuthError::BrowserApiError("window not available".to_string());
        assert_eq!(error.to_string(), "browser API error: window not available");
    }

    #[test]
    fn test_auth_error_missing_url_parameter() {
        let error = AuthError::MissingUrlParameter("code".to_string());
        assert_eq!(error.to_string(), "missing URL parameter: code");
    }

    #[test]
    fn test_auth_error_serialization_error() {
        let error = AuthError::SerializationError("JSON parse failed".to_string());
        assert_eq!(error.to_string(), "serialization error: JSON parse failed");
    }

    #[test]
    fn test_auth_error_missing_state_data() {
        let error = AuthError::MissingStateData("csrf_token".to_string());
        assert_eq!(error.to_string(), "missing state data: csrf_token");
    }

    #[test]
    fn test_auth_error_csrf_validation_failed() {
        let error = AuthError::CsrfValidationFailed;
        assert_eq!(error.to_string(), "CSRF token validation failed");
    }

    #[test]
    fn test_auth_error_oidc_discovery_failed() {
        let error = AuthError::OidcDiscoveryFailed("network timeout".to_string());
        assert_eq!(error.to_string(), "OIDC discovery failed: network timeout");
    }

    #[test]
    fn test_auth_error_id_token_validation_failed() {
        let error = AuthError::IdTokenValidationFailed("signature invalid".to_string());
        assert_eq!(
            error.to_string(),
            "ID token validation failed: signature invalid"
        );
    }

    #[test]
    fn test_auth_error_http_client_error() {
        let error = AuthError::HttpClientError("failed to configure redirect policy".to_string());
        assert_eq!(
            error.to_string(),
            "HTTP client configuration error: failed to configure redirect policy"
        );
    }

    #[test]
    fn test_auth_error_authorization_denied_shows_the_reason() {
        let error = AuthError::AuthorizationDenied("access_denied".into());
        assert_eq!(error.to_string(), "sign-in was refused: access_denied");
    }

    #[test]
    fn test_auth_error_callback_mismatch() {
        let error = AuthError::CallbackMismatch("expected x".to_string());
        assert_eq!(error.to_string(), "callback URL mismatch: expected x");
    }

    #[test]
    fn test_all_auth_errors_are_cloneable() {
        let errors = vec![
            AuthError::ParseError,
            AuthError::TokenExchangeError("test".to_string()),
            AuthError::BrowserApiError("test".to_string()),
            AuthError::MissingUrlParameter("test".to_string()),
            AuthError::SerializationError("test".to_string()),
            AuthError::MissingStateData("test".to_string()),
            AuthError::CsrfValidationFailed,
            AuthError::OidcDiscoveryFailed("test".to_string()),
            AuthError::IdTokenValidationFailed("test".to_string()),
            AuthError::HttpClientError("test".to_string()),
            AuthError::AuthorizationDenied("test".into()),
            AuthError::CallbackMismatch("test".to_string()),
            AuthError::LoopbackError("test".to_string()),
            AuthError::SignInTimedOut("test".to_string()),
            AuthError::Unknown,
        ];
        for error in errors {
            let cloned = error.clone();
            assert_eq!(error.to_string(), cloned.to_string());
        }
    }

    #[test]
    fn test_app_state_serialization() {
        let app_state = AppState {
            return_to: Some("https://example.com".to_string()),
            csrf_token: None,
            pkce_verifier: None,
            nonce: None,
        };
        let serialized = serde_json::to_string(&app_state).unwrap();
        let deserialized: AppState = serde_json::from_str(&serialized).unwrap();
        assert_eq!(app_state.return_to, deserialized.return_to);
    }

    #[test]
    fn test_app_state_serialization_with_nonce() {
        let app_state = AppState {
            return_to: Some("https://example.com".to_string()),
            csrf_token: Some(CsrfTokenWrapper::new("csrf_value".to_string())),
            pkce_verifier: Some(PkceVerifierWrapper::new("pkce_value".to_string())),
            nonce: Some(NonceWrapper::new("nonce_value".to_string())),
        };
        let serialized = serde_json::to_string(&app_state).unwrap();
        let deserialized: AppState = serde_json::from_str(&serialized).unwrap();
        assert_eq!(app_state.return_to, deserialized.return_to);
        assert_eq!(
            app_state.csrf_token.unwrap().0,
            deserialized.csrf_token.unwrap().0
        );
        assert_eq!(
            app_state.pkce_verifier.unwrap().0,
            deserialized.pkce_verifier.unwrap().0
        );
        assert_eq!(app_state.nonce.unwrap().0, deserialized.nonce.unwrap().0);
    }

    #[test]
    fn test_nonce_wrapper_new() {
        let nonce = NonceWrapper::new("test_nonce_value".to_string());
        assert_eq!(nonce.0, "test_nonce_value");
    }

    #[test]
    fn test_nonce_wrapper_can_be_cloned() {
        let nonce = NonceWrapper::new("test_nonce".to_string());
        let cloned = nonce.clone();
        assert_eq!(nonce.0, cloned.0);
    }

    #[test]
    fn test_nonce_wrapper_debug() {
        let nonce = NonceWrapper::new("test_nonce".to_string());
        let debug_str = format!("{:?}", nonce);
        assert!(debug_str.contains("test_nonce"));
    }

    #[test]
    fn test_nonce_wrapper_serialization() {
        let nonce = NonceWrapper::new("test_nonce_value".to_string());
        let serialized = serde_json::to_string(&nonce).unwrap();
        assert!(serialized.contains("test_nonce_value"));
        let deserialized: NonceWrapper = serde_json::from_str(&serialized).unwrap();
        assert_eq!(nonce.0, deserialized.0);
    }

    #[test]
    fn test_csrf_token_state_new() {
        let state = CsrfTokenState::new("test_state_value".to_string());
        assert_eq!(state.0, "test_state_value");
    }

    #[test]
    fn test_access_token_secret() {
        let token = AccessToken::new("secret_token_value".to_string());
        assert_eq!(token.secret(), "secret_token_value");
    }

    #[test]
    fn test_access_token_can_be_cloned() {
        let token = AccessToken::new("test_token".to_string());
        let cloned = token.clone();
        assert_eq!(token.secret(), cloned.secret());
    }

    #[test]
    fn test_provider_config_with_oauth2_endpoints() {
        // Test backward compatibility: creating config with explicit OAuth2 endpoints
        let config = ProviderConfig {
            client_id: "test_client_id".to_string(),
            auth_url: "https://example.com/authorize".to_string(),
            token_url: "https://example.com/token".to_string(),
            redirect_url: "https://example.com/callback".to_string(),
            issuer_url: None,
        };
        assert_eq!(config.client_id, "test_client_id");
        assert_eq!(config.auth_url, "https://example.com/authorize");
        assert_eq!(config.token_url, "https://example.com/token");
        assert_eq!(config.redirect_url, "https://example.com/callback");
        assert!(config.issuer_url.is_none());
    }

    #[test]
    fn test_provider_config_with_issuer_url() {
        // Test new OIDC discovery: creating config with issuer URL
        let config = ProviderConfig {
            client_id: "test_client_id".to_string(),
            auth_url: "https://example.com/authorize".to_string(),
            token_url: "https://example.com/token".to_string(),
            redirect_url: "https://example.com/callback".to_string(),
            issuer_url: Some("https://example.com".to_string()),
        };
        assert_eq!(config.client_id, "test_client_id");
        assert_eq!(config.issuer_url, Some("https://example.com".to_string()));
    }

    #[test]
    fn test_provider_config_debug() {
        // Verify ProviderConfig implements Debug
        let config = ProviderConfig {
            client_id: "test_client_id".to_string(),
            auth_url: "https://example.com/authorize".to_string(),
            token_url: "https://example.com/token".to_string(),
            redirect_url: "https://example.com/callback".to_string(),
            issuer_url: Some("https://example.com".to_string()),
        };
        let debug_str = format!("{:?}", config);
        assert!(debug_str.contains("test_client_id"));
        assert!(debug_str.contains("https://example.com"));
    }

    #[test]
    fn test_user_with_all_fields() {
        let user = User {
            sub: "user123".to_string(),
            name: Some("John Doe".to_string()),
            email: Some("john@example.com".to_string()),
            email_verified: Some(true),
            picture: Some("https://example.com/photo.jpg".to_string()),
            preferred_username: Some("johndoe".to_string()),
        };
        assert_eq!(user.sub, "user123");
        assert_eq!(user.name, Some("John Doe".to_string()));
        assert_eq!(user.email, Some("john@example.com".to_string()));
        assert_eq!(user.email_verified, Some(true));
        assert_eq!(
            user.picture,
            Some("https://example.com/photo.jpg".to_string())
        );
        assert_eq!(user.preferred_username, Some("johndoe".to_string()));
    }

    #[test]
    fn test_user_with_minimal_fields() {
        // Only sub is required
        let user = User {
            sub: "user456".to_string(),
            name: None,
            email: None,
            email_verified: None,
            picture: None,
            preferred_username: None,
        };
        assert_eq!(user.sub, "user456");
        assert!(user.name.is_none());
        assert!(user.email.is_none());
        assert!(user.email_verified.is_none());
        assert!(user.picture.is_none());
        assert!(user.preferred_username.is_none());
    }

    #[test]
    fn test_user_can_be_cloned() {
        let user = User {
            sub: "user789".to_string(),
            name: Some("Jane Doe".to_string()),
            email: Some("jane@example.com".to_string()),
            email_verified: Some(false),
            picture: None,
            preferred_username: None,
        };
        let cloned = user.clone();
        assert_eq!(user, cloned);
    }

    #[test]
    fn test_user_debug_format() {
        let user = User {
            sub: "user101".to_string(),
            name: Some("Test User".to_string()),
            email: Some("test@example.com".to_string()),
            email_verified: Some(true),
            picture: None,
            preferred_username: Some("testuser".to_string()),
        };
        let debug_str = format!("{:?}", user);
        assert!(debug_str.contains("user101"));
        assert!(debug_str.contains("Test User"));
        assert!(debug_str.contains("test@example.com"));
    }
}
