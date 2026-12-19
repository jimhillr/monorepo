//! The site pass: `v1.<payload>.<tag>`, both parts base64url without
//! padding. The payload is `{"v":1,"aud":..,"scope":"site","exp":..,"id":..}`
//! and the tag is HMAC-SHA-256 over `v1.<payload>` under a 256-bit key that
//! only the API Worker holds. A 256-bit MAC is post-quantum safe (security
//! rule 6), and the Worker that signs is the one that checks, so no one else
//! needs a key.
//!
//! The pass names nothing about the person: `id` is 128 random bits, used
//! only as a rate-limit key while the pass lives (15 minutes).

use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD as B64;
use hmac::{Hmac, KeyInit, Mac};
use serde::{Deserialize, Serialize};
use sha2::Sha256;

type HmacSha256 = Hmac<Sha256>;

/// How long a pass lives, in seconds.
pub const LIFETIME_SECONDS: u64 = 15 * 60;
/// The only scope a site pass has.
pub const SCOPE_SITE: &str = "site";
/// The token's version prefix.
const PREFIX: &str = "v1";
/// A clock a little behind ours still accepts a fresh pass.
const SKEW_SECONDS: u64 = 60;
/// A token longer than this is refused before any decoding.
const MAX_TOKEN_LEN: usize = 512;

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
    /// The API host it is for, such as `bear-down-live.jimhillr.com`.
    pub aud: String,
    pub scope: String,
    /// Expiry, seconds since 1970.
    pub exp: u64,
    /// 32 lowercase hex digits (128 random bits).
    pub id: String,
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
    /// Past its expiry.
    Expired,
    /// Expires further ahead than a pass ever lives.
    TooLong,
}

/// Mints a pass for `aud` at `now`, with the 16 random bytes `id`.
#[must_use]
pub fn mint(key: &Key, aud: &str, now: u64, id: [u8; 16]) -> (String, Pass) {
    let pass = Pass {
        v: 1,
        aud: aud.to_string(),
        scope: SCOPE_SITE.to_string(),
        exp: now + LIFETIME_SECONDS,
        id: hex(&id),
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
/// audience and the clock. The tag is compared in constant time.
///
/// # Errors
///
/// A [`PassError`] saying why the token is not a valid pass now.
pub fn check(token: &str, keys: &[Key], aud: &str, now: u64) -> Result<Pass, PassError> {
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
    let tagged = keys.iter().any(|key| {
        let mut mac = key.mac();
        mac.update(signed.as_bytes());
        mac.verify_slice(&tag).is_ok()
    });
    if !tagged {
        return Err(PassError::BadTag);
    }
    let json = B64.decode(payload).map_err(|_| PassError::Malformed)?;
    let pass: Pass = serde_json::from_slice(&json).map_err(|_| PassError::BadPayload)?;
    if pass.v != 1 || pass.scope != SCOPE_SITE || !is_id(&pass.id) {
        return Err(PassError::BadPayload);
    }
    if pass.aud != aud {
        return Err(PassError::WrongAudience);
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

    const AUD: &str = "bear-down-live.jimhillr.com";
    const NOW: u64 = 1_765_645_200;

    fn key(n: u8) -> Key {
        Key([n; 32])
    }

    fn token(now: u64) -> String {
        mint(&key(1), AUD, now, [7; 16]).0
    }

    #[test]
    fn a_fresh_pass_checks() -> Result<(), PassError> {
        let (t, minted) = mint(&key(1), AUD, NOW, [0xab; 16]);
        assert!(t.starts_with("v1."));
        let pass = check(&t, &[key(1)], AUD, NOW + 1)?;
        assert_eq!(pass, minted);
        assert_eq!(pass.exp, NOW + LIFETIME_SECONDS);
        assert_eq!(pass.id, "ab".repeat(16));
        assert_eq!(pass.scope, "site");
        Ok(())
    }

    #[test]
    fn it_expires_after_15_minutes() {
        let t = token(NOW);
        assert!(check(&t, &[key(1)], AUD, NOW + LIFETIME_SECONDS - 1).is_ok());
        assert_eq!(
            check(&t, &[key(1)], AUD, NOW + LIFETIME_SECONDS),
            Err(PassError::Expired)
        );
    }

    #[test]
    fn a_pass_minted_ahead_of_our_clock_is_refused_past_the_skew() {
        let t = token(NOW + 3600);
        assert_eq!(check(&t, &[key(1)], AUD, NOW), Err(PassError::TooLong));
        assert!(check(&token(NOW + 30), &[key(1)], AUD, NOW).is_ok());
    }

    #[test]
    fn another_apis_pass_is_refused() {
        let (t, _) = mint(&key(1), "api.cookbook.jimhillr.com", NOW, [1; 16]);
        assert_eq!(
            check(&t, &[key(1)], AUD, NOW),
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
        };
        parts[1] = B64.encode(serde_json::to_vec(&forged)?);
        assert_eq!(
            check(&parts.join("."), &[key(1)], AUD, NOW),
            Err(PassError::BadTag)
        );
        let mut tag = B64.decode(t.rsplit('.').next().ok_or("no tag")?)?;
        tag[0] ^= 1;
        let (head, _) = t.rsplit_once('.').ok_or("no tag")?;
        let bad = format!("{head}.{}", B64.encode(tag));
        assert_eq!(check(&bad, &[key(1)], AUD, NOW), Err(PassError::BadTag));
        Ok(())
    }

    #[test]
    fn the_previous_key_still_checks_and_an_unknown_one_does_not() {
        let t = token(NOW);
        assert!(check(&t, &[key(2), key(1)], AUD, NOW).is_ok());
        assert_eq!(check(&t, &[key(2)], AUD, NOW), Err(PassError::BadTag));
        assert_eq!(check(&t, &[], AUD, NOW), Err(PassError::BadTag));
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
                check(t, &[key(1)], AUD, NOW),
                Err(PassError::Malformed),
                "{t}"
            );
        }
    }

    #[test]
    fn a_tagged_payload_that_isnt_a_site_pass_is_refused() {
        let signed = format!(
            "v1.{}",
            B64.encode(br#"{"v":1,"aud":"x","scope":"admin","exp":1,"id":"z"}"#)
        );
        let mut mac = key(1).mac();
        mac.update(signed.as_bytes());
        let t = format!("{signed}.{}", B64.encode(mac.finalize().into_bytes()));
        assert_eq!(check(&t, &[key(1)], AUD, NOW), Err(PassError::BadPayload));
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
