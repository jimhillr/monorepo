//! The OIDC authorization code flow, shared by every platform.
//!
//! Nothing here touches a browser or an OS API, so it builds and is tested
//! natively. `web` and `native` only add how the authorize URL is opened and
//! how the callback comes back: the browser's address bar and session
//! storage for `web`, a loopback listener or a custom URL scheme for
//! `native`.
//!
//! Security checks live here once, so no platform can skip one:
//! PKCE, the `state` (CSRF) check, a required ID token whose signature,
//! issuer, audience, expiry and nonce `id_token` checks, and (off wasm32) an
//! HTTP client that never follows redirects.

use std::time::Duration;

use oauth2::{
    AuthUrl, AuthorizationCode, Client, ClientId, CsrfToken, EndpointNotSet, EndpointSet,
    ExtraTokenFields, PkceCodeChallenge, PkceCodeVerifier, RedirectUrl, RequestTokenError, Scope,
    StandardRevocableToken, StandardTokenResponse, TokenResponse, TokenUrl,
    basic::{
        BasicErrorResponse, BasicRevocationErrorResponse, BasicTokenIntrospectionResponse,
        BasicTokenType,
    },
    reqwest,
    url::Url,
};
use serde::{Deserialize, Serialize};

use crate::discovery;
use crate::id_token::{self, Expected, Jwk};
use crate::provider::{AccessToken, AuthError, ProviderConfig, Refusal, User};

/// What OpenID Connect adds to an OAuth 2.0 token response.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct IdTokenField {
    id_token: Option<String>,
}

impl ExtraTokenFields for IdTokenField {}

// The type parameters after the token types say which endpoints are set:
// the authorize and token URLs, and no device, introspection or revocation
// URL.
type CodeFlowClient = Client<
    BasicErrorResponse,
    StandardTokenResponse<IdTokenField, BasicTokenType>,
    BasicTokenIntrospectionResponse,
    StandardRevocableToken,
    BasicRevocationErrorResponse,
    EndpointSet,
    EndpointNotSet,
    EndpointNotSet,
    EndpointNotSet,
    EndpointSet,
>;

/// A public client of one provider, and what its ID tokens are checked
/// against.
#[derive(Clone)]
pub(crate) struct OidcClient {
    code_flow: CodeFlowClient,
    issuer: String,
    client_id: String,
    keys: Vec<Jwk>,
}

impl OidcClient {
    /// The origin of the provider's sign-in page, the only one a silent
    /// answer is taken from.
    #[cfg(any(target_arch = "wasm32", test))]
    pub(crate) fn sign_in_origin(&self) -> String {
        self.code_flow
            .auth_uri()
            .url()
            .origin()
            .ascii_serialization()
    }
}

/// The scopes a sign-in asks for unless its [`Ask`] says otherwise. `openid` is what makes it OIDC and
/// returns an ID token; `profile` and `email` fill [`User`].
pub(crate) const SCOPES: [&str; 6] = [
    "openid",
    "profile",
    "email",
    "read",
    "write",
    "offline_access",
];

/// What a sign-in asks the provider for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ask {
    /// The scopes. Without `openid` there is no ID token, and the sign-in
    /// fails.
    pub scopes: Vec<String>,
    /// The API the access token is for (Auth0's `audience` parameter): then
    /// it is a signed JWT that API's server can verify, carrying the
    /// permissions the user holds there.
    pub audience: Option<String>,
    /// Somebody who signed in longer ago than this signs in again, and the
    /// ID token says when they did.
    pub max_age: Option<Duration>,
    /// Ask for the password or passkey again, whoever the browser is signed
    /// in as (`prompt=login`).
    pub sign_in_again: bool,
    /// Answer without showing the person anything, to the page that holds
    /// the frame this is asked in (`prompt=none`, `web::silent`).
    pub silent: bool,
}

impl Ask {
    /// Who is already signed in, if anyone. Without `offline_access`, so a
    /// page load leaves no refresh token behind at the provider.
    #[cfg(any(target_arch = "wasm32", test))]
    pub(crate) fn silent(audience: Option<&str>) -> Self {
        Self {
            scopes: ["openid", "profile", "email"].map(str::to_string).to_vec(),
            audience: audience.map(str::to_string),
            silent: true,
            ..Self::default()
        }
    }
}

impl Default for Ask {
    fn default() -> Self {
        Self {
            scopes: SCOPES.map(str::to_string).to_vec(),
            audience: None,
            max_age: None,
            sign_in_again: false,
            silent: false,
        }
    }
}

/// The secrets one sign-in attempt needs to finish: the `state` sent to the
/// provider, the PKCE verifier and the nonce.
///
/// Keep it in memory (or, on the web, session storage) between starting a
/// sign-in and its callback, and use it once.
pub struct PendingLogin {
    pub(crate) csrf_token: String,
    pub(crate) pkce_verifier: String,
    pub(crate) nonce: String,
}

impl std::fmt::Debug for PendingLogin {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("PendingLogin { .. }")
    }
}

/// A finished sign-in: the access token and who signed in.
#[derive(Clone)]
#[non_exhaustive]
pub struct SignedIn {
    pub access_token: AccessToken,
    /// The validated ID token as it came, for an API that has to check when
    /// the person signed in (decision 0008). Keep it in memory only.
    pub id_token: String,
    pub user: User,
}

impl std::fmt::Debug for SignedIn {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SignedIn")
            .field("user", &self.user)
            .finish_non_exhaustive()
    }
}

/// The HTTP client for discovery and the token exchange.
///
/// Off wasm32 it never follows redirects: RFC 6749 says token endpoints must
/// not redirect, and following one would let a hostile server point the
/// client at internal addresses (SSRF). On wasm32 reqwest uses the browser's
/// fetch, which has no redirect policy to set.
#[cfg_attr(
    target_arch = "wasm32",
    allow(
        clippy::unnecessary_wraps,
        reason = "only the native client can fail to build"
    )
)]
pub(crate) fn http_client() -> Result<reqwest::Client, AuthError> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        reqwest::ClientBuilder::new()
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .map_err(|e| {
                AuthError::HttpClientError(format!("failed to configure HTTP client: {e}"))
            })
    }
    #[cfg(target_arch = "wasm32")]
    {
        Ok(reqwest::Client::new())
    }
}

/// Fetch `{issuer_url}/.well-known/openid-configuration` and build a client
/// for `config`'s public client ID and redirect URI.
pub(crate) async fn discover(config: &ProviderConfig) -> Result<OidcClient, AuthError> {
    let issuer_url = config.issuer_url.clone().ok_or_else(|| {
        tracing::error!("issuer_url is required for OIDC discovery");
        AuthError::ConfigError("issuer_url is required".to_string())
    })?;
    tracing::info!("Using OIDC discovery with issuer: {issuer_url}");
    let parse_error = |_| AuthError::ParseError;
    Url::parse(&issuer_url).map_err(parse_error)?;
    let redirect_url = RedirectUrl::new(config.redirect_url.clone()).map_err(parse_error)?;

    let provider = discovery::fetch(&http_client()?, &issuer_url).await?;
    let bad_endpoint = |e| AuthError::OidcDiscoveryFailed(format!("bad endpoint: {e}"));
    let auth_url = AuthUrl::new(provider.authorization_endpoint).map_err(bad_endpoint)?;
    let token_url = TokenUrl::new(provider.token_endpoint).map_err(bad_endpoint)?;

    // No client secret: these are public clients, protected by PKCE.
    let code_flow = Client::new(ClientId::new(config.client_id.clone()))
        .set_auth_uri(auth_url)
        .set_token_uri(token_url)
        .set_redirect_uri(redirect_url);
    Ok(OidcClient {
        code_flow,
        issuer: issuer_url,
        client_id: config.client_id.clone(),
        keys: provider.keys,
    })
}

/// Start a sign-in: the URL to send the user to, and what finishing it needs.
pub(crate) fn begin(client: &OidcClient, ask: &Ask) -> (Url, PendingLogin) {
    let (pkce_challenge, pkce_verifier) = PkceCodeChallenge::new_random_sha256();
    // As random as the `state`: 128 bits, fresh for each sign-in.
    let nonce = CsrfToken::new_random().into_secret();
    let mut request = client
        .code_flow
        .authorize_url(CsrfToken::new_random)
        .add_extra_param("nonce", nonce.clone());
    for scope in &ask.scopes {
        request = request.add_scope(Scope::new(scope.clone()));
    }
    if let Some(audience) = &ask.audience {
        request = request.add_extra_param("audience", audience.clone());
    }
    if let Some(max_age) = ask.max_age {
        request = request.add_extra_param("max_age", max_age.as_secs().to_string());
    }
    if ask.sign_in_again {
        request = request.add_extra_param("prompt", "login");
    }
    if ask.silent {
        request = request
            .add_extra_param("prompt", "none")
            .add_extra_param("response_mode", "web_message");
    }
    let (url, csrf_token) = request.set_pkce_challenge(pkce_challenge).url();
    (
        url,
        PendingLogin {
            csrf_token: csrf_token.secret().clone(),
            pkce_verifier: pkce_verifier.secret().clone(),
            nonce,
        },
    )
}

/// Finish a sign-in: check `state`, exchange the code with the PKCE verifier,
/// and validate the ID token against the nonce.
pub(crate) async fn finish(
    client: &OidcClient,
    code: &str,
    state: &str,
    pending: PendingLogin,
) -> Result<SignedIn, AuthError> {
    check_state(&pending.csrf_token, state)?;

    let token_response = client
        .code_flow
        .exchange_code(AuthorizationCode::new(code.to_string()))
        .set_pkce_verifier(PkceCodeVerifier::new(pending.pkce_verifier))
        .request_async(&http_client()?)
        .await
        .map_err(|e| {
            tracing::error!("Token exchange failed: {e}");
            match e {
                RequestTokenError::ServerResponse(refusal) => AuthError::TokenRefused(Refusal {
                    code: refusal.error().to_string(),
                    description: refusal.error_description().cloned(),
                }),
                RequestTokenError::Request(e) => AuthError::Unreachable(e.to_string()),
                e => AuthError::TokenExchangeError(e.to_string()),
            }
        })?;

    let id_token = require_id_token(token_response.extra_fields().id_token.clone())?;
    let expected = Expected {
        issuer: &client.issuer,
        client_id: &client.client_id,
        nonce: &pending.nonce,
        now: now()?,
    };
    let user = id_token::verify(&id_token, &client.keys, &expected).map_err(|refusal| {
        tracing::error!("ID token validation failed: {refusal}");
        AuthError::IdTokenValidationFailed(refusal.to_string())
    })?;
    tracing::info!("Sign-in finished: ID token validated");

    Ok(SignedIn {
        access_token: AccessToken::new(token_response.access_token().secret().clone()),
        id_token,
        user,
    })
}

/// The time since the Unix epoch, by the device's clock.
fn now() -> Result<Duration, AuthError> {
    #[cfg(not(target_arch = "wasm32"))]
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .ok();
    #[cfg(target_arch = "wasm32")]
    let now = Duration::try_from_secs_f64(js_sys::Date::now() / 1000.0).ok();
    now.ok_or_else(|| {
        AuthError::IdTokenValidationFailed("the device's clock is before 1970".to_string())
    })
}

/// The `state` the provider sent back must be the one we sent.
pub(crate) fn check_state(expected: &str, returned: &str) -> Result<(), AuthError> {
    if expected.is_empty() || expected != returned {
        tracing::warn!("CSRF token validation failed - potential CSRF attack detected");
        return Err(AuthError::CsrfValidationFailed);
    }
    Ok(())
}

/// An OIDC token response must carry an ID token, since we always
/// ask for `openid`. A missing one means a misbehaving or spoofed token
/// endpoint, and signing in without it would skip the nonce check.
pub(crate) fn require_id_token<T>(id_token: Option<T>) -> Result<T, AuthError> {
    id_token.ok_or_else(|| {
        tracing::error!("No ID token in the token response");
        AuthError::IdTokenValidationFailed("no ID token in the token response".to_string())
    })
}

/// Whether two addresses have the same scheme, host, port and path.
pub(crate) fn same_place(a: &Url, b: &Url) -> bool {
    a.scheme() == b.scheme()
        && a.host_str() == b.host_str()
        && a.port_or_known_default() == b.port_or_known_default()
        && a.path() == b.path()
}

/// The `code` and `state` of an authorization callback URL.
///
/// `redirect_url` is the redirect URI the sign-in was started with. The
/// callback must have the same scheme, host, port and path, so a URL meant
/// for another app or page is never treated as ours. An `error` parameter
/// (the user cancelled, or the provider refused) is returned as
/// [`AuthError::AuthorizationDenied`].
///
/// # Errors
///
/// [`AuthError::ParseError`] for a URL that doesn't parse,
/// [`AuthError::CallbackMismatch`] for a callback to another place,
/// [`AuthError::AuthorizationDenied`] for an `error` response, and
/// [`AuthError::MissingUrlParameter`] when `code` or `state` is missing.
pub fn parse_callback(
    redirect_url: &str,
    callback_url: &str,
) -> Result<(String, String), AuthError> {
    let expected = Url::parse(redirect_url).map_err(|_| AuthError::ParseError)?;
    let callback = Url::parse(callback_url).map_err(|_| AuthError::ParseError)?;
    if !same_place(&expected, &callback) {
        return Err(AuthError::CallbackMismatch(format!(
            "expected a callback to {}",
            expected.as_str().trim_end_matches('?')
        )));
    }

    let mut code = None;
    let mut state = None;
    let mut error = None;
    let mut error_description = None;
    for (name, value) in callback.query_pairs() {
        match name.as_ref() {
            "code" => code = Some(value.into_owned()),
            "state" => state = Some(value.into_owned()),
            "error" => error = Some(value.into_owned()),
            "error_description" => error_description = Some(value.into_owned()),
            _ => {}
        }
    }
    if let Some(error) = error {
        return Err(AuthError::AuthorizationDenied(Refusal {
            code: error,
            description: error_description,
        }));
    }
    Ok((
        code.ok_or_else(|| AuthError::MissingUrlParameter("code".to_string()))?,
        state.ok_or_else(|| AuthError::MissingUrlParameter("state".to_string()))?,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    const REDIRECT: &str = "http://127.0.0.1:53682/callback";

    fn client() -> OidcClient {
        let url = |path: &str| format!("https://account.example{path}");
        OidcClient {
            code_flow: Client::new(ClientId::new("app".to_string()))
                .set_auth_uri(AuthUrl::new(url("/authorize")).unwrap_or_else(|e| panic!("{e}")))
                .set_token_uri(TokenUrl::new(url("/token")).unwrap_or_else(|e| panic!("{e}")))
                .set_redirect_uri(
                    RedirectUrl::new(REDIRECT.to_string()).unwrap_or_else(|e| panic!("{e}")),
                ),
            issuer: url("/"),
            client_id: "app".to_string(),
            keys: Vec::new(),
        }
    }

    fn asked(ask: &Ask, name: &str) -> Option<String> {
        let (url, _) = begin(&client(), ask);
        url.query_pairs()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.into_owned())
    }

    #[test]
    fn a_silent_ask_shows_no_page_and_leaves_no_refresh_token() {
        let silent = Ask::silent(Some("https://api.example/"));
        for (name, value) in [
            ("prompt", "none"),
            ("response_mode", "web_message"),
            ("scope", "openid profile email"),
            ("audience", "https://api.example/"),
            ("code_challenge_method", "S256"),
        ] {
            assert_eq!(asked(&silent, name).as_deref(), Some(value), "{name}");
        }
        for name in ["state", "nonce", "code_challenge"] {
            assert!(
                asked(&silent, name).is_some_and(|v| !v.is_empty()),
                "{name}"
            );
        }
        assert_eq!(asked(&Ask::default(), "prompt"), None);
        assert_eq!(asked(&Ask::default(), "response_mode"), None);
    }

    #[test]
    fn a_silent_answer_is_taken_only_from_the_sign_in_page() {
        assert_eq!(client().sign_in_origin(), "https://account.example");
    }

    #[test]
    fn state_must_match() {
        assert!(check_state("abc", "abc").is_ok());
        assert!(matches!(
            check_state("abc", "abd"),
            Err(AuthError::CsrfValidationFailed)
        ));
    }

    #[test]
    fn an_empty_expected_state_never_matches() {
        assert!(matches!(
            check_state("", ""),
            Err(AuthError::CsrfValidationFailed)
        ));
    }

    #[test]
    fn a_missing_id_token_is_an_error() {
        let result = require_id_token::<()>(None);
        assert!(matches!(
            result,
            Err(AuthError::IdTokenValidationFailed(ref m)) if m == "no ID token in the token response"
        ));
        assert_eq!(require_id_token(Some(7)).ok(), Some(7));
    }

    #[test]
    fn callback_gives_code_and_state() {
        let parsed = parse_callback(REDIRECT, &format!("{REDIRECT}?code=c%2F1&state=s1"));
        assert_eq!(parsed.ok(), Some(("c/1".to_string(), "s1".to_string())));
    }

    #[test]
    fn callback_error_is_authorization_denied() {
        let result = parse_callback(
            REDIRECT,
            &format!("{REDIRECT}?error=access_denied&error_description=User%20cancelled&state=s"),
        );
        assert!(matches!(
            result,
            Err(AuthError::AuthorizationDenied(ref m)) if m.to_string() == "access_denied: User cancelled"
        ));
    }

    #[test]
    fn callback_without_code_or_state_is_rejected() {
        assert!(matches!(
            parse_callback(REDIRECT, &format!("{REDIRECT}?state=s")),
            Err(AuthError::MissingUrlParameter(ref p)) if p == "code"
        ));
        assert!(matches!(
            parse_callback(REDIRECT, &format!("{REDIRECT}?code=c")),
            Err(AuthError::MissingUrlParameter(ref p)) if p == "state"
        ));
    }

    #[test]
    fn callback_to_another_place_is_rejected() {
        for other in [
            "http://127.0.0.1:53683/callback?code=c&state=s",
            "http://localhost:53682/callback?code=c&state=s",
            "https://127.0.0.1:53682/callback?code=c&state=s",
            "http://127.0.0.1:53682/other?code=c&state=s",
            "com.example.app://callback?code=c&state=s",
        ] {
            assert!(
                matches!(
                    parse_callback(REDIRECT, other),
                    Err(AuthError::CallbackMismatch(_))
                ),
                "{other} should be rejected"
            );
        }
    }

    #[test]
    fn custom_scheme_callbacks_work() {
        let redirect = "com.jimhillr.cahokia://auth/callback";
        let parsed = parse_callback(redirect, &format!("{redirect}?code=c&state=s"));
        assert_eq!(parsed.ok(), Some(("c".to_string(), "s".to_string())));
    }

    #[test]
    fn unparsable_urls_are_parse_errors() {
        assert!(matches!(
            parse_callback("not a url", REDIRECT),
            Err(AuthError::ParseError)
        ));
        assert!(matches!(
            parse_callback(REDIRECT, "not a url"),
            Err(AuthError::ParseError)
        ));
    }

    #[test]
    fn pending_login_debug_hides_its_secrets() {
        let pending = PendingLogin {
            csrf_token: "csrf-secret".to_string(),
            pkce_verifier: "pkce-secret".to_string(),
            nonce: "nonce-secret".to_string(),
        };
        let shown = format!("{pending:?}");
        assert!(!shown.contains("secret"), "{shown}");
    }
}
