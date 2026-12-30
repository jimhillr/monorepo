//! What an OpenID provider publishes about itself: its endpoints
//! (`{issuer}/.well-known/openid-configuration`) and its signing keys.

use oauth2::{
    http::StatusCode,
    reqwest::{self, header::CONTENT_TYPE},
};
use serde::{Deserialize, de::DeserializeOwned};

use crate::id_token::{ALGORITHM, Jwk};
use crate::provider::AuthError;

/// The provider's endpoints and keys, from an answer whose issuer is ours.
#[derive(Debug)]
pub(crate) struct Provider {
    pub(crate) authorization_endpoint: String,
    pub(crate) token_endpoint: String,
    pub(crate) keys: Vec<Jwk>,
}

/// The fields of the discovery document that sign-in uses. All of them are
/// required by OpenID Connect Discovery for the code flow.
#[derive(Deserialize)]
struct Metadata {
    issuer: String,
    authorization_endpoint: String,
    token_endpoint: String,
    jwks_uri: String,
    id_token_signing_alg_values_supported: Vec<String>,
}

#[derive(Deserialize)]
struct Jwks {
    keys: Vec<serde_json::Value>,
}

/// Fetches `issuer`'s discovery document, then its signing keys.
///
/// # Errors
///
/// [`AuthError::Unreachable`] when there is no answer, and
/// [`AuthError::OidcDiscoveryFailed`] when either can't be read, or the
/// document names another issuer.
pub(crate) async fn fetch(client: &reqwest::Client, issuer: &str) -> Result<Provider, AuthError> {
    let url = format!(
        "{}/.well-known/openid-configuration",
        issuer.trim_end_matches('/')
    );
    let metadata: Metadata = get_json(client, &url, &["application/json"]).await?;
    check(&metadata, issuer)?;
    let jwks: Jwks = get_json(
        client,
        &metadata.jwks_uri,
        &["application/json", "application/jwk-set+json"],
    )
    .await?;
    Ok(Provider {
        authorization_endpoint: metadata.authorization_endpoint,
        token_endpoint: metadata.token_endpoint,
        keys: usable_keys(jwks),
    })
}

/// The issuer must be exactly the one asked for (OpenID Connect Discovery
/// section 4.3), so one provider can't answer for another.
fn check(metadata: &Metadata, issuer: &str) -> Result<(), AuthError> {
    if metadata.issuer != issuer {
        return Err(failed(format!(
            "unexpected issuer `{}` (expected `{issuer}`)",
            metadata.issuer
        )));
    }
    if !metadata
        .id_token_signing_alg_values_supported
        .iter()
        .any(|algorithm| algorithm == ALGORITHM)
    {
        return Err(failed(format!(
            "the provider doesn't sign ID tokens with {ALGORITHM}"
        )));
    }
    Ok(())
}

/// The RSA keys of a key set. A key of another type is skipped, since a
/// provider may publish some we don't use.
fn usable_keys(jwks: Jwks) -> Vec<Jwk> {
    jwks.keys
        .into_iter()
        .filter_map(|key| serde_json::from_value(key).ok())
        .collect()
}

async fn get_json<T: DeserializeOwned>(
    client: &reqwest::Client,
    url: &str,
    content_types: &[&str],
) -> Result<T, AuthError> {
    let unreachable = |e: reqwest::Error| {
        tracing::error!("OIDC discovery failed: can't fetch {url}: {e}");
        AuthError::Unreachable(e.to_string())
    };
    let response = client
        .get(url)
        .header("accept", "application/json")
        .send()
        .await
        .map_err(unreachable)?;
    if response.status() != StatusCode::OK {
        return Err(failed(format!("{url} answered {}", response.status())));
    }
    if let Some(content_type) = response.headers().get(CONTENT_TYPE) {
        let content_type = content_type.to_str().unwrap_or_default();
        if !is_one_of(content_type, content_types) {
            return Err(failed(format!("{url} answered with `{content_type}`")));
        }
    }
    let body = response.bytes().await.map_err(unreachable)?;
    serde_json::from_slice(&body).map_err(|e| failed(format!("can't read {url}: {e}")))
}

/// Whether `content_type`, without its parameters, is one of `expected`.
fn is_one_of(content_type: &str, expected: &[&str]) -> bool {
    let essence = content_type.split(';').next().unwrap_or_default().trim();
    expected.iter().any(|e| e.eq_ignore_ascii_case(essence))
}

fn failed(why: String) -> AuthError {
    tracing::error!("OIDC discovery failed: {why}");
    AuthError::OidcDiscoveryFailed(why)
}

#[cfg(test)]
mod tests {
    use super::*;

    const ISSUER: &str = "https://tenant.example/";

    fn metadata(issuer: &str, algorithms: &[&str]) -> Metadata {
        Metadata {
            issuer: issuer.to_string(),
            authorization_endpoint: String::new(),
            token_endpoint: String::new(),
            jwks_uri: String::new(),
            id_token_signing_alg_values_supported: algorithms
                .iter()
                .map(ToString::to_string)
                .collect(),
        }
    }

    #[test]
    fn only_the_exact_issuer_is_accepted() {
        assert!(check(&metadata(ISSUER, &["HS256", "RS256"]), ISSUER).is_ok());
        for other in [
            "https://tenant.example",
            "https://evil.example/",
            "http://tenant.example/",
            "",
        ] {
            assert!(
                matches!(
                    check(&metadata(other, &["RS256"]), ISSUER),
                    Err(AuthError::OidcDiscoveryFailed(_))
                ),
                "{other:?} should be refused"
            );
        }
    }

    #[test]
    fn a_provider_without_rs256_is_refused() {
        assert!(check(&metadata(ISSUER, &["HS256", "ES256"]), ISSUER).is_err());
        assert!(check(&metadata(ISSUER, &[]), ISSUER).is_err());
    }

    #[test]
    fn keys_of_other_types_are_skipped() {
        let jwks = serde_json::from_value(serde_json::json!({"keys": [
            {"kty": "EC", "kid": "ec", "crv": "P-256", "x": "AA", "y": "AA"},
            {"kty": "RSA", "kid": "rsa", "n": "AA", "e": "AQAB"},
            {"kid": "not a key"},
        ]}))
        .unwrap_or_else(|e| panic!("{e}"));
        let kids: Vec<_> = usable_keys(jwks).into_iter().map(|key| key.kid).collect();
        assert_eq!(kids, [Some("rsa".to_string())]);
    }

    #[test]
    fn content_types_ignore_case_and_parameters() {
        let json = ["application/json"];
        assert!(is_one_of("application/json", &json));
        assert!(is_one_of("Application/JSON; charset=utf-8", &json));
        assert!(!is_one_of("text/html", &json));
        assert!(!is_one_of("", &json));
    }
}
