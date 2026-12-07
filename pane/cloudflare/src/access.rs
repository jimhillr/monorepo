//! Cloudflare Access JWT parsing and claim validation (`Cf-Access-Jwt-Assertion`).
//! Kept free of the Workers runtime so `cargo test` checks it natively; RS256
//! signature verification against the team's JWKS runs via WebCrypto in `lib.rs`.

use std::fmt;

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use serde::Deserialize;

/// Header Cloudflare Access attaches to authenticated requests.
pub const ASSERTION_HEADER: &str = "Cf-Access-Jwt-Assertion";

/// Failure returned by fail-closed Access verification, paired with its HTTP status.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccessError {
    pub status: u16,
    pub message: String,
}

impl AccessError {
    #[must_use]
    pub fn not_configured(message: impl Into<String>) -> Self {
        Self {
            status: 503,
            message: message.into(),
        }
    }

    #[must_use]
    pub fn unauthorized(message: impl Into<String>) -> Self {
        Self {
            status: 401,
            message: message.into(),
        }
    }

    #[must_use]
    pub fn forbidden(message: impl Into<String>) -> Self {
        Self {
            status: 403,
            message: message.into(),
        }
    }

    #[must_use]
    pub fn bad_gateway(message: impl Into<String>) -> Self {
        Self {
            status: 502,
            message: message.into(),
        }
    }
}

impl fmt::Display for AccessError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} ({})", self.message, self.status)
    }
}

impl std::error::Error for AccessError {}

/// Verified claims extracted from a Cloudflare Access JWT payload.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccessClaims {
    pub aud: Vec<String>,
    pub iss: String,
    pub exp: u64,
    pub nbf: Option<u64>,
    pub email: Option<String>,
    pub sub: String,
    /// A service token's client ID (Access sets it instead of an email).
    pub common_name: Option<String>,
}

/// Decoded pieces of a Cloudflare Access JWT ready for RS256 verification.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedJwt {
    pub kid: String,
    pub signing_input: String,
    pub signature: Vec<u8>,
    pub claims: AccessClaims,
}

/// Configuration required to accept a Cloudflare Access JWT.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccessPolicy {
    pub team: String,
    pub aud: String,
    pub allowed_emails: Vec<String>,
    /// Service token client IDs allowed in (`ACCESS_ALLOWED_SERVICES`). With
    /// none, no service token gets past this check, whatever Access allowed.
    pub allowed_services: Vec<String>,
}

impl AccessPolicy {
    /// Build an `AccessPolicy` from Worker environment variables (`ACCESS_TEAM`,
    /// `ACCESS_AUD`, and optional comma-separated `ACCESS_ALLOWED_EMAILS`).
    /// Fails closed (`503`) if `ACCESS_TEAM` or `ACCESS_AUD` is missing, empty,
    /// or malformed.
    ///
    /// # Errors
    ///
    /// Returns a `503` [`AccessError`] when required configuration is absent or
    /// `ACCESS_TEAM` is not a valid Cloudflare Zero Trust team subdomain label.
    pub fn from_vars(
        team: Option<&str>,
        aud: Option<&str>,
        allowed_emails: Option<&str>,
    ) -> Result<Self, AccessError> {
        let team = team.map(str::trim).unwrap_or_default();
        let aud = aud.map(str::trim).unwrap_or_default();
        if team.is_empty() || aud.is_empty() {
            return Err(AccessError::not_configured(
                "Cloudflare Access is not configured (set ACCESS_TEAM and ACCESS_AUD)",
            ));
        }
        if !is_valid_team_name(team) {
            return Err(AccessError::not_configured(
                "Cloudflare Access team name is invalid",
            ));
        }
        Ok(Self {
            team: team.to_string(),
            aud: aud.to_string(),
            allowed_emails: parse_allowed_emails(allowed_emails),
            allowed_services: Vec::new(),
        })
    }
}

impl AccessPolicy {
    /// Allow these service tokens (comma-separated client IDs).
    #[must_use]
    pub fn with_services(mut self, raw: Option<&str>) -> Self {
        self.allowed_services = parse_allowed_emails(raw);
        self
    }
}

/// The actor label prefix for a service token: `service:<client id>`.
pub const SERVICE_PREFIX: &str = "service:";

fn is_valid_team_name(team: &str) -> bool {
    !team.is_empty()
        && !team.starts_with('-')
        && !team.ends_with('-')
        && team.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
}

/// Parse a comma-separated `ACCESS_ALLOWED_EMAILS` variable into trimmed,
/// non-empty entries.
#[must_use]
pub fn parse_allowed_emails(raw: Option<&str>) -> Vec<String> {
    raw.unwrap_or_default()
        .split(',')
        .map(str::trim)
        .filter(|e| !e.is_empty())
        .map(str::to_string)
        .collect()
}

#[derive(Deserialize)]
struct JwtHeader {
    alg: String,
    kid: Option<String>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum AudField {
    One(String),
    Many(Vec<String>),
}

#[derive(Deserialize)]
struct RawClaims {
    aud: AudField,
    iss: String,
    exp: u64,
    nbf: Option<u64>,
    email: Option<String>,
    #[serde(default)]
    sub: String,
    #[serde(default)]
    common_name: Option<String>,
}

/// Parse a `Cf-Access-Jwt-Assertion` JWT without checking its signature yet.
///
/// # Errors
///
/// Returns a `401` [`AccessError`] if the JWT is missing, malformed, uses an
/// algorithm other than `RS256`, omits `kid`, or has invalid base64/JSON.
pub fn parse_jwt(token: &str) -> Result<ParsedJwt, AccessError> {
    let trimmed = token.trim();
    if trimmed.is_empty() {
        return Err(AccessError::unauthorized("missing Cloudflare Access JWT"));
    }
    let mut parts = trimmed.split('.');
    let Some(head_b64) = parts.next() else {
        return Err(AccessError::unauthorized("missing JWT header"));
    };
    let Some(body_b64) = parts.next() else {
        return Err(AccessError::unauthorized("missing JWT payload"));
    };
    let Some(sig_b64) = parts.next() else {
        return Err(AccessError::unauthorized("missing JWT signature"));
    };
    if parts.next().is_some() {
        return Err(AccessError::unauthorized("JWT has extra segments"));
    }

    let head_bytes = URL_SAFE_NO_PAD
        .decode(head_b64)
        .map_err(|_| AccessError::unauthorized("invalid JWT header base64"))?;
    let header: JwtHeader = serde_json::from_slice(&head_bytes)
        .map_err(|_| AccessError::unauthorized("invalid JWT header JSON"))?;
    if header.alg != "RS256" {
        return Err(AccessError::unauthorized(format!(
            "unsupported JWT alg {}",
            header.alg
        )));
    }
    let kid = header
        .kid
        .filter(|k| !k.trim().is_empty())
        .ok_or_else(|| AccessError::unauthorized("JWT header missing kid"))?;

    let body_bytes = URL_SAFE_NO_PAD
        .decode(body_b64)
        .map_err(|_| AccessError::unauthorized("invalid JWT payload base64"))?;
    let raw: RawClaims = serde_json::from_slice(&body_bytes)
        .map_err(|_| AccessError::unauthorized("invalid JWT payload JSON"))?;
    let signature = URL_SAFE_NO_PAD
        .decode(sig_b64)
        .map_err(|_| AccessError::unauthorized("invalid JWT signature base64"))?;
    if signature.is_empty() {
        return Err(AccessError::unauthorized("empty JWT signature"));
    }

    let aud = match raw.aud {
        AudField::One(one) => vec![one],
        AudField::Many(many) => many,
    };
    Ok(ParsedJwt {
        kid,
        signing_input: format!("{head_b64}.{body_b64}"),
        signature,
        claims: AccessClaims {
            aud,
            iss: raw.iss,
            exp: raw.exp,
            nbf: raw.nbf,
            email: raw.email.filter(|e| !e.trim().is_empty()),
            sub: raw.sub,
            common_name: raw.common_name.filter(|c| !c.trim().is_empty()),
        },
    })
}

/// Validate parsed Access JWT claims against the Worker's policy (fail-closed).
/// Returns the authenticated actor label (email if present, otherwise `sub`).
///
/// # Errors
///
/// Returns `503` if policy configuration is incomplete, `401` if issuer,
/// audience, timestamps, or identity fail validation, or `403` if the email is
/// not in `policy.allowed_emails`.
pub fn validate_claims(
    claims: &AccessClaims,
    policy: &AccessPolicy,
    now: u64,
) -> Result<String, AccessError> {
    let team = policy.team.trim();
    let aud = policy.aud.trim();
    if team.is_empty() || aud.is_empty() || !is_valid_team_name(team) {
        return Err(AccessError::not_configured(
            "Cloudflare Access is not configured (set ACCESS_TEAM and ACCESS_AUD)",
        ));
    }
    let expected_iss = format!("https://{team}.cloudflareaccess.com");
    if claims.iss.trim_end_matches('/') != expected_iss {
        return Err(AccessError::unauthorized("Access JWT issuer mismatch"));
    }
    if !claims.aud.iter().any(|a| a == aud) {
        return Err(AccessError::unauthorized("Access JWT audience mismatch"));
    }
    if now >= claims.exp {
        return Err(AccessError::unauthorized("Access JWT expired"));
    }
    if claims.nbf.is_some_and(|nbf| now < nbf) {
        return Err(AccessError::unauthorized("Access JWT not yet valid"));
    }
    // A service token has a common_name and no email: it gets in only by
    // name, and its actor label says it is a service.
    if claims.email.is_none()
        && let Some(cn) = claims.common_name.as_deref().map(str::trim)
    {
        if !policy.allowed_services.iter().any(|s| s.trim() == cn) {
            return Err(AccessError::forbidden(
                "Access service token is not allowed",
            ));
        }
        return Ok(format!("{SERVICE_PREFIX}{cn}"));
    }
    if !policy.allowed_emails.is_empty() {
        let got = claims.email.as_deref().unwrap_or_default().trim();
        let allowed = !got.is_empty()
            && policy
                .allowed_emails
                .iter()
                .any(|e| got.eq_ignore_ascii_case(e.trim()));
        if !allowed {
            return Err(AccessError::forbidden("Access JWT email is not allowed"));
        }
    }
    let actor = claims
        .email
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .or_else(|| {
            let s = claims.sub.trim();
            (!s.is_empty()).then_some(s)
        })
        .ok_or_else(|| AccessError::unauthorized("Access JWT missing email and sub"))?;
    Ok(actor.to_string())
}

/// Run every pure check (policy, header presence, JWT parsing, and claim
/// validation) before JWKS lookup and WebCrypto RS256 verification.
///
/// # Errors
///
/// Returns `503` if `policy` is `Err`, `401` if the assertion header is missing
/// or invalid, or `403` if the email is disallowed.
pub fn precheck_request(
    policy: Result<&AccessPolicy, AccessError>,
    assertion: Option<&str>,
    now: u64,
) -> Result<(ParsedJwt, String), AccessError> {
    let policy = policy?;
    let raw = assertion
        .map(str::trim)
        .filter(|v| !v.is_empty())
        .ok_or_else(|| AccessError::unauthorized("missing Cloudflare Access JWT"))?;
    let parsed = parse_jwt(raw)?;
    let actor = validate_claims(&parsed.claims, policy, now)?;
    Ok((parsed, actor))
}

/// Cloudflare Access JWKS endpoint for `team`.
#[must_use]
pub fn certs_url(team: &str) -> String {
    format!(
        "https://{}.cloudflareaccess.com/cdn-cgi/access/certs",
        team.trim()
    )
}

/// Locate an RSA public JWK in a Cloudflare Access certs document by `kid`
/// and return a minimal JWK object safe for `WebCrypto` `importKey`.
#[must_use]
pub fn find_jwk(jwks: &serde_json::Value, kid: &str) -> Option<serde_json::Value> {
    let raw = jwks.get("keys")?.as_array()?.iter().find(|k| {
        k.get("kid").and_then(serde_json::Value::as_str) == Some(kid)
            && k.get("kty").and_then(serde_json::Value::as_str) == Some("RSA")
    })?;
    let n = raw.get("n")?.as_str()?;
    let e = raw.get("e")?.as_str()?;
    Some(serde_json::json!({
        "kty": "RSA",
        "n": n,
        "e": e,
        "alg": "RS256",
        "ext": true,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_jwt(header: &serde_json::Value, payload: &serde_json::Value, sig: &[u8]) -> String {
        format!(
            "{}.{}.{}",
            URL_SAFE_NO_PAD.encode(header.to_string()),
            URL_SAFE_NO_PAD.encode(payload.to_string()),
            URL_SAFE_NO_PAD.encode(sig),
        )
    }

    fn policy() -> AccessPolicy {
        AccessPolicy {
            team: "jimhillr".to_string(),
            aud: "aud-123".to_string(),
            allowed_emails: vec!["jim@jimhillr.com".to_string()],
            allowed_services: vec!["agents.access".to_string()],
        }
    }

    #[test]
    fn policy_from_vars_fails_closed_when_missing_or_malformed() {
        for (team, aud) in [
            (None, None),
            (Some("jimhillr"), None),
            (None, Some("aud-123")),
            (Some("  "), Some("aud-123")),
            (Some("jimhillr"), Some("")),
            (Some("evil.com/path"), Some("aud-123")),
            (Some("-leading"), Some("aud-123")),
            (Some("trailing-"), Some("aud-123")),
            (Some("has space"), Some("aud-123")),
        ] {
            let err = AccessPolicy::from_vars(team, aud, None);
            assert_eq!(err.as_ref().map_err(|e| e.status), Err(503));
        }

        let ok = AccessPolicy::from_vars(
            Some(" jimhillr "),
            Some(" aud-123 "),
            Some(" jim@jimhillr.com , , other@jimhillr.com "),
        );
        assert_eq!(
            ok,
            Ok(AccessPolicy {
                team: "jimhillr".to_string(),
                aud: "aud-123".to_string(),
                allowed_emails: vec![
                    "jim@jimhillr.com".to_string(),
                    "other@jimhillr.com".to_string(),
                ],
                allowed_services: Vec::new(),
            })
        );
    }

    #[test]
    fn parses_and_validates_good_access_jwt() {
        let token = make_jwt(
            &serde_json::json!({"alg": "RS256", "kid": "k1"}),
            &serde_json::json!({
                "aud": ["aud-123"],
                "iss": "https://jimhillr.cloudflareaccess.com",
                "exp": 2_000,
                "nbf": 1_000,
                "email": "Jim@jimhillr.com",
                "sub": "user-1"
            }),
            &[1, 2, 3, 4],
        );
        let parsed = parse_jwt(&token);
        assert!(parsed.is_ok());
        if let Ok(p) = parsed {
            assert_eq!(p.kid, "k1");
            assert_eq!(p.signature, vec![1, 2, 3, 4]);
            let actor = validate_claims(&p.claims, &policy(), 1_500);
            assert_eq!(actor.as_deref(), Ok("Jim@jimhillr.com"));
        }
    }

    #[test]
    fn accepts_string_aud_and_trailing_slash_iss() {
        let token = make_jwt(
            &serde_json::json!({"alg": "RS256", "kid": "k1"}),
            &serde_json::json!({
                "aud": "aud-123",
                "iss": "https://jimhillr.cloudflareaccess.com/",
                "exp": 2_000,
                "sub": "sub-1"
            }),
            &[9],
        );
        let mut pol = policy();
        pol.allowed_emails.clear();
        let res = precheck_request(Ok(&pol), Some(&token), 1_500);
        assert!(res.is_ok());
        if let Ok((_, actor)) = res {
            assert_eq!(actor, "sub-1");
        }
    }

    #[test]
    fn rejects_bad_alg_shape_and_empty_signature() {
        for alg in ["HS256", "none", "ES256"] {
            let bad_alg = make_jwt(
                &serde_json::json!({"alg": alg, "kid": "k1"}),
                &serde_json::json!({"aud": "a", "iss": "i", "exp": 2}),
                &[1],
            );
            assert_eq!(parse_jwt(&bad_alg).map_err(|e| e.status), Err(401));
        }

        let no_kid = make_jwt(
            &serde_json::json!({"alg": "RS256"}),
            &serde_json::json!({"aud": "a", "iss": "i", "exp": 2}),
            &[1],
        );
        assert_eq!(parse_jwt(&no_kid).map_err(|e| e.status), Err(401));

        let empty_sig = make_jwt(
            &serde_json::json!({"alg": "RS256", "kid": "k1"}),
            &serde_json::json!({"aud": "a", "iss": "i", "exp": 2}),
            &[],
        );
        assert_eq!(parse_jwt(&empty_sig).map_err(|e| e.status), Err(401));

        for malformed in ["", "   ", "a.b", "a.b.c.d", "!!!.bbb.ccc"] {
            assert_eq!(parse_jwt(malformed).map_err(|e| e.status), Err(401));
        }
    }

    #[test]
    fn rejects_expired_not_yet_valid_wrong_iss_aud_and_unconfigured() {
        let base = AccessClaims {
            aud: vec!["aud-123".to_string()],
            iss: "https://jimhillr.cloudflareaccess.com".to_string(),
            exp: 2_000,
            nbf: Some(1_600),
            email: Some("jim@jimhillr.com".to_string()),
            sub: "u".to_string(),
            common_name: None,
        };
        let pol = policy();

        // Expired at exp boundary and past exp.
        assert_eq!(
            validate_claims(&base, &pol, 2_000).map_err(|e| e.status),
            Err(401)
        );
        assert_eq!(
            validate_claims(&base, &pol, 2_001).map_err(|e| e.status),
            Err(401)
        );
        // Not yet valid before nbf.
        assert_eq!(
            validate_claims(&base, &pol, 1_599).map_err(|e| e.status),
            Err(401)
        );
        // Valid at nbf.
        assert!(validate_claims(&base, &pol, 1_600).is_ok());

        // Wrong aud / iss.
        let mut wrong_aud = pol.clone();
        wrong_aud.aud = "other-aud".to_string();
        assert_eq!(
            validate_claims(&base, &wrong_aud, 1_700).map_err(|e| e.status),
            Err(401)
        );

        let mut wrong_team = pol.clone();
        wrong_team.team = "other-team".to_string();
        assert_eq!(
            validate_claims(&base, &wrong_team, 1_700).map_err(|e| e.status),
            Err(401)
        );

        // Missing identity.
        let mut no_actor = base.clone();
        no_actor.email = None;
        no_actor.sub = String::new();
        let mut open_emails = pol.clone();
        open_emails.allowed_emails.clear();
        assert_eq!(
            validate_claims(&no_actor, &open_emails, 1_700).map_err(|e| e.status),
            Err(401)
        );

        // Unconfigured policy fails closed 503.
        let mut unset = pol;
        unset.team = String::new();
        assert_eq!(
            validate_claims(&base, &unset, 1_700).map_err(|e| e.status),
            Err(503)
        );
    }

    #[test]
    fn service_tokens_get_in_only_by_name() {
        let mut claims = AccessClaims {
            aud: vec!["aud-123".to_string()],
            iss: "https://jimhillr.cloudflareaccess.com".to_string(),
            exp: 2_000,
            nbf: None,
            email: None,
            sub: String::new(),
            common_name: Some("agents.access".to_string()),
        };
        assert_eq!(
            validate_claims(&claims, &policy(), 1_500).as_deref(),
            Ok("service:agents.access")
        );
        claims.common_name = Some("other.access".to_string());
        assert_eq!(
            validate_claims(&claims, &policy(), 1_500).map_err(|e| e.status),
            Err(403)
        );
        let none = policy().with_services(None);
        claims.common_name = Some("agents.access".to_string());
        assert_eq!(
            validate_claims(&claims, &none, 1_500).map_err(|e| e.status),
            Err(403)
        );
    }

    #[test]
    fn enforces_allowed_emails_with_403() {
        let claims = AccessClaims {
            aud: vec!["aud-123".to_string()],
            iss: "https://jimhillr.cloudflareaccess.com".to_string(),
            exp: 2_000,
            nbf: None,
            email: Some("intruder@example.com".to_string()),
            sub: "u".to_string(),
            common_name: None,
        };
        assert_eq!(
            validate_claims(&claims, &policy(), 1_500).map_err(|e| e.status),
            Err(403)
        );

        let mut no_email = claims;
        no_email.email = None;
        assert_eq!(
            validate_claims(&no_email, &policy(), 1_500).map_err(|e| e.status),
            Err(403)
        );
    }

    #[test]
    fn precheck_prioritizes_503_before_401() {
        let unconfigured = AccessPolicy::from_vars(None, None, None);
        let err = precheck_request(unconfigured.as_ref().map_err(Clone::clone), None, 1_500);
        assert_eq!(err.map_err(|e| e.status), Err(503));

        let pol = policy();
        let missing = precheck_request(Ok(&pol), None, 1_500);
        assert_eq!(missing.map_err(|e| e.status), Err(401));
    }

    #[test]
    fn finds_matching_rsa_jwk_and_builds_certs_url() {
        let jwks = serde_json::json!({
            "keys": [
                {"kid": "ec1", "kty": "EC"},
                {"kid": "partial", "kty": "RSA", "n": "abc"},
                {"kid": "k1", "kty": "RSA", "n": "abc", "e": "AQAB", "use": "sig", "extra": 1}
            ]
        });
        assert!(find_jwk(&jwks, "ec1").is_none());
        assert!(find_jwk(&jwks, "partial").is_none());
        assert!(find_jwk(&jwks, "missing").is_none());
        assert_eq!(
            find_jwk(&jwks, "k1"),
            Some(serde_json::json!({
                "kty": "RSA",
                "n": "abc",
                "e": "AQAB",
                "alg": "RS256",
                "ext": true,
            }))
        );
        assert_eq!(
            certs_url(" jimhillr "),
            "https://jimhillr.cloudflareaccess.com/cdn-cgi/access/certs"
        );
    }
}
