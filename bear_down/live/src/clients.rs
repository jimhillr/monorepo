//! Per-client shares of the day's cap
//! ([decision 0015](../../docs/decisions/0015-live-data-apart-from-the-simulation.md)
//! point 7, threat model BEAR-T7). A site pass is cheap to get, since
//! Turnstile is invisible, so a per-pass limit alone lets a script with a
//! handful of passes spend the whole [`DAILY_CAP`](crate::budget::DAILY_CAP)
//! and pause live scores for every fan. These limits are per client
//! instead, and sized just above what the page itself needs (Jim,
//! 2026-12-23: "we know what our site needs, so set the rate limit just
//! above that"), so a script gets no more than one fan does.
//!
//! The counting is `pay_gate`'s ([`pay_gate::limits`]), shared by every
//! product API: in memory only, by a hash of the address with a random salt
//! made each UTC day, with no address kept. This file holds Bear Down's
//! numbers.

use pay_gate::limits::Limits;

use crate::push::CONNECTS_PER_HOUR;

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

/// Bear Down's limits for one client.
pub const LIMITS: Limits = Limits {
    reads_per_minute: READS_PER_MINUTE,
    reads_per_day: CLIENT_DAILY_SHARE,
    passes_per_hour: PASSES_PER_HOUR,
    connects_per_hour: CONNECTS_PER_HOUR,
    max_clients: MAX_CLIENTS,
};

#[cfg(test)]
mod tests {
    use pay_gate::client::Client;
    use pay_gate::limits::{Clients, Share};

    use super::*;
    use crate::budget::{Allowance, Budget, DAILY_CAP};
    use crate::time;

    /// 2026-06-09 18:00 UTC; any time works.
    const NOW: u64 = 1_781_028_000;

    fn clients() -> Clients {
        let mut c = Clients::new(LIMITS);
        c.start_day(NOW, [7; 32]);
        c
    }

    /// Reads the page makes: one every 15 seconds, from `start`, `n` times.
    fn fan(c: &mut Clients, ip: &str, start: u64, n: u64) -> Vec<Share> {
        let client = Client::of(Some(ip));
        (0..n).map(|i| c.serve(&client, start + i * 15)).collect()
    }

    #[test]
    fn a_fan_asking_every_15_seconds_is_always_served() {
        let mut c = clients();
        let shares = fan(&mut c, "203.0.113.9", NOW, 4 * 60 * 12);
        assert!(shares.iter().all(|s| *s == Share::Serve));
    }

    /// The audit's attack (risk audit 2026-12-23): a few clients holding
    /// ten passes each ask as fast as the per-pass limit allows (12 calls a
    /// minute a pass), all day. Each gets what one fan gets, and the rest
    /// of the day's cap stays for fans.
    #[test]
    fn a_burst_from_a_few_clients_leaves_the_budget_for_everyone_else() {
        let mut c = clients();
        let mut budget = Budget::default();
        let attackers: Vec<Client> = (1..=10)
            .map(|n| Client::of(Some(&format!("192.0.2.{n}"))))
            .collect();
        let day = NOW - NOW % time::DAY;
        let mut attacker_served = 0;
        // 120 calls a minute each (ten passes at the old 12 a minute): one
        // every half second, for 24 hours.
        for tick in 0..(2 * 60 * 60 * 24) {
            for client in &attackers {
                if c.serve(client, day + tick / 2) == Share::Serve {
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
