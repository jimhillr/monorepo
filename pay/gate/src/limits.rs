//! What one client may have
//! ([cost decision 0006](../../../cost/docs/decisions/0006-site-only-apis-bounded-per-client.md)
//! points 1 and 3). A site pass is cheap to get, so a per-pass limit alone
//! lets a script with a handful of passes spend what every visitor shares.
//! These counts are per client instead, with the [`Limits`] each product
//! sizes just above what its own page needs.
//!
//! The address is never kept: the counts are keyed by the first 16 bytes of
//! SHA-256(salt, client), in memory only, with a random salt made each UTC
//! day and never stored, so yesterday's counts can't be matched to today's
//! and nothing survives the process that holds them.
//!
//! A client may also have a few answers with no pass at all, so the first
//! answer on a page never waits for a visitor check
//! ([cost decision 0007](../../../cost/docs/decisions/0007-first-answer-before-the-visitor-check.md)):
//! [`Clients::unchecked`].

use std::collections::HashMap;

use sha2::{Digest, Sha256};

use crate::client::Client;

const MINUTE: u64 = 60;
const HOUR: u64 = 3_600;
const DAY: u64 = 86_400;

/// One API's limits for one client.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    /// Reads a minute; past it the client is told to slow down.
    pub reads_per_minute: u32,
    /// Reads a UTC day; past it the client is done until midnight UTC.
    pub reads_per_day: u32,
    /// New site passes an hour.
    pub passes_per_hour: u32,
    /// Pushed connections a client may open in an hour (`Clients::connect`).
    pub connects_per_hour: u32,
    /// Answers without a pass in an hour (`Clients::unchecked`); 0 for an
    /// API whose every answer needs one.
    pub unchecked_per_hour: u32,
    /// Answers without a pass in a UTC day.
    pub unchecked_per_day: u32,
    /// The most clients counted at once, which bounds the memory. Past it a
    /// new client with a pass is served uncounted: reaching it takes a
    /// botnet, not a script, and the product's own breaker still holds. One
    /// without a pass is refused.
    pub max_clients: usize,
}

/// What one read by a client may have.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Share {
    /// Within its share: serve it.
    Serve,
    /// Too fast: `429 slow_down`.
    SlowDown,
    /// Its share of the day is spent, until midnight UTC.
    DayDone,
}

/// A client's counts for the day.
#[derive(Debug, Clone, Copy, Default)]
struct Count {
    served: u32,
    reads: u32,
    /// Minutes since 1970 that `reads` is for.
    read_minute: u64,
    passes: u32,
    /// Hours since 1970 that `passes` is for.
    pass_hour: u64,
    connects: u32,
    /// Hours since 1970 that `connects` is for.
    connect_hour: u64,
    unchecked: u32,
    /// Hours since 1970 that `unchecked` is for.
    unchecked_hour: u64,
    unchecked_today: u32,
}

/// Every client's counts for one UTC day, in memory only.
#[derive(Debug)]
pub struct Clients {
    limits: Limits,
    /// Days since 1970 the counts and salt are for; `None` before the first.
    day: Option<u64>,
    salt: [u8; 32],
    seen: HashMap<[u8; 16], Count>,
}

impl Clients {
    /// No counts yet: [`Self::due`] until [`Self::start_day`].
    #[must_use]
    pub fn new(limits: Limits) -> Self {
        Self {
            limits,
            day: None,
            salt: [0; 32],
            seen: HashMap::new(),
        }
    }

    /// Whether a new UTC day has started at `now` (or none has yet), so
    /// the counts must be dropped and a fresh salt made.
    #[must_use]
    pub fn due(&self, now: u64) -> bool {
        self.day != Some(now / DAY)
    }

    /// Drops every count and starts the day of `now` with `salt`, 32 random
    /// bytes.
    pub fn start_day(&mut self, now: u64, salt: [u8; 32]) {
        self.day = Some(now / DAY);
        self.salt = salt;
        self.seen = HashMap::new();
    }

    fn tag(&self, client: &Client) -> [u8; 16] {
        let digest = Sha256::new()
            .chain_update(self.salt)
            .chain_update(client.as_bytes())
            .finalize();
        let mut tag = [0u8; 16];
        tag.copy_from_slice(&digest[..16]);
        tag
    }

    /// The client's counts, or `None` when the map is full and the client
    /// is new (served uncounted, see [`Limits::max_clients`]).
    fn count(&mut self, client: &Client) -> Option<&mut Count> {
        let tag = self.tag(client);
        if self.seen.len() >= self.limits.max_clients && !self.seen.contains_key(&tag) {
            return None;
        }
        Some(self.seen.entry(tag).or_default())
    }

    /// Counts one read by `client` at `now` and says what it may have. A
    /// refused read is not counted. Call [`Self::due`] first.
    pub fn serve(&mut self, client: &Client, now: u64) -> Share {
        let minute = now / MINUTE;
        let limits = self.limits;
        let Some(c) = self.count(client) else {
            return Share::Serve;
        };
        if c.served >= limits.reads_per_day {
            return Share::DayDone;
        }
        if c.read_minute != minute {
            c.read_minute = minute;
            c.reads = 0;
        }
        if c.reads >= limits.reads_per_minute {
            return Share::SlowDown;
        }
        c.reads += 1;
        c.served += 1;
        Share::Serve
    }

    /// Counts one new pass for `client` at `now`; `false` once it has had
    /// its passes for this hour. Call [`Self::due`] first.
    pub fn mint(&mut self, client: &Client, now: u64) -> bool {
        let hour = now / HOUR;
        let limit = self.limits.passes_per_hour;
        let Some(c) = self.count(client) else {
            return true;
        };
        if c.pass_hour != hour {
            c.pass_hour = hour;
            c.passes = 0;
        }
        if c.passes >= limit {
            return false;
        }
        c.passes += 1;
        true
    }

    /// Counts one pushed connection `client` opens at `now`; `false` once
    /// it has had its connects for this hour. Call [`Self::due`] first.
    pub fn connect(&mut self, client: &Client, now: u64) -> bool {
        let hour = now / HOUR;
        let limit = self.limits.connects_per_hour;
        let Some(c) = self.count(client) else {
            return true;
        };
        if c.connect_hour != hour {
            c.connect_hour = hour;
            c.connects = 0;
        }
        if c.connects >= limit {
            return false;
        }
        c.connects += 1;
        true
    }

    /// Counts one answer to `client` at `now` without a pass; `false` once
    /// it has had its few for this hour or this UTC day. When the map is
    /// full a new client is refused, never served uncounted: it still gets
    /// its answer by the check. Call [`Self::due`] first.
    pub fn unchecked(&mut self, client: &Client, now: u64) -> bool {
        let hour = now / HOUR;
        let limits = self.limits;
        let Some(c) = self.count(client) else {
            return false;
        };
        if c.unchecked_hour != hour {
            c.unchecked_hour = hour;
            c.unchecked = 0;
        }
        if c.unchecked >= limits.unchecked_per_hour || c.unchecked_today >= limits.unchecked_per_day
        {
            return false;
        }
        c.unchecked += 1;
        c.unchecked_today += 1;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 2026-06-09 18:00 UTC; any time works.
    const NOW: u64 = 1_781_028_000;
    const LIMITS: Limits = Limits {
        reads_per_minute: 12,
        reads_per_day: 100,
        passes_per_hour: 3,
        connects_per_hour: 5,
        unchecked_per_hour: 2,
        unchecked_per_day: 5,
        max_clients: 50,
    };

    fn clients() -> Clients {
        let mut c = Clients::new(LIMITS);
        assert!(c.due(NOW));
        c.start_day(NOW, [7; 32]);
        assert!(!c.due(NOW));
        c
    }

    fn a() -> Client {
        Client::of(Some("203.0.113.9"))
    }

    fn b() -> Client {
        Client::of(Some("198.51.100.4"))
    }

    #[test]
    fn faster_than_the_limit_is_slowed_down() {
        let mut c = clients();
        let start = NOW - NOW % MINUTE;
        for _ in 0..LIMITS.reads_per_minute {
            assert_eq!(c.serve(&a(), start), Share::Serve);
        }
        assert_eq!(c.serve(&a(), start + 30), Share::SlowDown);
        assert_eq!(c.serve(&b(), start + 30), Share::Serve);
        assert_eq!(c.serve(&a(), start + MINUTE), Share::Serve);
    }

    #[test]
    fn a_client_gets_its_share_a_day_and_no_more() {
        let mut c = clients();
        let mut t = NOW - NOW % DAY;
        let mut served = 0;
        while c.serve(&a(), t) == Share::Serve {
            served += 1;
            t += 5;
        }
        assert_eq!(served, LIMITS.reads_per_day);
        assert_eq!(c.serve(&a(), t + MINUTE), Share::DayDone);
        assert_eq!(c.serve(&b(), t), Share::Serve);
        c.start_day(t + DAY, [8; 32]);
        assert_eq!(c.serve(&a(), t + DAY), Share::Serve);
    }

    #[test]
    fn passes_are_limited_per_client_per_hour() {
        let mut c = clients();
        for _ in 0..LIMITS.passes_per_hour {
            assert!(c.mint(&a(), NOW));
        }
        assert!(!c.mint(&a(), NOW + 60));
        assert!(c.mint(&b(), NOW + 60));
        assert!(c.mint(&a(), NOW + HOUR), "a new hour");
    }

    #[test]
    fn connects_are_limited_per_client_per_hour_apart_from_passes() {
        let mut c = clients();
        for _ in 0..LIMITS.connects_per_hour {
            assert!(c.connect(&a(), NOW));
        }
        assert!(!c.connect(&a(), NOW + 60));
        assert!(c.mint(&a(), NOW + 60), "passes have their own count");
        assert!(c.connect(&b(), NOW + 60));
        assert!(c.connect(&a(), NOW + HOUR), "a new hour");
    }

    #[test]
    fn answers_without_a_pass_are_few_an_hour_and_a_day() {
        let mut c = clients();
        let midnight = NOW - NOW % DAY;
        let mut had = [0; 24];
        let mut at = midnight;
        for hour in &mut had {
            for _ in 0..60 {
                *hour += u32::from(c.unchecked(&a(), at));
                at += MINUTE;
            }
        }
        assert_eq!(had[..4], [2, 2, 1, 0], "two an hour, five a day");
        assert_eq!(had.iter().sum::<u32>(), LIMITS.unchecked_per_day);
        let late = midnight + DAY - 1;
        assert!(c.unchecked(&b(), late), "another client has its own");
        assert_eq!(c.serve(&a(), late), Share::Serve, "reads count apart");
        assert!(c.mint(&a(), late), "and so do passes");
        c.start_day(late + 1, [8; 32]);
        assert!(c.unchecked(&a(), late + 1), "a new day");
    }

    #[test]
    fn past_max_clients_a_new_client_gets_nothing_without_a_pass() {
        let mut c = clients();
        assert!(c.unchecked(&a(), NOW));
        for n in 1..LIMITS.max_clients {
            let ip = format!("192.0.2.{n}");
            assert!(c.unchecked(&Client::of(Some(&ip)), NOW));
        }
        assert!(!c.unchecked(&b(), NOW), "refused, not served uncounted");
        assert!(c.unchecked(&a(), NOW), "one already counted goes on");
    }

    #[test]
    fn a_new_day_drops_every_count_and_the_address_is_never_kept() {
        let mut c = clients();
        assert_eq!(c.serve(&a(), NOW), Share::Serve);
        let kept = format!("{:?}", c.seen);
        assert!(!kept.contains("203"), "{kept}");
        let tag = c.tag(&a());
        assert!(c.due(NOW + DAY));
        c.start_day(NOW + DAY, [9; 32]);
        assert!(c.seen.is_empty());
        assert_ne!(c.tag(&a()), tag, "a new salt each day");
    }

    #[test]
    fn past_max_clients_a_new_client_is_served_uncounted() {
        let mut c = clients();
        for n in 0..LIMITS.max_clients {
            let ip = format!("192.0.2.{n}");
            assert_eq!(c.serve(&Client::of(Some(&ip)), NOW), Share::Serve);
        }
        assert_eq!(c.serve(&a(), NOW), Share::Serve);
        assert!(c.mint(&a(), NOW));
        assert_eq!(c.seen.len(), LIMITS.max_clients);
    }
}
