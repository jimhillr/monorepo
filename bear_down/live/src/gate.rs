//! Who may read the scoreboard ([cost decision 0005](../../../cost/docs/decisions/0005-product-api-access-and-endpoint-revenue.md)).
//! BALLDONTLIE's terms forbid a substitute data feed, paid or free, so the
//! scores are for Bear Down's own page only (`site-only`, never 402): the page
//! proves it is a browser on the site with Turnstile, gets a 12-hour site
//! pass from `POST /v1/pass`, and sends it as `Authorization: Bearer` on
//! `GET /v1/live/scoreboard.json`. Plain Rust, so the rules are tested.
//!
//! The pass keys are made and kept by the `Scoreboard` Durable Object
//! ([`Keys`]), which signs each pass. The Worker in front checks passes
//! itself with a copy of the keys it reads from the object at most once a
//! minute and holds in memory only ([`KeyCache`]), so a call with no valid
//! pass costs no Durable Object request (cost decision 0006 point 6). No
//! person, workflow or secret store ever holds a key. A new key is made each
//! day and the old one kept a day, and a new key signs nothing until every
//! copy has it, so a pass never fails at the switch.

use std::collections::HashMap;

use pay_gate::pass::Key;
use serde::{Deserialize, Serialize};

/// A new pass key after this many seconds.
pub const KEY_EVERY: u64 = 86_400;
/// The Worker reads the keys again once its copy is this old, in seconds.
pub const KEYS_FRESH: u64 = 60;
/// A copy of the keys this old is never used, in seconds; and a new key
/// starts signing only once it is this old, so every copy in use has it.
pub const KEYS_STALE: u64 = 120;
/// Calls one pass may make in [`WINDOW`] seconds. The page asks every 15
/// seconds at most (4 a minute); 6 leaves room for a reload, and no more
/// (Jim, 2026-12-23: just above what the page needs).
pub const CALLS_PER_WINDOW: u32 = 6;
/// The rate-limit window, in seconds.
pub const WINDOW: u64 = 60;

/// Whether the old open address, `/live/scoreboard.json`, still answers
/// without a pass: the `LEGACY_OPEN` var is exactly `true`. Anything else
/// closes it, so a typo fails closed.
#[must_use]
pub fn legacy_open(var: &str) -> bool {
    var == "true"
}

/// The pass keys, as the Durable Object stores them (base64url text).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Keys {
    pub current: String,
    #[serde(default)]
    pub previous: String,
    /// When `current` was made, seconds since 1970.
    pub made_at: u64,
}

impl Keys {
    /// Whether a new key is due at `now` (or there is none).
    #[must_use]
    pub fn due(&self, now: u64) -> bool {
        Key::from_text(&self.current).is_none() || now >= self.made_at + KEY_EVERY
    }

    /// Makes `fresh` the current key and keeps the current one as previous.
    #[must_use]
    pub fn rotate(&self, fresh: &Key, now: u64) -> Self {
        Self {
            current: fresh.to_text(),
            previous: self.current.clone(),
            made_at: now,
        }
    }

    /// The keys a pass may be checked against, current first.
    #[must_use]
    pub fn usable(&self) -> Vec<Key> {
        [&self.current, &self.previous]
            .into_iter()
            .filter_map(|t| Key::from_text(t))
            .collect()
    }

    /// The key that signs new passes at `now`: the current one, or for its
    /// first [`KEYS_STALE`] seconds the previous one, which every Worker's
    /// copy of the keys already has.
    #[must_use]
    pub fn signing(&self, now: u64) -> Option<Key> {
        let current = Key::from_text(&self.current);
        if now < self.made_at + KEYS_STALE {
            Key::from_text(&self.previous).or(current)
        } else {
            current
        }
    }
}

/// The Worker's own copy of the pass keys, in memory only.
#[derive(Debug, Default)]
pub struct KeyCache {
    keys: Vec<Key>,
    read_at: u64,
    asked_at: u64,
}

impl KeyCache {
    /// The keys to check a pass with at `now`, or `None` when the caller
    /// must read them from the Durable Object and [`Self::put`] them. While
    /// one call refreshes a copy that is due, the others go on with it.
    pub fn get(&mut self, now: u64) -> Option<Vec<Key>> {
        let age = now.saturating_sub(self.read_at);
        if self.keys.is_empty() || age >= KEYS_STALE {
            return None;
        }
        if age >= KEYS_FRESH && now >= self.asked_at + KEYS_FRESH {
            self.asked_at = now;
            return None;
        }
        Some(self.keys.clone())
    }

    /// Keeps the keys asked for at `now`.
    pub fn put(&mut self, keys: Vec<Key>, now: u64) {
        *self = Self {
            keys,
            read_at: now,
            asked_at: now,
        };
    }
}

/// A per-pass call counter, kept in the Durable Object's memory only (never
/// stored, never logged). A pass id is random and lives 12 hours, and the
/// map drops it with its window, so the
/// map holds nothing about anyone.
#[derive(Debug, Default)]
pub struct Limiter {
    seen: HashMap<String, (u64, u32)>,
}

impl Limiter {
    /// Counts one call by pass `id` at `now`; `false` once it has made
    /// [`CALLS_PER_WINDOW`] calls in the current window.
    pub fn allow(&mut self, id: &str, now: u64) -> bool {
        let window = now / WINDOW;
        if self.seen.len() > 10_000 {
            self.seen.retain(|_, (w, _)| *w == window);
        }
        let entry = self.seen.entry(id.to_string()).or_insert((window, 0));
        if entry.0 != window {
            *entry = (window, 0);
        }
        entry.1 += 1;
        entry.1 <= CALLS_PER_WINDOW
    }
}

#[cfg(test)]
mod tests {
    use pay_gate::client::Client;

    use super::*;

    fn key(n: u8) -> Key {
        Key::from_bytes(&[n; 32]).unwrap_or_else(|| unreachable!())
    }

    #[test]
    fn only_exactly_true_keeps_the_old_address_open() {
        assert!(legacy_open("true"));
        for v in ["", "false", "TRUE", "yes", "true "] {
            assert!(!legacy_open(v), "{v}");
        }
    }

    #[test]
    fn keys_rotate_daily_and_keep_the_previous_one() {
        let none = Keys::default();
        assert!(none.due(0));
        assert_eq!(none.usable(), Vec::<Key>::new());
        let first = none.rotate(&key(1), 100);
        assert!(!first.due(100 + KEY_EVERY - 1));
        assert!(first.due(100 + KEY_EVERY));
        assert_eq!(first.usable(), vec![key(1)]);
        let second = first.rotate(&key(2), 100 + KEY_EVERY);
        assert_eq!(second.usable(), vec![key(2), key(1)]);
        assert_eq!(second.signing(100 + 2 * KEY_EVERY - 1), Some(key(2)));
        let third = second.rotate(&key(3), 100 + 2 * KEY_EVERY);
        assert_eq!(third.usable(), vec![key(3), key(2)]);
    }

    #[test]
    fn a_pass_made_with_yesterdays_key_still_checks_after_the_switch() {
        let client = Client::of(Some("203.0.113.9"));
        let keys = Keys::default().rotate(&key(1), 0);
        let (token, _) = pay_gate::pass::mint(
            &keys
                .signing(KEY_EVERY - 10)
                .unwrap_or_else(|| unreachable!()),
            "a",
            &client,
            KEY_EVERY - 10,
            [3; 16],
        );
        let keys = keys.rotate(&key(2), KEY_EVERY);
        assert!(
            pay_gate::pass::check(&token, &keys.usable(), "a", &client, KEY_EVERY + 60).is_ok()
        );
    }

    /// The old key is dropped at the next switch, a day after it stopped
    /// signing, so it outlives every pass it signed.
    #[test]
    fn a_pass_signed_at_the_last_moment_lives_its_whole_life() {
        let first = Keys::default().rotate(&key(1), 0);
        let second = first.rotate(&key(2), KEY_EVERY);
        let last_signed = KEY_EVERY + KEYS_STALE - 1;
        assert_eq!(second.signing(last_signed), Some(key(1)));
        let dies = last_signed + pay_gate::pass::LIFETIME_SECONDS;
        assert!(!second.due(dies));
        assert!(second.usable().contains(&key(1)));
    }

    #[test]
    fn a_new_key_signs_only_once_every_copy_has_it() {
        let first = Keys::default().rotate(&key(1), 0);
        assert_eq!(first.signing(0), Some(key(1)), "the first key has no other");
        // The Worker reads the keys just before the daily switch.
        let mut copy = KeyCache::default();
        copy.put(first.usable(), KEY_EVERY - 1);
        let second = first.rotate(&key(2), KEY_EVERY);
        for now in KEY_EVERY..KEY_EVERY + 2 * KEYS_STALE {
            let signing = second.signing(now).unwrap_or_else(|| unreachable!());
            // Its old copy, for as long as it may use it, knows the signer.
            if let Some(keys) = copy.get(now) {
                assert!(keys.contains(&signing), "{now}");
            }
        }
        assert_eq!(second.signing(KEY_EVERY + KEYS_STALE), Some(key(2)));
    }

    #[test]
    fn the_worker_asks_for_the_keys_at_most_once_a_minute() {
        let mut copy = KeyCache::default();
        assert_eq!(copy.get(1_000), None, "nothing read yet");
        copy.put(vec![key(1)], 1_000);
        let mut asked = 0;
        for call in 0..600 {
            // Ten calls a second for a minute, junk passes or not.
            if copy.get(1_000 + call / 10).is_none() {
                asked += 1;
            }
        }
        assert_eq!(asked, 0);
        assert_eq!(copy.get(1_060), None, "one call refreshes it");
        assert_eq!(copy.get(1_060), Some(vec![key(1)]), "the rest go on");
        copy.put(vec![key(2), key(1)], 1_060);
        assert_eq!(copy.get(1_061), Some(vec![key(2), key(1)]));
        assert_eq!(copy.get(1_060 + KEYS_STALE), None, "too old to use");
    }

    #[test]
    fn each_pass_gets_six_calls_a_minute() {
        let mut l = Limiter::default();
        for _ in 0..CALLS_PER_WINDOW {
            assert!(l.allow("a", 120));
        }
        assert!(!l.allow("a", 130));
        assert!(l.allow("b", 130), "another pass has its own count");
        assert!(l.allow("a", 180), "a new minute starts again");
    }
}
