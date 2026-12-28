//! The ID token check (OpenID Connect Core section 3.1.3.7).
//!
//! [`verify`] is the only way from a token to a [`User`], and it is the same
//! code in the browser and on a device. It makes the checks the
//! `openidconnect` crate made, and refuses anything it can't read. Only
//! RS256 is accepted, so a token never chooses how it is checked. The RSA
//! maths is the `rsa` crate's; only public keys are ever used here.

use std::time::Duration;

use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use rsa::{BoxedUint, PublicKey};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use thiserror::Error;

use crate::provider::User;

/// The only signing algorithm accepted. Every jimhillr Auth0 application
/// uses it, and OpenID Connect requires every provider to support it.
pub(crate) const ALGORITHM: &str = "RS256";

/// RS256 keys are at least 2048 bits (RFC 7518 section 3.3).
const MIN_KEY_BITS: usize = 2048;

/// Why an ID token was refused. No message echoes the token.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub(crate) enum Refusal {
    #[error("the token is not a readable JWT")]
    Malformed,
    #[error("the token's header asks for something unsupported")]
    UnsupportedHeader,
    #[error("the token is not signed with RS256")]
    WrongAlgorithm,
    #[error("the provider publishes no matching key")]
    UnknownKey,
    #[error("more than one of the provider's keys matches")]
    AmbiguousKey,
    #[error("the provider's key is unusable")]
    BadKey,
    #[error("bad signature")]
    BadSignature,
    #[error("the token is from another issuer")]
    WrongIssuer,
    #[error("the token is for another application")]
    WrongAudience,
    #[error("the token has expired")]
    Expired,
    #[error("the token has no user")]
    NoSubject,
    #[error("the token's nonce is not this sign-in's")]
    WrongNonce,
}

/// What the token of this sign-in must say.
pub(crate) struct Expected<'a> {
    /// Compared exactly, trailing slash included.
    pub(crate) issuer: &'a str,
    pub(crate) client_id: &'a str,
    /// The random value this sign-in was started with.
    pub(crate) nonce: &'a str,
    /// The time now, since the Unix epoch.
    pub(crate) now: Duration,
}

/// One RSA key the provider publishes.
#[derive(Debug, Clone, Deserialize)]
pub(crate) struct Jwk {
    kty: RsaKeyType,
    pub(crate) kid: Option<String>,
    #[serde(rename = "use")]
    usage: Option<String>,
    alg: Option<String>,
    /// The modulus, base64url.
    n: String,
    /// The exponent, base64url.
    e: String,
}

/// Any other key type fails to parse, so a [`Jwk`] is always an RSA key.
#[derive(Debug, Clone, Copy, Deserialize)]
enum RsaKeyType {
    #[serde(rename = "RSA")]
    Rsa,
}

#[derive(Deserialize)]
struct Header {
    alg: String,
    kid: Option<String>,
    typ: Option<String>,
    cty: Option<String>,
    crit: Option<serde_json::Value>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Audience {
    One(String),
    Many(Vec<String>),
}

#[derive(Deserialize)]
struct Claims {
    iss: String,
    sub: String,
    aud: Audience,
    /// Seconds since the Unix epoch, which may have a fraction.
    exp: f64,
    /// Required by OpenID Connect, though any value is accepted.
    #[serde(rename = "iat")]
    _iat: f64,
    nonce: Option<String>,
    name: Option<String>,
    email: Option<String>,
    email_verified: Option<bool>,
    picture: Option<String>,
    preferred_username: Option<String>,
}

/// Checks `token` against the provider's `keys` and what this sign-in
/// expects, and answers with who signed in.
///
/// The signature is checked before any claim is read.
///
/// # Errors
///
/// The first [`Refusal`] the token meets.
pub(crate) fn verify(token: &str, keys: &[Jwk], expected: &Expected<'_>) -> Result<User, Refusal> {
    let parts: Vec<&str> = token.split('.').collect();
    let [header, payload, signature] = parts[..] else {
        return Err(Refusal::Malformed);
    };
    let signed = format!("{header}.{payload}");
    let header: Header = decode_json(header)?;
    header.check()?;

    let key = signing_key(keys, header.kid.as_deref())?;
    key.public_key()?
        .pkcs1v15_verify::<Sha256>(signed.as_bytes(), &decode(signature)?)
        .map_err(|_| Refusal::BadSignature)?;

    let claims: Claims = decode_json(payload)?;
    claims.check(expected)?;
    Ok(claims.into_user())
}

impl Header {
    fn check(&self) -> Result<(), Refusal> {
        if self.alg != ALGORITHM {
            return Err(Refusal::WrongAlgorithm);
        }
        let known_type = self.typ.as_deref().is_none_or(|typ| {
            ["JWT", "application/jwt", "JOSE", "application/jose"]
                .iter()
                .any(|known| known.eq_ignore_ascii_case(typ))
        });
        // `cty` means a nested token, and `crit` names extensions a reader
        // must understand (RFC 7515 section 4.1.11). We understand none.
        if !known_type || self.cty.is_some() || self.crit.is_some() {
            return Err(Refusal::UnsupportedHeader);
        }
        Ok(())
    }
}

/// The one key the token can be signed with: the key named `kid`, or the
/// provider's only signing key when the token names none.
fn signing_key<'k>(keys: &'k [Jwk], kid: Option<&str>) -> Result<&'k Jwk, Refusal> {
    let mut matching = keys
        .iter()
        .filter(|key| key.signs() && (kid.is_none() || key.kid.as_deref() == kid));
    let key = matching.next().ok_or(Refusal::UnknownKey)?;
    if matching.next().is_some() {
        return Err(Refusal::AmbiguousKey);
    }
    Ok(key)
}

impl Jwk {
    /// Whether the provider publishes this key for RS256 signatures.
    fn signs(&self) -> bool {
        let RsaKeyType::Rsa = self.kty;
        self.usage.as_deref().is_none_or(|usage| usage == "sig")
            && self.alg.as_deref().is_none_or(|alg| alg == ALGORITHM)
    }

    fn public_key(&self) -> Result<PublicKey, Refusal> {
        let number = |part: &str| {
            decode(part)
                .map(|bytes| BoxedUint::from_be_slice_vartime(&bytes))
                .map_err(|_| Refusal::BadKey)
        };
        PublicKey::new_with_size_limits(
            number(&self.n)?,
            number(&self.e)?,
            MIN_KEY_BITS..=PublicKey::MAX_SIZE,
        )
        .map_err(|_| Refusal::BadKey)
    }
}

impl Audience {
    /// Whether the token is for `client_id` and nobody else. Another
    /// application the token is also for could replay it here.
    fn is_only(&self, client_id: &str) -> bool {
        match self {
            Audience::One(one) => one == client_id,
            Audience::Many(many) => !many.is_empty() && many.iter().all(|a| a == client_id),
        }
    }
}

impl Claims {
    fn check(&self, expected: &Expected<'_>) -> Result<(), Refusal> {
        if self.iss != expected.issuer {
            return Err(Refusal::WrongIssuer);
        }
        if !self.aud.is_only(expected.client_id) {
            return Err(Refusal::WrongAudience);
        }
        if expected.now.as_secs_f64() >= self.exp {
            return Err(Refusal::Expired);
        }
        if self.sub.is_empty() {
            return Err(Refusal::NoSubject);
        }
        if !same_nonce(expected.nonce, self.nonce.as_deref()) {
            return Err(Refusal::WrongNonce);
        }
        Ok(())
    }

    fn into_user(self) -> User {
        User {
            sub: self.sub,
            name: self.name,
            email: self.email,
            email_verified: self.email_verified,
            picture: self.picture,
            preferred_username: self.preferred_username,
        }
    }
}

/// Compares hashes, so how long it takes says nothing about the nonce. An
/// empty or missing nonce never matches.
fn same_nonce(expected: &str, claimed: Option<&str>) -> bool {
    !expected.is_empty()
        && claimed.is_some_and(|claimed| Sha256::digest(claimed) == Sha256::digest(expected))
}

fn decode(part: &str) -> Result<Vec<u8>, Refusal> {
    URL_SAFE_NO_PAD.decode(part).map_err(|_| Refusal::Malformed)
}

/// Reads a JSON object. `serde` would also fill a struct from a JSON list,
/// which no JWT has.
fn decode_json<T: serde::de::DeserializeOwned>(part: &str) -> Result<T, Refusal> {
    let json = decode(part)?;
    if !json.trim_ascii_start().starts_with(b"{") {
        return Err(Refusal::Malformed);
    }
    serde_json::from_slice(&json).map_err(|_| Refusal::Malformed)
}

// They sign tokens with a real key, made for each run on the host.
#[cfg(all(test, not(target_arch = "wasm32")))]
pub(crate) mod tests;
