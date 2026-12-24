//! The tenant's signing keys as one isolate remembers them, and when it may
//! ask the tenant for them again. Kept free of the Workers runtime, like
//! [`crate::token`], so `cargo test` checks every rule natively;
//! `crate::webcrypto` does the fetching.
//!
//! What a caller sends never decides how often the tenant is asked
//! (PERF-107, PERF-402).

use crate::token::{self, Jwk, Rejection};

/// How long fetched keys are used before they are fetched again.
pub const KEYS_TTL_MS: u64 = 10 * 60 * 1000;

/// How long after asking the tenant a key ID it didn't publish is refused
/// without asking again. A key the tenant starts signing with sooner than
/// this after publishing it waits at most this long.
pub const UNKNOWN_KEY_WAIT_MS: u64 = 60 * 1000;

/// How long after a failed fetch, with no keys to fall back on, before the
/// tenant is asked again. Short, because nobody can sign in meanwhile.
pub const FAILED_FETCH_WAIT_MS: u64 = 5 * 1000;

/// How long a fetch of the keys may take (PERF-401).
pub const FETCH_TIMEOUT_MS: u32 = 3 * 1000;

/// What to do about a key ID.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Lookup {
    /// The tenant published this key.
    Found(Jwk),
    /// Ask the tenant for its keys, then look again.
    Fetch,
    /// Answer with this, without asking the tenant.
    Refused(Rejection),
}

/// The tenant's keys and when it was asked for them. Every time is in
/// milliseconds since the Unix epoch.
#[derive(Debug, Default)]
pub struct KeyCache {
    keys: Vec<Jwk>,
    /// When `keys` arrived.
    fetched_at: Option<u64>,
    /// When the tenant was last asked, whatever it answered.
    asked_at: Option<u64>,
    /// When the last fetch failed, until one works.
    failed_at: Option<u64>,
}

/// Whether `at` was less than `wait` ago.
fn within(at: Option<u64>, wait: u64, now: u64) -> bool {
    at.is_some_and(|at| now.saturating_sub(at) < wait)
}

impl KeyCache {
    /// An isolate that hasn't asked the tenant yet.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            keys: Vec::new(),
            fetched_at: None,
            asked_at: None,
            failed_at: None,
        }
    }

    /// The key `kid`, or whether the tenant may be asked for it at `now`.
    #[must_use]
    pub fn look_up(&self, kid: &str, now: u64) -> Lookup {
        if within(self.fetched_at, KEYS_TTL_MS, now) {
            return match self.keys.iter().find(|key| key.kid == kid) {
                Some(key) => Lookup::Found(key.clone()),
                None if within(self.asked_at, UNKNOWN_KEY_WAIT_MS, now) => {
                    Lookup::Refused(Rejection::UnknownKey)
                }
                None => Lookup::Fetch,
            };
        }
        if within(self.failed_at, FAILED_FETCH_WAIT_MS, now) {
            return Lookup::Refused(Rejection::KeysUnavailable);
        }
        Lookup::Fetch
    }

    /// Notes that the tenant is being asked at `now`. Call it before the
    /// fetch, so requests that arrive during it don't ask as well.
    pub fn asking(&mut self, now: u64) {
        self.asked_at = Some(now);
    }

    /// Keeps what the tenant answered at `now`: the JWKS document, or
    /// `None` when the fetch failed. A failure keeps the keys it had.
    ///
    /// # Errors
    ///
    /// [`Rejection::KeysUnavailable`] when the fetch failed or the answer
    /// isn't a JWKS.
    pub fn answered(&mut self, jwks: Option<&str>, now: u64) -> Result<(), Rejection> {
        let keys = jwks
            .ok_or(Rejection::KeysUnavailable)
            .and_then(token::rsa_keys);
        match keys {
            Ok(keys) => {
                self.keys = keys;
                self.fetched_at = Some(now);
                self.failed_at = None;
                Ok(())
            }
            Err(why) => {
                self.failed_at = Some(now);
                Err(why)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const NOW: u64 = 1_800_000_000_000;

    fn jwks(kids: &[&str]) -> String {
        let keys: Vec<_> = kids
            .iter()
            .map(|kid| json!({"kid": kid, "kty": "RSA", "n": "bW9k", "e": "AQAB"}))
            .collect();
        json!({ "keys": keys }).to_string()
    }

    /// An isolate that fetched `kids` at `NOW`.
    fn holding(kids: &[&str]) -> KeyCache {
        let mut cache = KeyCache::new();
        cache.asking(NOW);
        assert_eq!(cache.answered(Some(&jwks(kids)), NOW), Ok(()));
        cache
    }

    fn found(lookup: &Lookup) -> bool {
        matches!(lookup, Lookup::Found(_))
    }

    #[test]
    fn a_new_isolate_asks_even_while_another_request_is_asking() {
        let mut cache = KeyCache::new();
        assert_eq!(cache.look_up("k1", NOW), Lookup::Fetch);
        // An app's first page sends several requests at once: none of them
        // is refused just because the first is still fetching.
        cache.asking(NOW);
        assert_eq!(cache.look_up("k1", NOW), Lookup::Fetch);
    }

    #[test]
    fn a_published_key_is_reused_until_the_keys_are_stale() {
        let cache = holding(&["k1", "k2"]);
        assert!(found(&cache.look_up("k1", NOW)));
        assert!(found(&cache.look_up("k2", NOW + KEYS_TTL_MS - 1)));
        assert_eq!(cache.look_up("k1", NOW + KEYS_TTL_MS), Lookup::Fetch);
    }

    #[test]
    fn unknown_key_ids_ask_the_tenant_at_most_once_a_minute() {
        let mut cache = holding(&["k1"]);
        let refused = Lookup::Refused(Rejection::UnknownKey);
        assert_eq!(cache.look_up("x", NOW), refused);
        // Nine minutes (the keys stay fresh) of ten new key IDs a second.
        let mut fetches = 0;
        for tick in 0..9 * 60 * 10 {
            let now = NOW + tick * 100;
            if cache.look_up(&format!("x{tick}"), now) == Lookup::Fetch {
                fetches += 1;
                cache.asking(now);
                assert_eq!(cache.answered(Some(&jwks(&["k1"])), now), Ok(()));
            }
            assert!(found(&cache.look_up("k1", now)));
        }
        assert_eq!(fetches, 8);
    }

    #[test]
    fn a_fetch_for_an_unknown_key_that_is_running_or_failed_counts() {
        let mut cache = holding(&["k1"]);
        let later = NOW + UNKNOWN_KEY_WAIT_MS;
        assert_eq!(cache.look_up("x", later), Lookup::Fetch);
        cache.asking(later);
        let refused = Lookup::Refused(Rejection::UnknownKey);
        assert_eq!(cache.look_up("y", later), refused);
        assert!(cache.answered(None, later + 1).is_err());
        assert_eq!(
            cache.look_up("y", later + FAILED_FETCH_WAIT_MS + 1),
            refused
        );
        // The keys it had still let people in.
        assert!(found(&cache.look_up("k1", later + 1)));
    }

    #[test]
    fn a_rotated_key_is_picked_up_within_a_minute() {
        let mut cache = holding(&["k1"]);
        let later = NOW + UNKNOWN_KEY_WAIT_MS;
        assert_eq!(cache.look_up("k2", later), Lookup::Fetch);
        cache.asking(later);
        assert_eq!(cache.answered(Some(&jwks(&["k1", "k2"])), later), Ok(()));
        assert!(found(&cache.look_up("k2", later)));
    }

    #[test]
    fn a_failed_fetch_with_no_keys_waits_a_little_before_the_next() {
        // A tenant that can't be reached, and one whose answer isn't a JWKS.
        for answer in [None, Some("<html>")] {
            let mut cache = KeyCache::new();
            cache.asking(NOW);
            assert_eq!(
                cache.answered(answer, NOW),
                Err(Rejection::KeysUnavailable),
                "{answer:?}"
            );
            assert_eq!(
                cache.look_up("k1", NOW + FAILED_FETCH_WAIT_MS - 1),
                Lookup::Refused(Rejection::KeysUnavailable)
            );
            let later = NOW + FAILED_FETCH_WAIT_MS;
            assert_eq!(cache.look_up("k1", later), Lookup::Fetch);
            cache.asking(later);
            assert_eq!(cache.answered(Some(&jwks(&["k1"])), later), Ok(()));
            assert!(found(&cache.look_up("k1", later)));
        }
    }
}
