//! Per-client shares of the day's cap
//! ([decision 0015](../../docs/decisions/0015-live-data-apart-from-the-simulation.md)
//! point 7, threat model BEAR-T7). A site pass is cheap to get, since
//! Turnstile is invisible, so a per-pass limit alone lets a script with a
//! handful of passes spend the whole [`DAILY_CAP`](crate::budget::DAILY_CAP)
//! and pause live scores for every fan. These limits are per client
//! instead, and sized just above what the page itself needs (Jim,
//! 2026-12-23: "we know what our site needs, so set the rate limit just
//! above that"): one client gets at most [`READS_PER_MINUTE`] files a
//! minute, [`CLIENT_DAILY_SHARE`] a UTC day and [`PASSES_PER_HOUR`] new
//! passes an hour, so a script gets no more than one fan does.
//!
//! A client is the caller's IP address, or its /64 for IPv6, since one
//! home or phone holds a whole /64. The address itself is never kept: the
//! Durable Object keeps, in memory only, the first 16 bytes of
//! SHA-256(salt, address), with a random salt made each UTC day and never
//! stored, so yesterday's counts can't be matched to today's and nothing
//! survives the object being evicted. Plain Rust, so the rules are tested.

use std::collections::HashMap;
use std::net::IpAddr;

use sha2::{Digest, Sha256};

use crate::time;

/// Files one client may be served in a minute. The page asks once every
/// 15 seconds while a game is on (4 a minute); 12 is two screens in one
/// home plus a reload each. Past it the client is answered `429 slow_down`.
pub const READS_PER_MINUTE: u32 = 12;
/// Files one client may be served in a UTC day: 2% of the cap, or two
/// screens asking every 15 seconds through a 10.5-hour Sunday of games
/// (about 5,040). A household or office behind one address shares it.
pub const CLIENT_DAILY_SHARE: u32 = 6_000;
/// New site passes one client may get in an hour. One screen needs four (a
/// pass lasts 15 minutes); 12 is two screens plus reloads.
pub const PASSES_PER_HOUR: u32 = 12;
/// The most clients counted at once, about 5 MB of memory. Past it a new
/// client is served uncounted: only the daily cap holds it, and reaching
/// this many addresses takes a botnet, not a script.
pub const MAX_CLIENTS: usize = 100_000;

const HOUR: u64 = 3_600;
const MINUTE: u64 = 60;

/// What one read by a client may have.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Share {
    /// Within its share: count it against the day's cap and serve it.
    Serve,
    /// Too fast: `429 slow_down`, costing no budget.
    SlowDown,
    /// Its share of the day is spent: "paused" until midnight UTC for this
    /// client alone, costing no budget.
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
}

/// Every client's counts for one UTC day, in memory only.
#[derive(Debug, Default)]
pub struct Clients {
    /// Days since 1970 the counts and salt are for; `None` before the first.
    day: Option<u64>,
    salt: [u8; 32],
    seen: HashMap<[u8; 16], Count>,
}

/// Which client an address is: IPv4 as it is, IPv6 by its /64 (an IPv4
/// address written as IPv6 counts as the IPv4 one). Anything else, which
/// Cloudflare never sends, is one shared "unknown" client.
#[must_use]
pub fn client_of(ip: Option<&str>) -> String {
    match ip.map(str::trim).and_then(|s| s.parse::<IpAddr>().ok()) {
        Some(IpAddr::V4(v4)) => v4.to_string(),
        Some(IpAddr::V6(v6)) => v6.to_ipv4_mapped().map_or_else(
            || {
                let s = v6.segments();
                format!("{:x}:{:x}:{:x}:{:x}::/64", s[0], s[1], s[2], s[3])
            },
            |v4| v4.to_string(),
        ),
        None => "unknown".to_string(),
    }
}

impl Clients {
    /// Whether a new UTC day has started at `now` (or none has yet), so
    /// the counts must be dropped and a fresh salt made.
    #[must_use]
    pub fn due(&self, now: u64) -> bool {
        self.day != Some(now / time::DAY)
    }

    /// Drops every count and starts the day of `now` with `salt`.
    pub fn start_day(&mut self, now: u64, salt: [u8; 32]) {
        *self = Self {
            day: Some(now / time::DAY),
            salt,
            seen: HashMap::new(),
        };
    }

    fn tag(&self, ip: Option<&str>) -> [u8; 16] {
        let digest = Sha256::new()
            .chain_update(self.salt)
            .chain_update(client_of(ip).as_bytes())
            .finalize();
        let mut tag = [0u8; 16];
        tag.copy_from_slice(&digest[..16]);
        tag
    }

    /// The client's counts, or `None` when the map is full and the client
    /// is new (served uncounted, see [`MAX_CLIENTS`]).
    fn count(&mut self, ip: Option<&str>) -> Option<&mut Count> {
        let tag = self.tag(ip);
        if self.seen.len() >= MAX_CLIENTS && !self.seen.contains_key(&tag) {
            return None;
        }
        Some(self.seen.entry(tag).or_default())
    }

    /// Counts one read by the client at `ip` at `now` and says what it may
    /// have: [`READS_PER_MINUTE`] a minute and [`CLIENT_DAILY_SHARE`] a day.
    /// A refused read is not counted. Call [`Self::due`] first.
    pub fn serve(&mut self, ip: Option<&str>, now: u64) -> Share {
        let minute = now / MINUTE;
        let Some(c) = self.count(ip) else {
            return Share::Serve;
        };
        if c.served >= CLIENT_DAILY_SHARE {
            return Share::DayDone;
        }
        if c.read_minute != minute {
            c.read_minute = minute;
            c.reads = 0;
        }
        if c.reads >= READS_PER_MINUTE {
            return Share::SlowDown;
        }
        c.reads += 1;
        c.served += 1;
        Share::Serve
    }

    /// Counts one new pass for the client at `ip` at `now`; `false` once it
    /// has had [`PASSES_PER_HOUR`] this hour. Call [`Self::due`] first.
    pub fn mint(&mut self, ip: Option<&str>, now: u64) -> bool {
        let hour = now / HOUR;
        let Some(c) = self.count(ip) else {
            return true;
        };
        if c.pass_hour != hour {
            c.pass_hour = hour;
            c.passes = 0;
        }
        if c.passes >= PASSES_PER_HOUR {
            return false;
        }
        c.passes += 1;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::budget::{Allowance, Budget, DAILY_CAP};

    /// 2026-06-09 18:00 UTC; any time works.
    const NOW: u64 = 1_781_028_000;

    fn clients() -> Clients {
        let mut c = Clients::default();
        assert!(c.due(NOW));
        c.start_day(NOW, [7; 32]);
        assert!(!c.due(NOW));
        c
    }

    #[test]
    fn ipv6_counts_by_its_64_and_mapped_ipv4_as_ipv4() {
        assert_eq!(client_of(Some("203.0.113.9")), "203.0.113.9");
        assert_eq!(
            client_of(Some("2001:db8:1:2:aaaa::1")),
            client_of(Some("2001:db8:1:2:bbbb::9"))
        );
        assert_ne!(
            client_of(Some("2001:db8:1:2::1")),
            client_of(Some("2001:db8:1:3::1"))
        );
        assert_eq!(client_of(Some("::ffff:203.0.113.9")), "203.0.113.9");
        assert_eq!(client_of(None), "unknown");
        assert_eq!(client_of(Some("not an address")), "unknown");
    }

    /// Reads the page makes: one every 15 seconds, from `start`, `n` times.
    fn fan(c: &mut Clients, ip: &str, start: u64, n: u64) -> Vec<Share> {
        (0..n).map(|i| c.serve(Some(ip), start + i * 15)).collect()
    }

    #[test]
    fn a_fan_asking_every_15_seconds_is_always_served() {
        let mut c = clients();
        let shares = fan(&mut c, "203.0.113.9", NOW, 4 * 60 * 12);
        assert!(shares.iter().all(|s| *s == Share::Serve));
    }

    #[test]
    fn faster_than_the_page_is_slowed_down() {
        let mut c = clients();
        let start = NOW - NOW % MINUTE;
        for _ in 0..READS_PER_MINUTE {
            assert_eq!(c.serve(Some("203.0.113.9"), start), Share::Serve);
        }
        assert_eq!(c.serve(Some("203.0.113.9"), start + 30), Share::SlowDown);
        assert_eq!(c.serve(Some("198.51.100.4"), start + 30), Share::Serve);
        assert_eq!(c.serve(Some("203.0.113.9"), start + MINUTE), Share::Serve);
    }

    #[test]
    fn a_client_gets_its_share_a_day_and_no_more() {
        let mut c = clients();
        let mut t = NOW - NOW % time::DAY;
        let mut served = 0;
        while c.serve(Some("203.0.113.9"), t) == Share::Serve {
            served += 1;
            t += 5;
        }
        assert_eq!(served, CLIENT_DAILY_SHARE);
        assert_eq!(c.serve(Some("203.0.113.9"), t + MINUTE), Share::DayDone);
        assert_eq!(c.serve(Some("198.51.100.4"), t), Share::Serve);
        c.start_day(t + time::DAY, [8; 32]);
        assert_eq!(c.serve(Some("203.0.113.9"), t + time::DAY), Share::Serve);
    }

    #[test]
    fn passes_are_limited_per_client_per_hour() {
        let mut c = clients();
        for _ in 0..PASSES_PER_HOUR {
            assert!(c.mint(Some("203.0.113.9"), NOW));
        }
        assert!(!c.mint(Some("203.0.113.9"), NOW + 60));
        assert!(c.mint(Some("198.51.100.4"), NOW + 60));
        assert!(c.mint(Some("203.0.113.9"), NOW + HOUR), "a new hour");
    }

    #[test]
    fn a_new_day_drops_every_count() {
        let mut c = clients();
        assert_eq!(c.serve(Some("203.0.113.9"), NOW), Share::Serve);
        assert!(c.due(NOW + time::DAY));
        c.start_day(NOW + time::DAY, [9; 32]);
        assert!(c.seen.is_empty());
    }

    #[test]
    fn the_address_itself_is_never_kept() {
        let mut c = clients();
        assert_eq!(c.serve(Some("203.0.113.9"), NOW), Share::Serve);
        let kept = format!("{:?}", c.seen);
        assert!(!kept.contains("203"), "{kept}");
        let tag = c.tag(Some("203.0.113.9"));
        c.start_day(NOW + time::DAY, [9; 32]);
        assert_ne!(c.tag(Some("203.0.113.9")), tag, "a new salt each day");
    }

    #[test]
    fn past_max_clients_a_new_client_is_served_uncounted() {
        let mut c = clients();
        for n in 0..MAX_CLIENTS {
            let ip = std::net::Ipv4Addr::from(u32::try_from(n).unwrap_or(0)).to_string();
            assert_eq!(c.serve(Some(&ip), NOW), Share::Serve);
        }
        assert_eq!(c.seen.len(), MAX_CLIENTS);
        assert_eq!(c.serve(Some("2001:db8::1"), NOW), Share::Serve);
        assert_eq!(c.seen.len(), MAX_CLIENTS);
    }

    /// The audit's attack (risk audit 2026-12-23): a few clients holding
    /// ten passes each ask as fast as the per-pass limit allows (12 calls a
    /// minute a pass), all day. Each gets what one fan gets, and the rest
    /// of the day's cap stays for fans.
    #[test]
    fn a_burst_from_a_few_clients_leaves_the_budget_for_everyone_else() {
        let mut c = clients();
        let mut budget = Budget::default();
        let attackers: Vec<String> = (1..=10).map(|n| format!("192.0.2.{n}")).collect();
        let day = NOW - NOW % time::DAY;
        let mut attacker_served = 0;
        // 120 calls a minute each (ten passes at the old 12 a minute): one
        // every half second, for 24 hours.
        for tick in 0..(2 * 60 * 60 * 24) {
            for ip in &attackers {
                if c.serve(Some(ip), day + tick / 2) == Share::Serve {
                    assert!(matches!(budget.take(day), Allowance::Serve { .. }));
                    attacker_served += 1;
                }
            }
        }
        assert_eq!(attacker_served, 10 * CLIENT_DAILY_SHARE);
        assert!(budget.served <= DAILY_CAP / 5);
        // A fan asking every 15 seconds for six hours of games is served.
        let shares = fan(&mut c, "198.51.100.4", day + 3_600, 4 * 60 * 6);
        assert!(shares.iter().all(|s| *s == Share::Serve));
        assert!(matches!(budget.take(day), Allowance::Serve { .. }));
    }
}
