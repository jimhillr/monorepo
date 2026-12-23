//! Which CI jobs may read the LFS store (forge decision 0021 point 4): a
//! job on either forge proves itself with its CI's OIDC token, so no shared
//! secret exists.
//!
//! The pure part, after the gate's check (`forge/merger/src/oidc.rs`):
//! split the RS256 JWT and check its claims against one pin per forge.
//! `oidc_glue` (wasm) fetches the issuer's keys and checks the signature
//! with `WebCrypto`. Merging the two copies into one crate is
//! `forge/issues/one-oidc-check.md`.

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use serde_json::Value;

/// The audience a job asks its CI for when it fetches LFS objects.
pub const AUDIENCE: &str = "jimhillr-lfs";
pub const GITHUB_ISSUER: &str = "https://token.actions.githubusercontent.com";
pub const GITHUB_JWKS: &str = "https://token.actions.githubusercontent.com/.well-known/jwks";
pub const GITLAB_ISSUER: &str = "https://gitlab.com";
pub const GITLAB_JWKS: &str = "https://gitlab.com/oauth/discovery/keys";
/// Clock drift allowed on `exp`, `nbf` and `iat`.
const SKEW_S: i64 = 60;

/// A JWT split into what the signature check needs.
#[derive(Debug, Clone)]
pub struct Jwt {
    pub kid: String,
    pub claims: Value,
    /// `header.payload`, the bytes the signature covers.
    pub signed: String,
    pub signature: Vec<u8>,
}

fn b64url_decode(part: &str) -> Result<Vec<u8>, String> {
    URL_SAFE_NO_PAD
        .decode(part.trim_end_matches('='))
        .map_err(|_| "the token is not base64url".to_owned())
}

/// Splits a compact RS256 JWT. Refuses any other algorithm.
///
/// # Errors
///
/// When the token is not three base64url JSON parts, or not RS256.
pub fn parse(token: &str) -> Result<Jwt, String> {
    let mut parts = token.trim().split('.');
    let (Some(h), Some(p), Some(sig), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return Err("not a JWT".into());
    };
    let json = |part: &str| -> Result<Value, String> {
        let bytes = b64url_decode(part)?;
        serde_json::from_slice(&bytes).map_err(|e| format!("bad JWT JSON: {e}"))
    };
    let header = json(h)?;
    if header.get("alg").and_then(Value::as_str) != Some("RS256") {
        return Err("the token is not RS256".into());
    }
    Ok(Jwt {
        kid: header
            .get("kid")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string(),
        claims: json(p)?,
        signed: format!("{h}.{p}"),
        signature: b64url_decode(sig)?,
    })
}

/// What one forge's tokens must say.
#[derive(Debug, Clone)]
pub struct Pin {
    /// `github` or `gitlab`: the runner the token proves.
    pub forge: &'static str,
    pub issuer: &'static str,
    pub jwks: &'static str,
    /// Claims that must equal these values exactly.
    pub equal: Vec<(&'static str, String)>,
}

/// Readers: any job of this repository on GitHub Actions, and any pipeline
/// of this project on GitLab CI. A fork's jobs carry the fork's name, so
/// they don't match.
#[must_use]
pub fn reader_pins(github_repo: &str, gitlab_project: &str) -> Vec<Pin> {
    vec![
        Pin {
            forge: "github",
            issuer: GITHUB_ISSUER,
            jwks: GITHUB_JWKS,
            equal: vec![("repository", github_repo.to_string())],
        },
        Pin {
            forge: "gitlab",
            issuer: GITLAB_ISSUER,
            jwks: GITLAB_JWKS,
            equal: vec![("project_path", gitlab_project.to_string())],
        },
    ]
}

fn claim(claims: &Value, k: &str) -> Option<String> {
    match claims.get(k)? {
        Value::String(s) => Some(s.clone()),
        Value::Bool(b) => Some(b.to_string()),
        Value::Number(n) => Some(n.to_string()),
        _ => None,
    }
}

/// Which pin the token's issuer names. The signature is checked against
/// that pin's keys, so a token can't pick a weaker one.
///
/// # Errors
///
/// When no pin has the token's issuer.
pub fn pin_for<'a>(jwt: &Jwt, pins: &'a [Pin]) -> Result<&'a Pin, String> {
    let iss = claim(&jwt.claims, "iss").unwrap_or_default();
    pins.iter()
        .find(|p| p.issuer == iss)
        .ok_or_else(|| format!("tokens from {iss:?} are not accepted"))
}

/// Checks the claims (after the signature checks out). `Ok` is the forge
/// whose job this is.
///
/// # Errors
///
/// When the audience, times or any pinned claim do not match.
pub fn check(jwt: &Jwt, pin: &Pin, now_s: i64) -> Result<&'static str, String> {
    let c = &jwt.claims;
    let audience_ok = match c.get("aud") {
        Some(Value::String(a)) => a == AUDIENCE,
        Some(Value::Array(a)) => a.iter().any(|x| x.as_str() == Some(AUDIENCE)),
        _ => false,
    };
    if !audience_ok {
        return Err(format!("the token's audience is not {AUDIENCE}"));
    }
    let time = |k: &str| c.get(k).and_then(Value::as_i64);
    let Some(exp) = time("exp") else {
        return Err("the token has no exp".into());
    };
    if now_s > exp + SKEW_S {
        return Err("the token has expired".into());
    }
    if time("nbf").is_some_and(|t| now_s + SKEW_S < t)
        || time("iat").is_some_and(|t| now_s + SKEW_S < t)
    {
        return Err("the token is not valid yet".into());
    }
    for (k, want) in &pin.equal {
        if claim(c, k).as_deref() != Some(want.as_str()) {
            return Err(format!("the token's {k} is not {want}"));
        }
    }
    Ok(pin.forge)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn b64(bytes: &[u8]) -> String {
        URL_SAFE_NO_PAD.encode(bytes)
    }

    fn token(header: &Value, claims: &Value) -> String {
        format!(
            "{}.{}.{}",
            b64(header.to_string().as_bytes()),
            b64(claims.to_string().as_bytes()),
            b64(b"sig")
        )
    }

    fn rs256() -> Value {
        json!({"alg": "RS256", "kid": "k1", "typ": "JWT"})
    }

    fn pins() -> Vec<Pin> {
        reader_pins("jimhillr/monorepo", "jim.hill.r/monorepo")
    }

    fn github_claims() -> Value {
        json!({
            "iss": GITHUB_ISSUER, "aud": AUDIENCE, "exp": 1_000_300, "iat": 1_000_000,
            "repository": "jimhillr/monorepo", "ref": "refs/heads/claude/x",
            "job_workflow_ref": "jimhillr/monorepo/.github/workflows/pull-request-ci.yml@refs/heads/claude/x",
        })
    }

    fn verdict(claims: &Value, now: i64) -> Result<&'static str, String> {
        let pins = pins();
        let jwt = parse(&token(&rs256(), claims))?;
        pin_for(&jwt, &pins).and_then(|p| check(&jwt, p, now))
    }

    #[test]
    fn any_job_of_the_repository_on_either_forge_reads() {
        assert_eq!(verdict(&github_claims(), 1_000_100), Ok("github"));
        let gitlab = json!({
            "iss": GITLAB_ISSUER, "aud": [AUDIENCE], "exp": 1_000_300,
            "project_path": "jim.hill.r/monorepo", "ref": "claude/x", "ref_protected": "false",
        });
        assert_eq!(verdict(&gitlab, 1_000_100), Ok("gitlab"));
    }

    #[test]
    fn forks_other_audiences_issuers_and_old_tokens_are_refused() {
        let refused = |edit: &dyn Fn(&mut Value), now: i64| {
            let mut c = github_claims();
            edit(&mut c);
            verdict(&c, now).is_err()
        };
        assert!(refused(
            &|c| c["repository"] = json!("someone/monorepo"),
            1_000_100
        ));
        assert!(refused(&|c| c["aud"] = json!("jimhillr-gate"), 1_000_100));
        assert!(refused(
            &|c| c["iss"] = json!("https://evil.example"),
            1_000_100
        ));
        assert!(refused(&|_| {}, 1_000_500));
        assert!(refused(&|c| c["iat"] = json!(1_000_500), 1_000_100));
        assert!(refused(
            &|c| {
                c.as_object_mut().map(|o| o.remove("exp"));
            },
            1_000_100
        ));
        let gitlab_fork = json!({
            "iss": GITLAB_ISSUER, "aud": AUDIENCE, "exp": 1_000_300,
            "project_path": "someone/monorepo",
        });
        assert!(verdict(&gitlab_fork, 1_000_100).is_err());
    }

    #[test]
    fn only_rs256_jwts_parse() -> Result<(), String> {
        assert!(parse("abc").is_err());
        assert!(parse("a.b.c.d").is_err());
        assert!(parse(&token(&json!({"alg": "none"}), &github_claims())).is_err());
        assert!(parse(&token(&json!({"alg": "HS256"}), &github_claims())).is_err());
        let jwt = parse(&token(&rs256(), &github_claims()))?;
        assert_eq!(jwt.kid, "k1");
        assert_eq!(jwt.signature, b"sig");
        Ok(())
    }
}
