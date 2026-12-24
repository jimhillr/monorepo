//! Whether somebody signed in recently enough for a step that can't be
//! taken lightly, such as deleting an account (decision 0008).
//!
//! An access token doesn't say when its owner last signed in, so the app
//! sends the ID token of a sign-in made with `max_age` beside it: Auth0
//! writes `auth_time` on it, and signs it with the same tenant keys.

use crate::token::{Claims, LEEWAY_SECONDS, Rejection, Unverified, Verified};

/// How old a sign-in may be before a delete (PRIV-201), in seconds.
pub const RECENT_SECONDS: u64 = 3600;

/// Whose recent sign-in an ID token must show, and to which app.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RecentSignIn<'a> {
    /// The Auth0 tenant, with its trailing slash.
    pub issuer: &'a str,
    /// The app's Auth0 client IDs: an ID token is for a client, not an API.
    pub clients: &'a [String],
    /// The person the request's access token belongs to.
    pub sub: &'a str,
}

impl Unverified {
    /// Refuses an ID token that [`Verified::signed_in_recently`] would
    /// refuse whoever signed it, before any key is fetched for it. Passing
    /// proves nothing: the signature isn't checked yet.
    ///
    /// # Errors
    ///
    /// The first rule the token breaks.
    pub fn check_sign_in_claims(&self, who: &RecentSignIn<'_>, now: u64) -> Result<(), Rejection> {
        recent(self.claims(), who, now).map(|_| ())
    }
}

impl Verified {
    /// Checks an ID token's issuer, client, person and lifetime, then that
    /// they signed in within [`RECENT_SECONDS`] of `now` (seconds since the
    /// Unix epoch). Answers when they signed in.
    ///
    /// # Errors
    ///
    /// The first rule the token breaks: another person's token is
    /// [`Rejection::WrongAudience`], and a sign-in that is too old, in the
    /// future or not dated is [`Rejection::StaleSignIn`].
    pub fn signed_in_recently(self, who: &RecentSignIn<'_>, now: u64) -> Result<u64, Rejection> {
        recent(&self.into_claims(), who, now)
    }
}

/// When `who` signed in, by `claims`, if that is recent enough at `now`.
fn recent(claims: &Claims, who: &RecentSignIn<'_>, now: u64) -> Result<u64, Rejection> {
    if claims.iss != who.issuer {
        return Err(Rejection::WrongIssuer);
    }
    if !who.clients.iter().any(|c| claims.aud.contains(c)) || claims.sub != who.sub {
        return Err(Rejection::WrongAudience);
    }
    if now >= claims.exp.saturating_add(LEEWAY_SECONDS) {
        return Err(Rejection::StaleSignIn);
    }
    let at = claims.auth_time.ok_or(Rejection::StaleSignIn)?;
    let oldest = now.saturating_sub(RECENT_SECONDS + LEEWAY_SECONDS);
    if at < oldest || at > now.saturating_add(LEEWAY_SECONDS) {
        return Err(Rejection::StaleSignIn);
    }
    Ok(at)
}

#[cfg(test)]
mod tests {
    use base64::Engine;
    use base64::engine::general_purpose::URL_SAFE_NO_PAD;
    use serde_json::{Value, json};

    use super::*;
    use crate::token::parse;

    const NOW: u64 = 1_800_000_000;

    fn check(claims: &Value) -> Result<u64, Rejection> {
        let part = |v: &Value| URL_SAFE_NO_PAD.encode(v.to_string());
        let header = json!({"alg": "RS256", "kid": "k1"});
        let token = format!("{}.{}.c2ln", part(&header), part(claims));
        let clients = ["client-1".to_owned(), "client-2".to_owned()];
        let who = RecentSignIn {
            issuer: "https://tenant.example/",
            clients: &clients,
            sub: "auth0|ada",
        };
        let parsed = parse(&token)?;
        // The same answer before the signature is checked as after.
        let early = parsed.check_sign_in_claims(&who, NOW);
        let answer = parsed.verified(true)?.signed_in_recently(&who, NOW);
        assert_eq!(early, answer.map(|_| ()));
        answer
    }

    fn with(key: &str, value: Value) -> Value {
        let mut claims = json!({
            "iss": "https://tenant.example/",
            "sub": "auth0|ada",
            "aud": "client-1",
            "exp": NOW + 600,
            "auth_time": NOW - 60,
        });
        claims[key] = value;
        claims
    }

    #[test]
    fn a_sign_in_within_the_hour_counts() {
        assert_eq!(check(&with("aud", json!("client-2"))), Ok(NOW - 60));
        assert!(check(&with("auth_time", json!(NOW - RECENT_SECONDS))).is_ok());
    }

    #[test]
    fn an_old_undated_or_future_sign_in_is_stale() {
        for at in [
            json!(NOW - RECENT_SECONDS - LEEWAY_SECONDS - 1),
            json!(NOW + LEEWAY_SECONDS + 1),
            Value::Null,
        ] {
            let got = check(&with("auth_time", at.clone()));
            assert_eq!(got, Err(Rejection::StaleSignIn), "{at}");
        }
        let expired = with("exp", json!(NOW - LEEWAY_SECONDS));
        assert_eq!(check(&expired), Err(Rejection::StaleSignIn));
        assert_eq!(Rejection::StaleSignIn.status(), 401);
    }

    #[test]
    fn somebody_elses_or_another_apps_token_is_refused() {
        for (key, value, want) in [
            (
                "iss",
                json!("https://evil.example/"),
                Rejection::WrongIssuer,
            ),
            ("aud", json!("client-9"), Rejection::WrongAudience),
            ("sub", json!("auth0|eve"), Rejection::WrongAudience),
        ] {
            assert_eq!(check(&with(key, value)), Err(want), "{key}");
        }
    }
}
