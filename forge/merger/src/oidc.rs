//! Who may take a lease or post a report (forge plan
//! 2026-11-two-forges-no-primary.md, phase 3): only the gate job, proven by
//! its CI's OIDC token, so no shared secret exists.
//!
//! This module is the pure part: split the JWT, and check its claims
//! against one pinned workflow per forge. `oidc_glue` fetches the issuer's
//! keys and checks the RS256 signature with `WebCrypto`.

use serde_json::Value;

use crate::app::b64_decode;

/// The audience the gate job asks its CI for.
pub const AUDIENCE: &str = "jimhillr-gate";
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
    b64_decode(&part.replace('-', "+").replace('_', "/"))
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

/// The pinned workflow for one forge.
#[derive(Debug, Clone)]
pub struct Pin {
    /// `github` or `gitlab`: the runner the token proves.
    pub forge: &'static str,
    pub issuer: &'static str,
    pub jwks: &'static str,
    /// Claims that must equal these values exactly.
    pub equal: Vec<(&'static str, String)>,
    /// Claims that must start with these values.
    pub prefix: Vec<(&'static str, String)>,
}

/// The gate job's pins: `gate-land.yml` on GitHub's main in the `gate`
/// environment, and GitLab CI on the protected main.
#[must_use]
pub fn pins(github_repo: &str, gitlab_project: &str) -> Vec<Pin> {
    vec![
        Pin {
            forge: "github",
            issuer: GITHUB_ISSUER,
            jwks: GITHUB_JWKS,
            equal: vec![
                ("repository", github_repo.to_string()),
                ("ref", "refs/heads/main".into()),
                ("environment", "gate".into()),
                (
                    "job_workflow_ref",
                    format!("{github_repo}/.github/workflows/gate-land.yml@refs/heads/main"),
                ),
            ],
            prefix: vec![],
        },
        Pin {
            forge: "gitlab",
            issuer: GITLAB_ISSUER,
            jwks: GITLAB_JWKS,
            equal: vec![
                ("project_path", gitlab_project.to_string()),
                ("ref", "main".into()),
                ("ref_type", "branch".into()),
                ("ref_protected", "true".into()),
            ],
            prefix: vec![],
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
/// whose gate job this is.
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
    for (k, want) in &pin.prefix {
        if !claim(c, k).is_some_and(|v| v.starts_with(want.as_str())) {
            return Err(format!("the token's {k} does not start with {want}"));
        }
    }
    Ok(pin.forge)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::b64url;
    use serde_json::json;

    fn token(header: &Value, claims: &Value) -> String {
        format!(
            "{}.{}.{}",
            b64url(header.to_string().as_bytes()),
            b64url(claims.to_string().as_bytes()),
            b64url(b"sig")
        )
    }

    fn github_claims() -> Value {
        json!({
            "iss": GITHUB_ISSUER, "aud": AUDIENCE, "exp": 1_000_300, "iat": 1_000_000,
            "nbf": 1_000_000, "repository": "jimhillr/monorepo", "ref": "refs/heads/main",
            "environment": "gate",
            "job_workflow_ref": "jimhillr/monorepo/.github/workflows/gate-land.yml@refs/heads/main",
        })
    }

    fn rs256() -> Value {
        json!({"alg": "RS256", "kid": "k1", "typ": "JWT"})
    }

    #[test]
    fn accepts_the_pinned_github_gate_job() {
        let pins = pins("jimhillr/monorepo", "jim.hill.r/monorepo");
        let jwt = parse(&token(&rs256(), &github_claims())).expect("parses");
        assert_eq!(jwt.kid, "k1");
        assert_eq!(jwt.signature, b"sig");
        assert!(
            jwt.signed
                .ends_with(&b64url(github_claims().to_string().as_bytes()))
        );
        let pin = pin_for(&jwt, &pins).expect("github");
        assert_eq!(check(&jwt, pin, 1_000_100), Ok("github"));
    }

    #[test]
    fn accepts_the_pinned_gitlab_gate_job() {
        let pins = pins("jimhillr/monorepo", "jim.hill.r/monorepo");
        let claims = json!({
            "iss": GITLAB_ISSUER, "aud": [AUDIENCE], "exp": 1_000_300,
            "project_path": "jim.hill.r/monorepo", "ref": "main", "ref_type": "branch",
            "ref_protected": "true",
        });
        let jwt = parse(&token(&rs256(), &claims)).expect("parses");
        let pin = pin_for(&jwt, &pins).expect("gitlab");
        assert_eq!(check(&jwt, pin, 1_000_100), Ok("gitlab"));
    }

    #[test]
    fn refuses_other_workflows_branches_audiences_and_times() {
        let pins = pins("jimhillr/monorepo", "jim.hill.r/monorepo");
        let refused = |edit: &dyn Fn(&mut Value), now: i64| {
            let mut c = github_claims();
            edit(&mut c);
            let jwt = parse(&token(&rs256(), &c)).expect("parses");
            pin_for(&jwt, &pins)
                .and_then(|p| check(&jwt, p, now))
                .is_err()
        };
        assert!(refused(
            &|c| c["ref"] = json!("refs/heads/claude/x"),
            1_000_100
        ));
        assert!(refused(
            &|c| c["job_workflow_ref"] =
                json!("jimhillr/monorepo/.github/workflows/other.yml@refs/heads/main"),
            1_000_100
        ));
        assert!(refused(
            &|c| c["repository"] = json!("someone/fork"),
            1_000_100
        ));
        assert!(refused(&|c| c["environment"] = json!("dev"), 1_000_100));
        assert!(refused(
            &|c| c["aud"] = json!("sts.amazonaws.com"),
            1_000_100
        ));
        assert!(refused(
            &|c| c["iss"] = json!("https://evil.example"),
            1_000_100
        ));
        assert!(refused(&|_| {}, 1_000_500));
        assert!(refused(&|_| {}, 999_000));
        assert!(refused(
            &|c| {
                c.as_object_mut().map(|o| o.remove("exp"));
            },
            1_000_100
        ));
    }

    #[test]
    fn refuses_tokens_that_are_not_rs256_jwts() {
        assert!(parse("abc").is_err());
        assert!(parse("a.b.c.d").is_err());
        let none = json!({"alg": "none"});
        assert!(parse(&token(&none, &github_claims())).is_err());
        let hs = json!({"alg": "HS256"});
        assert!(parse(&token(&hs, &github_claims())).is_err());
    }
}
