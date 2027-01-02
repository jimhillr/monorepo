//! What a token must say. Splits the JWT and checks its claims against one
//! pin per forge; whoever calls this checks the signature too.

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use serde_json::Value;

pub const GITHUB_ISSUER: &str = "https://token.actions.githubusercontent.com";
pub const GITHUB_KEYS: &str = "https://token.actions.githubusercontent.com/.well-known/jwks";
pub const GITLAB_ISSUER: &str = "https://gitlab.com";
pub const GITLAB_KEYS: &str = "https://gitlab.com/oauth/discovery/keys";

/// Clock drift allowed on `exp`, `nbf` and `iat`, in seconds.
const DRIFT: u64 = 60;

/// A JWT split into what the signature check needs.
#[derive(Debug, Clone)]
pub struct Jwt {
    /// Which of the issuer's keys signed it.
    pub key_id: String,
    pub claims: Value,
    /// `header.payload`, the bytes the signature covers.
    pub signed: String,
    pub signature: Vec<u8>,
}

/// What one forge's tokens must say.
#[derive(Debug, Clone)]
pub struct Pin {
    pub issuer: String,
    /// Where the issuer publishes its signing keys.
    pub keys: String,
    /// Claims that must have exactly these values.
    pub equal: Vec<(&'static str, String)>,
}

impl Pin {
    /// A GitHub Actions job with these claims.
    #[must_use]
    pub fn github(equal: Vec<(&'static str, String)>) -> Self {
        Self {
            issuer: GITHUB_ISSUER.into(),
            keys: GITHUB_KEYS.into(),
            equal,
        }
    }

    /// A GitLab CI job with these claims.
    #[must_use]
    pub fn gitlab(equal: Vec<(&'static str, String)>) -> Self {
        Self {
            issuer: GITLAB_ISSUER.into(),
            keys: GITLAB_KEYS.into(),
            equal,
        }
    }
}

/// The job a checked token is for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Job(Value);

impl Job {
    /// A claim that is text, such as `sha`.
    #[must_use]
    pub fn claim(&self, name: &str) -> Option<&str> {
        self.0.get(name)?.as_str()
    }
}

fn decode(part: &str) -> Result<Vec<u8>, String> {
    URL_SAFE_NO_PAD
        .decode(part)
        .map_err(|_| "the token is not base64url".to_owned())
}

/// Splits a compact RS256 JWT.
///
/// # Errors
///
/// When the token is not three base64url parts, or not RS256.
pub fn parse(token: &str) -> Result<Jwt, String> {
    let mut parts = token.trim().split('.');
    let (Some(header), Some(payload), Some(signature), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return Err("not a JWT".into());
    };
    let json = |part: &str| -> Result<Value, String> {
        serde_json::from_slice(&decode(part)?).map_err(|_| "the token is not JSON".to_owned())
    };
    let head = json(header)?;
    let field = |name: &str| head.get(name).and_then(Value::as_str);
    if field("alg") != Some("RS256") {
        return Err("the token is not RS256".into());
    }
    Ok(Jwt {
        key_id: field("kid").ok_or("the token names no key")?.to_owned(),
        claims: json(payload)?,
        signed: format!("{header}.{payload}"),
        signature: decode(signature)?,
    })
}

/// The pin of the token's issuer. The signature is checked with that pin's
/// keys, so a token can't pick its own.
///
/// # Errors
///
/// When no pin has the token's issuer.
pub fn pin_for<'a>(jwt: &Jwt, pins: &'a [Pin]) -> Result<&'a Pin, String> {
    let issuer = jwt.claims.get("iss").and_then(Value::as_str);
    pins.iter()
        .find(|pin| issuer == Some(&pin.issuer))
        .ok_or_else(|| "the token's issuer is not accepted".into())
}

/// Checks the claims at `now` (seconds since 1970). It proves nothing until
/// the signature is checked too.
///
/// # Errors
///
/// When the audience, a time or a pinned claim does not match.
pub fn check(jwt: &Jwt, pin: &Pin, audience: &str, now: u64) -> Result<Job, String> {
    let claims = &jwt.claims;
    let for_us = match claims.get("aud") {
        Some(Value::String(one)) => one == audience,
        Some(Value::Array(many)) => many.iter().any(|a| a.as_str() == Some(audience)),
        _ => false,
    };
    if !for_us {
        return Err(format!("the token's audience is not {audience}"));
    }
    let time = |name: &str| claims.get(name).and_then(Value::as_u64);
    let ends = time("exp").ok_or("the token has no end")?;
    if now > ends.saturating_add(DRIFT) {
        return Err("the token has expired".into());
    }
    let early = |name: &str| time(name).is_some_and(|start| now.saturating_add(DRIFT) < start);
    if early("nbf") || early("iat") {
        return Err("the token is not valid yet".into());
    }
    for (name, want) in &pin.equal {
        if claims.get(*name).and_then(Value::as_str) != Some(want) {
            return Err(format!("the token's {name} is not {want}"));
        }
    }
    Ok(Job(claims.clone()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const AUDIENCE: &str = "jimhillr-test";
    const NOW: u64 = 1_000_100;

    fn token(header: &Value, claims: &Value) -> String {
        let part = |json: &Value| URL_SAFE_NO_PAD.encode(json.to_string());
        format!(
            "{}.{}.{}",
            part(header),
            part(claims),
            URL_SAFE_NO_PAD.encode("sig")
        )
    }

    fn header() -> Value {
        json!({ "alg": "RS256", "kid": "k1", "typ": "JWT" })
    }

    fn claims() -> Value {
        json!({
            "iss": GITHUB_ISSUER, "aud": AUDIENCE, "exp": 1_000_300, "iat": 1_000_000,
            "repository": "jimhillr/monorepo", "ref": "refs/heads/main", "sha": "abc",
        })
    }

    fn pins() -> Vec<Pin> {
        vec![
            Pin::github(vec![
                ("repository", "jimhillr/monorepo".into()),
                ("ref", "refs/heads/main".into()),
            ]),
            Pin::gitlab(vec![("project_path", "jim.hill.r/monorepo".into())]),
        ]
    }

    fn verdict(claims: &Value) -> Result<Job, String> {
        let pins = pins();
        let jwt = parse(&token(&header(), claims))?;
        check(&jwt, pin_for(&jwt, &pins)?, AUDIENCE, NOW)
    }

    #[test]
    fn a_job_that_matches_its_forges_pin_passes() -> Result<(), String> {
        assert_eq!(verdict(&claims())?.claim("sha"), Some("abc"));
        let gitlab = json!({
            "iss": GITLAB_ISSUER, "aud": ["other", AUDIENCE], "exp": 1_000_300,
            "project_path": "jim.hill.r/monorepo",
        });
        assert_eq!(verdict(&gitlab)?.claim("sha"), None);
        Ok(())
    }

    #[test]
    fn any_claim_that_differs_is_refused() {
        for (name, value) in [
            ("repository", json!("someone/monorepo")),
            ("ref", json!("refs/heads/claude/x")),
            ("ref", json!(null)),
            ("aud", json!("jimhillr-pane")),
            ("aud", json!(null)),
            ("iss", json!("https://evil.example")),
            ("iss", json!(GITLAB_ISSUER)),
            ("exp", json!(NOW - 61)),
            ("exp", json!(null)),
            ("iat", json!(NOW + 61)),
            ("nbf", json!(NOW + 61)),
        ] {
            let mut changed = claims();
            changed[name] = value;
            assert!(verdict(&changed).is_err(), "{name}: {changed}");
        }
    }

    #[test]
    fn a_minute_of_clock_drift_is_fine() {
        let mut late = claims();
        late["exp"] = json!(NOW - 60);
        late["iat"] = json!(NOW + 60);
        assert!(verdict(&late).is_ok());
    }

    #[test]
    fn only_rs256_tokens_that_name_a_key_parse() -> Result<(), String> {
        for bad in ["", "abc", "a.b.c", "a.b.c.d"] {
            assert!(parse(bad).is_err(), "{bad}");
        }
        for header in [
            json!({ "alg": "none", "kid": "k1" }),
            json!({ "alg": "HS256", "kid": "k1" }),
            json!({ "alg": "RS256" }),
        ] {
            assert!(parse(&token(&header, &claims())).is_err(), "{header}");
        }
        let jwt = parse(&token(&header(), &claims()))?;
        assert_eq!((jwt.key_id.as_str(), &*jwt.signature), ("k1", &b"sig"[..]));
        Ok(())
    }
}
