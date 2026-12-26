//! Per-client shares of the day's cap
//! ([decision 0015](../../docs/decisions/0015-live-data-apart-from-the-simulation.md)
//! point 7, threat model BEAR-T7). A site pass is cheap to get, since
//! Turnstile is invisible, so a per-pass limit alone lets a script with a
//! handful of passes spend the whole [`DAILY_CAP`](crate::budget::DAILY_CAP)
//! and pause live scores for every fan. These limits are per client
//! instead, and sized just above what the page itself needs (Jim,
//! 2026-12-23: "we know what our site needs, so set the rate limit just
//! above that"), so a script gets no more than one home or small bar does.
//!
//! The counting is `pay_gate`'s ([`pay_gate::limits`]), shared by every
//! product API: in memory only, by a hash of the address with a random salt
//! made each UTC day, with no address kept. This file holds Bear Down's
//! numbers.

use pay_gate::limits::Limits;

use crate::push::CONNECTS_PER_HOUR;

/// The screens behind one address these numbers are sized for: a busy home
/// (four) or a small bar (six), as many as may hold a socket
/// ([`SOCKETS_PER_CLIENT`](crate::push::SOCKETS_PER_CLIENT)).
pub const SCREENS: u32 = 6;
/// Files one client may be served in a minute. The page asks once every
/// 15 seconds while a game is on (4 a minute) and once when it loads, so
/// this is [`SCREENS`] screens and a reload of each. Past it the client is
/// answered `429 slow_down`. It was 12 until 2026-12-24.
pub const READS_PER_MINUTE: u32 = SCREENS * (4 + 1);
/// Files one client may be served in a UTC day: 2% of the cap. It lasts two
/// screens a 10.5-hour Sunday of games (about 5,040), four screens about
/// 6 hours and six about 4, one whole game. A household, bar or office
/// behind one address shares it.
pub const CLIENT_DAILY_SHARE: u32 = 6_000;
/// New site passes one client may get in a clock hour. A browser needs one
/// every 12 hours, and another when its pass is out of calls for the minute
/// or it can't keep one (`web/src/sitepass.rs`). The number is from when a
/// pass lasted 15 minutes: [`SCREENS`] open screens at five an hour (30) and
/// 30 page loads. It stays, for browsers that keep nothing. At 12, until 2026-12-24,
/// a third screen could lose its scores until the next clock hour.
pub const PASSES_PER_HOUR: u32 = SCREENS * 5 + 30;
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

    /// Screens behind one address through one game, each as the page really
    /// asks: a read every 15 seconds, a pass on load and every 14 minutes
    /// after (as until 2026-12-26, more than a page needs now), and a full reload (a pass and a read) every `reload` seconds.
    /// Answers how many asks were refused.
    fn refused(limits: Limits, screens: u64, hours: u64, reload: u64) -> usize {
        let mut c = Clients::new(limits);
        c.start_day(NOW, [7; 32]);
        let home = Client::of(Some("203.0.113.9"));
        let mut passed = vec![None; usize::try_from(screens).unwrap()];
        let mut refused = 0;
        for at in 0..hours * 3_600 {
            for (n, pass) in (0..screens).zip(&mut passed) {
                // Screens open a few seconds apart.
                let Some(age) = at.checked_sub(n * 7) else {
                    continue;
                };
                let loads = age % reload == 0;
                if loads || pass.is_none_or(|p| at >= p + 14 * 60) {
                    refused += usize::from(!c.mint(&home, NOW + at));
                    *pass = Some(at);
                }
                if loads || age % 15 == 0 {
                    refused += usize::from(c.serve(&home, NOW + at) != Share::Serve);
                }
            }
        }
        refused
    }

    /// The speed audit of 2026-12-24: at 12 passes an hour, three or four
    /// screens at home lost their scores until the next clock hour.
    #[test]
    fn a_busy_home_keeps_its_scores_through_a_game() {
        let old = Limits {
            passes_per_hour: 12,
            ..LIMITS
        };
        assert!(refused(old, 3, 1, 60 * 60) > 0);
        assert_eq!(refused(LIMITS, 4, 4, 30 * 60), 0);
        // One fan reloading every two minutes, alone.
        assert_eq!(refused(LIMITS, 1, 4, 2 * 60), 0);
    }

    #[test]
    fn a_small_bar_keeps_its_scores_through_a_game() {
        assert_eq!(refused(LIMITS, u64::from(SCREENS), 4, 60 * 60), 0);
        // Far past what the numbers are for, the limits still bite.
        assert!(refused(LIMITS, 12, 1, 60 * 60) > 0);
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
