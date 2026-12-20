//! Cloudflare Access JWT parsing and claim validation (`Cf-Access-Jwt-Assertion`).
//! Pure, so `cargo test` checks it natively; RS256 signature verification runs
//! via `WebCrypto` in `glue`.

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use serde::Deserialize;

/// Header Cloudflare Access attaches to authenticated browser requests.
pub const ASSERTION_HEADER: &str = "Cf-Access-Jwt-Assertion";

/// Verified claims extracted from an Access JWT payload.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccessClaims {
    pub aud: Vec<String>,
    pub iss: String,
    pub exp: u64,
    pub nbf: Option<u64>,
    pub email: Option<String>,
    pub sub: String,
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
    pub allowed_email: Option<String>,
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
}

/// Parse a `Cf-Access-Jwt-Assertion` JWT without checking its signature yet.
///
/// # Errors
///
/// Returns an error if the JWT is malformed, uses an algorithm other than
/// `RS256`, omits `kid`, or has invalid base64/JSON segments.
pub fn parse_jwt(token: &str) -> Result<ParsedJwt, String> {
    let mut parts = token.trim().split('.');
    let Some(head_b64) = parts.next() else {
        return Err("missing JWT header".to_string());
    };
    let Some(body_b64) = parts.next() else {
        return Err("missing JWT payload".to_string());
    };
    let Some(sig_b64) = parts.next() else {
        return Err("missing JWT signature".to_string());
    };
    if parts.next().is_some() {
        return Err("JWT has extra segments".to_string());
    }

    let head_bytes = URL_SAFE_NO_PAD
        .decode(head_b64)
        .map_err(|_| "invalid JWT header base64".to_string())?;
    let header: JwtHeader =
        serde_json::from_slice(&head_bytes).map_err(|_| "invalid JWT header JSON".to_string())?;
    if header.alg != "RS256" {
        return Err(format!("unsupported JWT alg {}", header.alg));
    }
    let kid = header
        .kid
        .filter(|k| !k.trim().is_empty())
        .ok_or_else(|| "JWT header missing kid".to_string())?;

    let body_bytes = URL_SAFE_NO_PAD
        .decode(body_b64)
        .map_err(|_| "invalid JWT payload base64".to_string())?;
    let raw: RawClaims =
        serde_json::from_slice(&body_bytes).map_err(|_| "invalid JWT payload JSON".to_string())?;
    let signature = URL_SAFE_NO_PAD
        .decode(sig_b64)
        .map_err(|_| "invalid JWT signature base64".to_string())?;
    if signature.is_empty() {
        return Err("empty JWT signature".to_string());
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
        },
    })
}

/// Validate parsed Access JWT claims against secret management's policy (fail-closed).
/// Returns the authenticated actor label (email if present, otherwise `sub`).
///
/// # Errors
///
/// Returns an error if Access policy is unset or if issuer, audience,
/// timestamps, email, or subject fail validation.
pub fn validate_claims(
    claims: &AccessClaims,
    policy: &AccessPolicy,
    now: u64,
) -> Result<String, String> {
    if policy.team.trim().is_empty() || policy.aud.trim().is_empty() {
        return Err("Access verification is not configured".to_string());
    }
    let expected_iss = format!("https://{}.cloudflareaccess.com", policy.team.trim());
    if claims.iss.trim_end_matches('/') != expected_iss {
        return Err("Access JWT issuer mismatch".to_string());
    }
    if !claims.aud.iter().any(|a| a == policy.aud.trim()) {
        return Err("Access JWT audience mismatch".to_string());
    }
    if now >= claims.exp {
        return Err("Access JWT expired".to_string());
    }
    if claims.nbf.is_some_and(|nbf| now < nbf) {
        return Err("Access JWT not yet valid".to_string());
    }
    if let Some(allowed) = policy
        .allowed_email
        .as_deref()
        .map(str::trim)
        .filter(|e| !e.is_empty())
    {
        let got = claims.email.as_deref().unwrap_or_default().trim();
        if !got.eq_ignore_ascii_case(allowed) {
            return Err("Access JWT email is not allowed".to_string());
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
        .ok_or_else(|| "Access JWT missing email and sub".to_string())?;
    Ok(actor.to_string())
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

/// Reject cross-site browser POSTs (CSRF defense for cookie-backed Access sessions).
///
/// # Errors
///
/// Returns an error if `Sec-Fetch-Site` indicates a cross-site request or if
/// `Origin` does not match `expected_origin`.
pub fn check_same_origin(
    sec_fetch_site: Option<&str>,
    origin: Option<&str>,
    expected_origin: &str,
) -> Result<(), String> {
    if let Some(site) = sec_fetch_site.map(str::trim).filter(|s| !s.is_empty())
        && site != "same-origin"
        && site != "none"
    {
        return Err(format!("cross-site request blocked ({site})"));
    }
    if let Some(orig) = origin.map(str::trim).filter(|s| !s.is_empty())
        && orig != expected_origin
    {
        return Err("origin mismatch on state-changing request".to_string());
    }
    Ok(())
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
            allowed_email: Some("jim@jimhillr.com".to_string()),
        }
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
        let parsed = parsed.unwrap_or(ParsedJwt {
            kid: String::new(),
            signing_input: String::new(),
            signature: Vec::new(),
            claims: AccessClaims {
                aud: Vec::new(),
                iss: String::new(),
                exp: 0,
                nbf: None,
                email: None,
                sub: String::new(),
            },
        });
        assert_eq!(parsed.kid, "k1");
        assert_eq!(parsed.signature, vec![1, 2, 3, 4]);
        let actor = validate_claims(&parsed.claims, &policy(), 1_500);
        assert_eq!(actor.as_deref(), Ok("Jim@jimhillr.com"));
    }

    #[test]
    fn accepts_string_aud_and_rejects_bad_alg_or_claims() {
        let token = make_jwt(
            &serde_json::json!({"alg": "RS256", "kid": "k1"}),
            &serde_json::json!({
                "aud": "aud-123",
                "iss": "https://jimhillr.cloudflareaccess.com",
                "exp": 2_000,
                "sub": "sub-1"
            }),
            &[9],
        );
        let parsed = parse_jwt(&token);
        assert!(parsed.is_ok());
        if let Ok(p) = parsed {
            let mut pol = policy();
            pol.allowed_email = None;
            assert_eq!(
                validate_claims(&p.claims, &pol, 1_500).as_deref(),
                Ok("sub-1")
            );
            assert!(validate_claims(&p.claims, &pol, 2_000).is_err());
            pol.aud = "other".to_string();
            assert!(validate_claims(&p.claims, &pol, 1_500).is_err());
            pol.aud = "aud-123".to_string();
            pol.team = "other".to_string();
            assert!(validate_claims(&p.claims, &pol, 1_500).is_err());
            pol.team = String::new();
            assert!(validate_claims(&p.claims, &pol, 1_500).is_err());
        }

        let hs256 = make_jwt(
            &serde_json::json!({"alg": "HS256", "kid": "k1"}),
            &serde_json::json!({"aud": "a", "iss": "i", "exp": 2}),
            &[1],
        );
        assert!(parse_jwt(&hs256).is_err());
        assert!(parse_jwt("a.b").is_err());
        assert!(parse_jwt("a.b.c.d").is_err());
    }

    #[test]
    fn enforces_allowed_email_and_nbf() {
        let claims = AccessClaims {
            aud: vec!["aud-123".to_string()],
            iss: "https://jimhillr.cloudflareaccess.com".to_string(),
            exp: 2_000,
            nbf: Some(1_600),
            email: Some("other@example.com".to_string()),
            sub: "u".to_string(),
        };
        assert!(validate_claims(&claims, &policy(), 1_500).is_err());
        assert!(validate_claims(&claims, &policy(), 1_700).is_err());
    }

    #[test]
    fn finds_matching_rsa_jwk_and_checks_same_origin() {
        let jwks = serde_json::json!({
            "keys": [
                {"kid": "ec1", "kty": "EC"},
                {"kid": "k1", "kty": "RSA", "n": "abc", "e": "AQAB", "use": "sig", "extra": 1}
            ]
        });
        assert!(find_jwk(&jwks, "ec1").is_none());
        assert!(find_jwk(&jwks, "missing").is_none());
        let found = find_jwk(&jwks, "k1");
        assert_eq!(
            found,
            Some(serde_json::json!({
                "kty": "RSA",
                "n": "abc",
                "e": "AQAB",
                "alg": "RS256",
                "ext": true,
            }))
        );
        assert_eq!(
            certs_url("jimhillr"),
            "https://jimhillr.cloudflareaccess.com/cdn-cgi/access/certs"
        );
        assert!(
            check_same_origin(
                Some("same-origin"),
                Some("https://a.example"),
                "https://a.example"
            )
            .is_ok()
        );
        assert!(check_same_origin(Some("cross-site"), None, "https://a.example").is_err());
        assert!(
            check_same_origin(
                Some("same-origin"),
                Some("https://evil.example"),
                "https://a.example"
            )
            .is_err()
        );
    }
}
