//! The site pass: `v1.<payload>.<tag>`, both parts base64url without
//! padding. The payload is
//! `{"v":1,"aud":..,"scope":"site","exp":..,"id":..,"cb":..}` and the tag is
//! HMAC-SHA-256 over `v1.<payload>` under a 256-bit key that
//! only the API Worker holds. A 256-bit MAC is post-quantum safe (security
//! rule 6), and the Worker that signs is the one that checks, so no one else
//! needs a key.
//!
//! A pass works only for the client that got it (cost decision 0006 point
//! 2): `cb` is the first 8 bytes of HMAC-SHA-256, under the pass key, over
//! the caller's [`Client`], so a pass earned at one address can't be spent
//! from another. Without the key it can't be turned back into the address.
//! `id` is 128 random bits, used only as a rate-limit key while the pass
//! lives (12 hours).

use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD as B64;
use hmac::{Hmac, KeyInit, Mac};
use serde::{Deserialize, Serialize};
use sha2::Sha256;

use crate::client::Client;

type HmacSha256 = Hmac<Sha256>;

/// How long a pass lives, in seconds. A browser keeps its pass, so a person
/// passes Turnstile once a day on a network, not on every visit (cost
/// decision 0006, amendment 2026-12-26). An API that rotates its keys must
/// keep the old one at least this long.
pub const LIFETIME_SECONDS: u64 = 12 * 3_600;
/// The only scope a site pass has.
pub const SCOPE_SITE: &str = "site";
/// The token's version prefix.
const PREFIX: &str = "v1";
/// A clock a little behind ours still accepts a fresh pass.
const SKEW_SECONDS: u64 = 60;
/// A token longer than this is refused before any decoding.
const MAX_TOKEN_LEN: usize = 512;
/// What the client hash is over, before the client. No pass tag is over a
/// text that starts like this, so one can never stand in for the other.
const CLIENT_LABEL: &[u8] = b"jimhillr-client:";
/// How much of the client hash a pass carries, in bytes.
const CLIENT_LEN: usize = 8;

/// A 256-bit pass key. It never prints.
#[derive(Clone, PartialEq, Eq)]
pub struct Key([u8; 32]);

impl Key {
    /// A key from exactly 32 bytes (from the platform's random source).
    #[must_use]
    pub fn from_bytes(bytes: &[u8]) -> Option<Self> {
        <[u8; 32]>::try_from(bytes).ok().map(Self)
    }

    /// The key as base64url, to store where only the Worker reads it.
    #[must_use]
    pub fn to_text(&self) -> String {
        B64.encode(self.0)
    }

    /// A key stored with [`Key::to_text`].
    #[must_use]
    pub fn from_text(text: &str) -> Option<Self> {
        Self::from_bytes(&B64.decode(text.trim()).ok()?)
    }

    fn mac(&self) -> HmacSha256 {
        // HMAC takes a key of any length, so this never fails.
        <HmacSha256 as KeyInit>::new_from_slice(&self.0).unwrap_or_else(|_| unreachable!())
    }

    /// The MAC over `client` that a pass's `cb` is cut from.
    fn client_mac(&self, client: &Client) -> HmacSha256 {
        let mut mac = self.mac();
        mac.update(CLIENT_LABEL);
        mac.update(client.as_bytes());
        mac
    }
}

impl std::fmt::Debug for Key {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Key(..)")
    }
}

/// What a valid pass says.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pass {
    pub v: u8,
    /// The API host it is for, such as `api.bear-down.jimhillr.com`.
    pub aud: String,
    pub scope: String,
    /// Expiry, seconds since 1970.
    pub exp: u64,
    /// 32 lowercase hex digits (128 random bits).
    pub id: String,
    /// The client it is for: 8 bytes of a keyed hash, base64url.
    pub cb: String,
}

/// Why a token is not a valid pass. The answer to the caller is the same
/// `site_only` for each; the kind is for tests and counters.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PassError {
    /// Not `v1.<payload>.<tag>`, or not base64url, or too long.
    Malformed,
    /// No key made this tag.
    BadTag,
    /// The payload isn't a v1 site pass.
    BadPayload,
    /// For another API host.
    WrongAudience,
    /// Minted for another client.
    WrongClient,
    /// Past its expiry.
    Expired,
    /// Expires further ahead than a pass ever lives.
    TooLong,
}

/// Mints a pass for `client` to call `aud` at `now`, with the 16
/// random bytes `id`.
#[must_use]
pub fn mint(key: &Key, aud: &str, client: &Client, now: u64, id: [u8; 16]) -> (String, Pass) {
    let pass = Pass {
        v: 1,
        aud: aud.to_string(),
        scope: SCOPE_SITE.to_string(),
        exp: now + LIFETIME_SECONDS,
        id: hex(&id),
        cb: B64.encode(&key.client_mac(client).finalize().into_bytes()[..CLIENT_LEN]),
    };
    // A struct of strings and numbers always serializes.
    let json = serde_json::to_vec(&pass).unwrap_or_default();
    let signed = format!("{PREFIX}.{}", B64.encode(json));
    let mut mac = key.mac();
    mac.update(signed.as_bytes());
    let tag = B64.encode(mac.finalize().into_bytes());
    (format!("{signed}.{tag}"), pass)
}

/// Checks a token against each key (current first, then previous), the
/// audience, the caller's client and the clock. The tag and
/// the client are compared in constant time.
///
/// # Errors
///
/// A [`PassError`] saying why the token is not a valid pass now.
pub fn check(
    token: &str,
    keys: &[Key],
    aud: &str,
    client: &Client,
    now: u64,
) -> Result<Pass, PassError> {
    if token.len() > MAX_TOKEN_LEN {
        return Err(PassError::Malformed);
    }
    let mut parts = token.split('.');
    let (Some(PREFIX), Some(payload), Some(tag), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return Err(PassError::Malformed);
    };
    let tag = B64.decode(tag).map_err(|_| PassError::Malformed)?;
    let signed = &token[..PREFIX.len() + 1 + payload.len()];
    let tagged_by = keys.iter().find(|key| {
        let mut mac = key.mac();
        mac.update(signed.as_bytes());
        mac.verify_slice(&tag).is_ok()
    });
    let Some(key) = tagged_by else {
        return Err(PassError::BadTag);
    };
    let json = B64.decode(payload).map_err(|_| PassError::Malformed)?;
    let pass: Pass = serde_json::from_slice(&json).map_err(|_| PassError::BadPayload)?;
    if pass.v != 1 || pass.scope != SCOPE_SITE || !is_id(&pass.id) {
        return Err(PassError::BadPayload);
    }
    if pass.aud != aud {
        return Err(PassError::WrongAudience);
    }
    let cb = B64.decode(&pass.cb).map_err(|_| PassError::BadPayload)?;
    if cb.len() != CLIENT_LEN || key.client_mac(client).verify_truncated_left(&cb).is_err() {
        return Err(PassError::WrongClient);
    }
    if pass.exp <= now {
        return Err(PassError::Expired);
    }
    if pass.exp > now + LIFETIME_SECONDS + SKEW_SECONDS {
        return Err(PassError::TooLong);
    }
    Ok(pass)
}

fn is_id(id: &str) -> bool {
    id.len() == 32 && id.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write as _;
    bytes.iter().fold(String::new(), |mut s, b| {
        let _ = write!(s, "{b:02x}");
        s
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const AUD: &str = "api.bear-down.jimhillr.com";
    const NOW: u64 = 1_765_645_200;

    fn key(n: u8) -> Key {
        Key([n; 32])
    }

    fn home() -> Client {
        Client::of(Some("203.0.113.9"))
    }

    fn token(now: u64) -> String {
        mint(&key(1), AUD, &home(), now, [7; 16]).0
    }

    #[test]
    fn a_fresh_pass_checks() -> Result<(), PassError> {
        let (t, minted) = mint(&key(1), AUD, &home(), NOW, [0xab; 16]);
        assert!(t.starts_with("v1."));
        let pass = check(&t, &[key(1)], AUD, &home(), NOW + 1)?;
        assert_eq!(pass, minted);
        assert_eq!(pass.exp, NOW + LIFETIME_SECONDS);
        assert_eq!(pass.id, "ab".repeat(16));
        assert_eq!(pass.scope, "site");
        Ok(())
    }

    #[test]
    fn it_expires_after_12_hours() {
        let t = token(NOW);
        assert!(check(&t, &[key(1)], AUD, &home(), NOW + LIFETIME_SECONDS - 1).is_ok());
        assert_eq!(
            check(&t, &[key(1)], AUD, &home(), NOW + LIFETIME_SECONDS),
            Err(PassError::Expired)
        );
    }

    #[test]
    fn a_pass_minted_ahead_of_our_clock_is_refused_past_the_skew() {
        let t = token(NOW + 3600);
        assert_eq!(
            check(&t, &[key(1)], AUD, &home(), NOW),
            Err(PassError::TooLong)
        );
        assert!(check(&token(NOW + 30), &[key(1)], AUD, &home(), NOW).is_ok());
    }

    #[test]
    fn a_pass_works_only_for_the_client_that_got_it() {
        let t = token(NOW);
        for ip in [Some("198.51.100.4"), Some("2001:db8:1:2::1"), None] {
            assert_eq!(
                check(&t, &[key(1)], AUD, &Client::of(ip), NOW),
                Err(PassError::WrongClient),
                "{ip:?}"
            );
        }
        let phone = |ip| Client::of(Some(ip));
        let (t, _) = mint(&key(1), AUD, &phone("2001:db8:1:2:a::1"), NOW, [7; 16]);
        assert!(check(&t, &[key(1)], AUD, &phone("2001:db8:1:2:b::9"), NOW).is_ok());
        assert!(check(&t, &[key(1)], AUD, &phone("2001:db8:1:3::1"), NOW).is_err());
    }

    #[test]
    fn the_client_hash_is_keyed_and_shows_no_address() {
        let (t, one) = mint(&key(1), AUD, &home(), NOW, [7; 16]);
        let (_, two) = mint(&key(2), AUD, &home(), NOW, [7; 16]);
        assert_ne!(one.cb, two.cb, "a new key each day gives a new hash");
        assert_eq!(B64.decode(&one.cb).map(|b| b.len()), Ok(CLIENT_LEN));
        let payload = t.split('.').nth(1).and_then(|p| B64.decode(p).ok());
        let payload = String::from_utf8(payload.unwrap_or_default()).unwrap_or_default();
        assert!(payload.contains("\"cb\""), "{payload}");
        assert!(!payload.contains("203.0.113.9"), "{payload}");
    }

    /// A tagged pass whose `cb` is missing, cut short or not base64url is
    /// refused, so a short hash can never match by luck.
    #[test]
    fn a_missing_or_short_client_hash_is_refused() {
        let tagged = |cb: &str| {
            let json = format!(
                r#"{{"v":1,"aud":"{AUD}","scope":"site","exp":{},"id":"{}"{cb}}}"#,
                NOW + 60,
                "0".repeat(32)
            );
            let signed = format!("v1.{}", B64.encode(json));
            let mut mac = key(1).mac();
            mac.update(signed.as_bytes());
            format!("{signed}.{}", B64.encode(mac.finalize().into_bytes()))
        };
        let checked = |cb: &str| check(&tagged(cb), &[key(1)], AUD, &home(), NOW);
        assert_eq!(checked(""), Err(PassError::BadPayload));
        assert_eq!(checked(r#","cb":"!""#), Err(PassError::BadPayload));
        assert_eq!(checked(r#","cb":"""#), Err(PassError::WrongClient));
        let (_, good) = mint(&key(1), AUD, &home(), NOW, [0; 16]);
        assert!(checked(&format!(r#","cb":"{}""#, good.cb)).is_ok());
        let byte = B64.decode(&good.cb).map(|b| B64.encode(&b[..1]));
        let byte = byte.unwrap_or_default();
        assert_eq!(
            checked(&format!(r#","cb":"{byte}""#)),
            Err(PassError::WrongClient)
        );
    }

    #[test]
    fn another_apis_pass_is_refused() {
        let (t, _) = mint(&key(1), "api.cookbook.jimhillr.com", &home(), NOW, [1; 16]);
        assert_eq!(
            check(&t, &[key(1)], AUD, &home(), NOW),
            Err(PassError::WrongAudience)
        );
    }

    #[test]
    fn a_tampered_payload_or_tag_is_refused() -> Result<(), Box<dyn std::error::Error>> {
        let t = token(NOW);
        let mut parts: Vec<String> = t.split('.').map(String::from).collect();
        // Swap in a payload with a later expiry, keeping the old tag.
        let forged = Pass {
            v: 1,
            aud: AUD.into(),
            scope: "site".into(),
            exp: NOW + LIFETIME_SECONDS,
            id: "0".repeat(32),
            cb: B64.encode([0; 8]),
        };
        parts[1] = B64.encode(serde_json::to_vec(&forged)?);
        assert_eq!(
            check(&parts.join("."), &[key(1)], AUD, &home(), NOW),
            Err(PassError::BadTag)
        );
        let mut tag = B64.decode(t.rsplit('.').next().ok_or("no tag")?)?;
        tag[0] ^= 1;
        let (head, _) = t.rsplit_once('.').ok_or("no tag")?;
        let bad = format!("{head}.{}", B64.encode(tag));
        assert_eq!(
            check(&bad, &[key(1)], AUD, &home(), NOW),
            Err(PassError::BadTag)
        );
        Ok(())
    }

    #[test]
    fn the_previous_key_still_checks_and_an_unknown_one_does_not() {
        let t = token(NOW);
        assert!(check(&t, &[key(2), key(1)], AUD, &home(), NOW).is_ok());
        assert_eq!(
            check(&t, &[key(2)], AUD, &home(), NOW),
            Err(PassError::BadTag)
        );
        assert_eq!(check(&t, &[], AUD, &home(), NOW), Err(PassError::BadTag));
    }

    #[test]
    fn garbage_is_malformed() {
        for t in [
            "",
            "v1",
            "v1.a",
            "v2.a.b",
            "v1.a.b.c",
            "v1.a.!!",
            &"v1.".repeat(300),
        ] {
            assert_eq!(
                check(t, &[key(1)], AUD, &home(), NOW),
                Err(PassError::Malformed),
                "{t}"
            );
        }
    }

    #[test]
    fn a_tagged_payload_that_isnt_a_site_pass_is_refused() {
        let signed = format!(
            "v1.{}",
            B64.encode(br#"{"v":1,"aud":"x","scope":"admin","exp":1,"id":"z","cb":""}"#)
        );
        let mut mac = key(1).mac();
        mac.update(signed.as_bytes());
        let t = format!("{signed}.{}", B64.encode(mac.finalize().into_bytes()));
        assert_eq!(
            check(&t, &[key(1)], AUD, &home(), NOW),
            Err(PassError::BadPayload)
        );
    }

    #[test]
    fn keys_round_trip_and_never_print() {
        let k = key(9);
        assert_eq!(Key::from_text(&k.to_text()), Some(k.clone()));
        assert_eq!(format!("{k:?}"), "Key(..)");
        assert_eq!(Key::from_bytes(&[0; 31]), None);
        assert_eq!(Key::from_text("not base64!"), None);
    }
}
