//! The rules for an Auth0 access token, kept free of the Workers runtime so
//! `cargo test` checks every one natively. The signature itself is checked
//! with WebCrypto in the Worker (`crate::webcrypto`); this module decides
//! everything else. An unchecked token's claims can only refuse it early
//! ([`Unverified::check_claims`]); only one whose signature was checked
//! can let anybody in ([`Unverified::verified`]).
//!
//! Nothing here belongs to one app: a [`Policy`] names the issuer, audience
//! and permission (if any), and a Worker may word [`Rejection::NoPermission`] for its
//! own users.

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use serde::Deserialize;

/// Clock skew allowed on `exp` and `nbf`, in seconds.
pub const LEEWAY_SECONDS: u64 = 60;

/// The access-token claim holding the verified email, set by the
/// `verified-email-for-managers` Post-Login Action in `infra`'s auth0
/// stack (auth_sdk decision 0002, item 5).
pub const EMAIL_CLAIM: &str = "https://jimhillr.com/email";

/// What a token must say to be let in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Policy {
    /// The Auth0 tenant, with its trailing slash, as Auth0 writes `iss`.
    pub issuer: String,
    /// The API identifier the token must be for.
    pub audience: String,
    /// The Auth0 permission the user must hold on that API, or `None` when
    /// Auth0 only says who they are and the app decides what they may do
    /// from its own schema (auth_sdk decision 0002, as Blue Eel's
    /// management app does).
    pub permission: Option<String>,
}

impl Policy {
    /// Where the tenant publishes its signing keys.
    #[must_use]
    pub fn jwks_url(&self) -> String {
        format!("{}.well-known/jwks.json", self.issuer)
    }
}

/// Why a request was refused. Only [`Rejection::NoPermission`] is a 403; a
/// token problem is a 401 (sign in again), and keys we can't fetch a 503.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rejection {
    NoToken,
    Malformed,
    WrongAlgorithm,
    UnknownKey,
    BadSignature,
    WrongIssuer,
    WrongAudience,
    Expired,
    NotYetValid,
    NoPermission,
    /// The sign-in is older than the app allows for this step, or its ID
    /// token doesn't say when it was: sign in again.
    StaleSignIn,
    /// The person deleted this account; they may only keep it
    /// (`auth_sdk` decision 0008).
    AccountClosed,
    /// Whether they deleted it couldn't be read.
    AccountUnreadable,
    KeysUnavailable,
}

impl Rejection {
    /// The HTTP status to answer with.
    #[must_use]
    pub fn status(self) -> u16 {
        match self {
            Rejection::NoPermission | Rejection::AccountClosed => 403,
            Rejection::KeysUnavailable | Rejection::AccountUnreadable => 503,
            _ => 401,
        }
    }

    /// A short reason for the response body. It never echoes the token.
    #[must_use]
    pub fn reason(self) -> &'static str {
        match self {
            Rejection::NoToken => "sign in first",
            Rejection::Malformed => "the token is not a JWT",
            Rejection::WrongAlgorithm => "the token must be signed with RS256",
            Rejection::UnknownKey => "the token is signed with a key the tenant does not publish",
            Rejection::BadSignature => "the token signature is wrong",
            Rejection::WrongIssuer => "the token is from another issuer",
            Rejection::WrongAudience => "the token is for another API",
            Rejection::Expired => "the token has expired",
            Rejection::NotYetValid => "the token is not valid yet",
            Rejection::NoPermission => "your account may not use this app",
            Rejection::KeysUnavailable => "the sign-in keys could not be fetched",
            Rejection::StaleSignIn => "sign in again to do this",
            Rejection::AccountClosed => "this account is deleted; sign in again to keep it",
            Rejection::AccountUnreadable => "your account could not be read; try again in a minute",
        }
    }
}

/// The token from an `Authorization: Bearer <token>` header.
///
/// # Errors
///
/// [`Rejection::NoToken`] when there is no header, it isn't a bearer token,
/// or the token is empty.
pub fn bearer(authorization: Option<&str>) -> Result<&str, Rejection> {
    let value = authorization.ok_or(Rejection::NoToken)?.trim();
    let (scheme, token) = value.split_once(' ').ok_or(Rejection::NoToken)?;
    let token = token.trim();
    if !scheme.eq_ignore_ascii_case("bearer") || token.is_empty() {
        return Err(Rejection::NoToken);
    }
    Ok(token)
}

#[derive(Deserialize)]
struct Header {
    alg: String,
    kid: Option<String>,
}

#[derive(Deserialize)]
#[serde(untagged)]
pub(crate) enum Audience {
    One(String),
    Many(Vec<String>),
}

impl Audience {
    pub(crate) fn contains(&self, audience: &str) -> bool {
        match self {
            Audience::One(one) => one == audience,
            Audience::Many(many) => many.iter().any(|a| a == audience),
        }
    }
}

#[derive(Deserialize)]
pub(crate) struct Claims {
    pub(crate) iss: String,
    pub(crate) sub: String,
    pub(crate) aud: Audience,
    pub(crate) exp: u64,
    nbf: Option<u64>,
    #[serde(default)]
    permissions: Vec<String>,
    /// The verified email, only on tokens for a management API
    /// (`infra`'s `verified-email-for-managers` Action).
    #[serde(rename = "https://jimhillr.com/email", default)]
    email: Option<String>,
    /// When the person last proved who they are, in seconds. Auth0 puts it
    /// on an ID token whose sign-in asked for a `max_age`.
    #[serde(default)]
    pub(crate) auth_time: Option<u64>,
}

impl Claims {
    /// Checks the issuer, audience and lifetime at `now` (seconds since
    /// the Unix epoch), in that order.
    fn check(&self, policy: &Policy, now: u64) -> Result<(), Rejection> {
        if self.iss != policy.issuer {
            return Err(Rejection::WrongIssuer);
        }
        if !self.aud.contains(&policy.audience) {
            return Err(Rejection::WrongAudience);
        }
        if now >= self.exp.saturating_add(LEEWAY_SECONDS) {
            return Err(Rejection::Expired);
        }
        if self
            .nbf
            .is_some_and(|nbf| now.saturating_add(LEEWAY_SECONDS) < nbf)
        {
            return Err(Rejection::NotYetValid);
        }
        Ok(())
    }
}

/// A parsed token whose signature hasn't been checked yet.
pub struct Unverified {
    /// The ID of the tenant key it says it was signed with.
    pub kid: String,
    /// `header.payload`, the bytes the signature covers.
    pub signing_input: String,
    /// The RS256 signature.
    pub signature: Vec<u8>,
    claims: Claims,
}

/// A token whose signature checked out. Only this can be checked against a
/// [`Policy`].
pub struct Verified(Claims);

/// The person a token belongs to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct User {
    /// The Auth0 user ID.
    pub sub: String,
    /// Their email, which Auth0 verified, from the [`EMAIL_CLAIM`] claim.
    /// `None` when the token has none: the Action sends only a verified
    /// email, and only for a management API. Never take an email from a
    /// request body instead.
    pub email: Option<String>,
}

fn decode(part: &str) -> Result<Vec<u8>, Rejection> {
    URL_SAFE_NO_PAD
        .decode(part)
        .map_err(|_| Rejection::Malformed)
}

/// Splits and decodes a compact JWT. Only RS256 with a key ID is accepted,
/// so `none` and HMAC tokens are refused before any key is looked up.
///
/// # Errors
///
/// [`Rejection::Malformed`] for anything but three base64url parts with a
/// JSON header and payload, and [`Rejection::WrongAlgorithm`] for any
/// algorithm but RS256.
pub fn parse(token: &str) -> Result<Unverified, Rejection> {
    let mut parts = token.split('.');
    let (Some(header), Some(payload), Some(signature), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return Err(Rejection::Malformed);
    };
    let head: Header =
        serde_json::from_slice(&decode(header)?).map_err(|_| Rejection::Malformed)?;
    if head.alg != "RS256" {
        return Err(Rejection::WrongAlgorithm);
    }
    let kid = head.kid.ok_or(Rejection::UnknownKey)?;
    let claims: Claims =
        serde_json::from_slice(&decode(payload)?).map_err(|_| Rejection::Malformed)?;
    let signature = decode(signature)?;
    if signature.is_empty() {
        return Err(Rejection::BadSignature);
    }
    Ok(Unverified {
        kid,
        signing_input: format!("{header}.{payload}"),
        signature,
        claims,
    })
}

impl Unverified {
    /// Refuses a token that [`Verified::check`] would refuse whoever
    /// signed it, before any key is fetched for it. Passing proves nothing:
    /// the signature isn't checked yet.
    ///
    /// # Errors
    ///
    /// The first of the issuer, audience and lifetime rules it breaks.
    pub fn check_claims(&self, policy: &Policy, now: u64) -> Result<(), Rejection> {
        self.claims.check(policy, now)
    }

    /// The claims nobody has vouched for yet, for the rules in
    /// [`crate::sign_in`].
    pub(crate) fn claims(&self) -> &Claims {
        &self.claims
    }

    /// The token once its signature has been checked: `signature_ok` is the
    /// answer of an RS256 check of [`Self::signature`] over
    /// [`Self::signing_input`] with the tenant key [`Self::kid`].
    ///
    /// # Errors
    ///
    /// [`Rejection::BadSignature`] when the signature didn't check out.
    pub fn verified(self, signature_ok: bool) -> Result<Verified, Rejection> {
        if signature_ok {
            Ok(Verified(self.claims))
        } else {
            Err(Rejection::BadSignature)
        }
    }
}

impl Verified {
    /// The checked claims, for the rules in [`crate::sign_in`].
    pub(crate) fn into_claims(self) -> Claims {
        self.0
    }

    /// Checks the issuer, audience, lifetime and permission at `now`
    /// (seconds since the Unix epoch).
    ///
    /// # Errors
    ///
    /// The first rule the token breaks, in that order.
    pub fn check(self, policy: &Policy, now: u64) -> Result<User, Rejection> {
        let claims = self.0;
        claims.check(policy, now)?;
        if let Some(permission) = &policy.permission
            && !claims.permissions.iter().any(|p| p == permission)
        {
            return Err(Rejection::NoPermission);
        }
        let email = claims.email.filter(|e| !e.trim().is_empty());
        Ok(User {
            sub: claims.sub,
            email,
        })
    }
}

/// One RSA signing key from the tenant's JWKS.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Jwk {
    pub kid: String,
    pub kty: String,
    /// The modulus, base64url.
    pub n: String,
    /// The exponent, base64url.
    pub e: String,
}

#[derive(Deserialize)]
struct Jwks {
    keys: Vec<serde_json::Value>,
}

/// Every RSA key in the JWKS document `jwks`.
///
/// # Errors
///
/// [`Rejection::KeysUnavailable`] when the document isn't a JWKS.
pub fn rsa_keys(jwks: &str) -> Result<Vec<Jwk>, Rejection> {
    let jwks: Jwks = serde_json::from_str(jwks).map_err(|_| Rejection::KeysUnavailable)?;
    Ok(jwks
        .keys
        .into_iter()
        .filter_map(|key| serde_json::from_value::<Jwk>(key).ok())
        .filter(|key| key.kty == "RSA")
        .collect())
}

/// The RSA key `kid` in the JWKS document `jwks`.
///
/// # Errors
///
/// [`Rejection::KeysUnavailable`] when the document isn't a JWKS, and
/// [`Rejection::UnknownKey`] when it has no RSA key with that ID.
pub fn find_key(jwks: &str, kid: &str) -> Result<Jwk, Rejection> {
    rsa_keys(jwks)?
        .into_iter()
        .find(|key| key.kid == kid)
        .ok_or(Rejection::UnknownKey)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const NOW: u64 = 1_800_000_000;

    fn policy() -> Policy {
        Policy {
            issuer: "https://tenant.example/".into(),
            audience: "https://manage.example/api".into(),
            permission: Some("manage:cookbook".into()),
        }
    }

    fn b64(value: &serde_json::Value) -> String {
        URL_SAFE_NO_PAD.encode(value.to_string())
    }

    fn token(header: serde_json::Value, claims: serde_json::Value) -> String {
        format!(
            "{}.{}.{}",
            b64(&header),
            b64(&claims),
            URL_SAFE_NO_PAD.encode(b"sig")
        )
    }

    fn rs256() -> serde_json::Value {
        json!({"alg": "RS256", "typ": "JWT", "kid": "k1"})
    }

    fn good_claims() -> serde_json::Value {
        json!({
            "iss": "https://tenant.example/",
            "sub": "auth0|manager",
            "aud": ["https://manage.example/api", "https://tenant.example/userinfo"],
            "exp": NOW + 3600,
            "iat": NOW - 10,
            "permissions": ["manage:cookbook"],
        })
    }

    fn check(claims: serde_json::Value) -> Result<User, Rejection> {
        parse(&token(rs256(), claims))?
            .verified(true)?
            .check(&policy(), NOW)
    }

    fn with(key: &str, value: serde_json::Value) -> serde_json::Value {
        let mut claims = good_claims();
        claims[key] = value;
        claims
    }

    #[test]
    fn a_managers_token_is_let_in() {
        assert_eq!(
            check(good_claims()),
            Ok(User {
                sub: "auth0|manager".into(),
                email: None,
            })
        );
        // A single audience string works too.
        assert!(check(with("aud", json!("https://manage.example/api"))).is_ok());
    }

    #[test]
    fn a_verified_email_comes_from_its_claim() {
        let user = check(with(EMAIL_CLAIM, json!("ada@example.com")));
        assert_eq!(user.map(|u| u.email), Ok(Some("ada@example.com".into())));
        // A blank claim is no email, and a plain `email` claim is ignored:
        // only the Action's namespaced claim says Auth0 verified it.
        assert_eq!(
            check(with(EMAIL_CLAIM, json!(" "))).map(|u| u.email),
            Ok(None)
        );
        assert_eq!(
            check(with("email", json!("eve@example.com"))).map(|u| u.email),
            Ok(None)
        );
        // A claim that isn't a string makes the token malformed.
        assert!(matches!(
            parse(&token(rs256(), with(EMAIL_CLAIM, json!(42)))),
            Err(Rejection::Malformed)
        ));
    }

    #[test]
    fn a_bad_signature_never_reaches_the_claims() {
        let unverified = parse(&token(rs256(), good_claims())).unwrap_or_else(|e| panic!("{e:?}"));
        assert_eq!(unverified.kid, "k1");
        assert_eq!(unverified.signature, b"sig");
        assert!(unverified.signing_input.ends_with(&b64(&good_claims())));
        assert!(matches!(
            unverified.verified(false),
            Err(Rejection::BadSignature)
        ));
    }

    #[test]
    fn each_broken_rule_is_refused() {
        let cases = [
            (
                with("iss", json!("https://evil.example/")),
                Rejection::WrongIssuer,
            ),
            (
                with("aud", json!("https://other.example/api")),
                Rejection::WrongAudience,
            ),
            (with("aud", json!([])), Rejection::WrongAudience),
            (with("exp", json!(NOW - LEEWAY_SECONDS)), Rejection::Expired),
            (
                with("nbf", json!(NOW + LEEWAY_SECONDS + 1)),
                Rejection::NotYetValid,
            ),
            (
                with("permissions", json!(["read:cookbook"])),
                Rejection::NoPermission,
            ),
            (with("permissions", json!([])), Rejection::NoPermission),
        ];
        for (claims, want) in cases {
            assert_eq!(check(claims.clone()), Err(want), "{claims}");
        }
        let mut no_permissions = good_claims();
        if let Some(map) = no_permissions.as_object_mut() {
            map.remove("permissions");
        }
        assert_eq!(check(no_permissions), Err(Rejection::NoPermission));
    }

    #[test]
    fn claims_that_can_never_pass_are_refused_before_the_signature() {
        let early = |claims: serde_json::Value| {
            parse(&token(rs256(), claims)).and_then(|t| t.check_claims(&policy(), NOW))
        };
        for (key, value, want) in [
            (
                "iss",
                json!("https://evil.example/"),
                Rejection::WrongIssuer,
            ),
            (
                "aud",
                json!("https://other.example/api"),
                Rejection::WrongAudience,
            ),
            ("exp", json!(NOW - LEEWAY_SECONDS), Rejection::Expired),
            (
                "nbf",
                json!(NOW + LEEWAY_SECONDS + 1),
                Rejection::NotYetValid,
            ),
        ] {
            assert_eq!(early(with(key, value)), Err(want), "{key}");
        }
        assert_eq!(early(good_claims()), Ok(()));
        // Who may do what is only said of a token that is really theirs.
        assert_eq!(early(with("permissions", json!([]))), Ok(()));
    }

    #[test]
    fn without_a_permission_only_who_they_are_is_checked() {
        let identity_only = Policy {
            permission: None,
            ..policy()
        };
        let check = |claims: serde_json::Value| {
            parse(&token(rs256(), claims))?
                .verified(true)?
                .check(&identity_only, NOW)
        };
        assert!(check(with("permissions", json!([]))).is_ok());
        let mut no_permissions = good_claims();
        if let Some(map) = no_permissions.as_object_mut() {
            map.remove("permissions");
        }
        assert!(check(no_permissions).is_ok());
        // Every other rule still holds.
        assert_eq!(
            check(with("aud", json!("https://other.example/api"))),
            Err(Rejection::WrongAudience)
        );
        assert_eq!(
            check(with("exp", json!(NOW - LEEWAY_SECONDS))),
            Err(Rejection::Expired)
        );
    }

    #[test]
    fn clock_skew_inside_the_leeway_is_allowed() {
        assert!(check(with("exp", json!(NOW - LEEWAY_SECONDS + 1))).is_ok());
        assert!(check(with("nbf", json!(NOW + LEEWAY_SECONDS))).is_ok());
    }

    #[test]
    fn only_rs256_with_a_key_id_is_accepted() {
        for alg in ["none", "HS256", "RS512", "ES256"] {
            let header = json!({"alg": alg, "kid": "k1"});
            assert!(
                matches!(
                    parse(&token(header, good_claims())),
                    Err(Rejection::WrongAlgorithm)
                ),
                "{alg}"
            );
        }
        let no_kid = json!({"alg": "RS256"});
        assert!(matches!(
            parse(&token(no_kid, good_claims())),
            Err(Rejection::UnknownKey)
        ));
    }

    #[test]
    fn malformed_tokens_are_refused() {
        let good = token(rs256(), good_claims());
        let (head, rest) = good.split_once('.').unwrap_or_default();
        for bad in [
            "",
            "abc",
            "a.b",
            "a.b.c.d",
            "!!!.???.###",
            &format!("{head}.{}.c2ln", URL_SAFE_NO_PAD.encode("not json")),
            &format!("{}.{rest}", URL_SAFE_NO_PAD.encode("{}")),
        ] {
            assert!(parse(bad).is_err(), "{bad}");
        }
        let unsigned = format!("{}.{}.", b64(&rs256()), b64(&good_claims()));
        assert!(matches!(parse(&unsigned), Err(Rejection::BadSignature)));
    }

    #[test]
    fn the_bearer_scheme_is_required() {
        assert_eq!(bearer(Some("Bearer abc")), Ok("abc"));
        assert_eq!(bearer(Some("bearer  abc ")), Ok("abc"));
        for bad in [
            None,
            Some(""),
            Some("abc"),
            Some("Basic abc"),
            Some("Bearer "),
        ] {
            assert_eq!(bearer(bad), Err(Rejection::NoToken), "{bad:?}");
        }
    }

    #[test]
    fn statuses_say_sign_in_again_or_forbidden() {
        assert_eq!(Rejection::NoPermission.status(), 403);
        assert_eq!(Rejection::Expired.status(), 401);
        assert_eq!(Rejection::NoToken.status(), 401);
        assert_eq!(Rejection::KeysUnavailable.status(), 503);
    }

    #[test]
    fn keys_are_found_by_id_and_type() {
        let jwks = json!({"keys": [
            {"kid": "k0", "kty": "EC", "crv": "P-256", "x": "x", "y": "y"},
            {"kid": "k1", "kty": "RSA", "n": "bW9k", "e": "AQAB", "alg": "RS256", "use": "sig"},
        ]})
        .to_string();
        let key = find_key(&jwks, "k1").unwrap_or_else(|e| panic!("{e:?}"));
        assert_eq!((key.n.as_str(), key.e.as_str()), ("bW9k", "AQAB"));
        assert_eq!(find_key(&jwks, "k0"), Err(Rejection::UnknownKey));
        assert_eq!(find_key(&jwks, "k9"), Err(Rejection::UnknownKey));
        assert_eq!(find_key("<html>", "k1"), Err(Rejection::KeysUnavailable));
    }

    #[test]
    fn the_keys_live_under_the_issuer() {
        assert_eq!(
            policy().jwks_url(),
            "https://tenant.example/.well-known/jwks.json"
        );
    }
}
