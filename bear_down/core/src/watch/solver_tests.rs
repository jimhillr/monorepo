//! Tests for the solver: hand-checked seasons, and random seasons checked
//! against a brute-force search and a greedy cover.

use super::*;
use crate::watch::outlet::{Outlet, Reach, with_local_simulcast};

pub(in crate::watch) fn date(month: u8, day: u8) -> Date {
    let year = if month >= 8 { 2026 } else { 2027 };
    Date { year, month, day }
}

pub(in crate::watch) fn offer(id: &str, carries: &[Outlet], cents: u32, period: Period) -> Offer {
    Offer {
        id: id.into(),
        name: id.into(),
        carries: carries.to_vec(),
        out_of_market_sundays: false,
        price_cents: cents,
        period,
        source: "https://example.com".into(),
        vendor_page: true,
        checked: "2026-12-05".into(),
        note: String::new(),
    }
}

/// The committed offers, in the shape that matters to the solver.
pub(in crate::watch) fn offers() -> Vec<Offer> {
    let mut ticket = offer("sunday-ticket", &[], 10_800, Period::Season);
    ticket.out_of_market_sundays = true;
    vec![
        ticket,
        offer(
            "youtube-tv",
            &[
                Outlet::Cbs,
                Outlet::Fox,
                Outlet::Nbc,
                Outlet::Abc,
                Outlet::Espn,
                Outlet::Nfln,
                Outlet::Local,
            ],
            8999,
            Period::Month,
        ),
        offer("espn", &[Outlet::Espn, Outlet::Abc], 3199, Period::Month),
        offer("fox-one", &[Outlet::Fox], 1999, Period::Month),
        offer("peacock", &[Outlet::Nbc], 1299, Period::Month),
        offer("paramount", &[Outlet::Cbs], 899, Period::Month),
        offer("prime", &[Outlet::Prime], 899, Period::Month),
        offer("netflix", &[Outlet::Netflix], 899, Period::Month),
    ]
}

pub(in crate::watch) fn regional(id: &str, on: Date, outlet: Outlet) -> WatchGame {
    WatchGame {
        id: id.into(),
        date: on,
        broadcasts: vec![Broadcast {
            outlet,
            reach: Reach::Regional,
        }],
    }
}

pub(in crate::watch) fn national(id: &str, on: Date, outlets: &[Outlet]) -> WatchGame {
    WatchGame {
        id: id.into(),
        date: on,
        broadcasts: with_local_simulcast(outlets, Reach::National),
    }
}

fn names(plan: &Plan, offers: &[Offer]) -> Vec<String> {
    plan.subscriptions
        .iter()
        .map(|subscription| offers[subscription.offer].id.clone())
        .collect()
}

/// Four December games: FOX Sunday, Prime Thursday, Netflix Christmas and a
/// CBS Sunday in January.
pub(in crate::watch) fn december() -> Vec<WatchGame> {
    vec![
        regional("fox", date(12, 13), Outlet::Fox),
        national("prime", date(12, 17), &[Outlet::Prime]),
        national("netflix", date(12, 25), &[Outlet::Netflix]),
        regional("cbs", date(1, 3), Outlet::Cbs),
    ]
}

#[test]
fn in_market_buys_one_streamer_per_network() -> Result<(), String> {
    let offers = offers();
    let plan = cheapest(&december(), &offers, FanMarket::In)?;
    // $19.99 + $8.99 x 3 beats YouTube TV's $89.99.
    assert_eq!(plan.total_cents, 1999 + 899 * 3);
    assert_eq!(
        names(&plan, &offers),
        ["fox-one", "prime", "netflix", "paramount"]
    );
    assert_eq!(plan.subscriptions[0].start, date(12, 13));
    assert_eq!(plan.subscriptions[0].cancel_by, Some(date(1, 11)));
    Ok(())
}

#[test]
fn out_of_market_buys_sunday_ticket_for_the_regional_games() -> Result<(), String> {
    let offers = offers();
    let plan = cheapest(&december(), &offers, FanMarket::Out)?;
    assert_eq!(plan.total_cents, 10_800 + 899 * 2);
    assert_eq!(names(&plan, &offers), ["sunday-ticket", "prime", "netflix"]);
    assert_eq!(plan.subscriptions[0].cancel_by, None);
    assert_eq!(plan.subscriptions[0].games, vec![0, 3]);
    assert_eq!(plan.coverage[3], Coverage::Subscription(0));
    Ok(())
}

#[test]
fn a_month_is_thirty_days() -> Result<(), String> {
    let offers = offers();
    let inside = [
        national("a", date(12, 1), &[Outlet::Prime]),
        national("b", date(12, 30), &[Outlet::Prime]),
    ];
    let plan = cheapest(&inside, &offers, FanMarket::Out)?;
    assert_eq!((plan.total_cents, plan.subscriptions.len()), (899, 1));
    let outside = [
        national("a", date(12, 1), &[Outlet::Prime]),
        national("b", date(12, 31), &[Outlet::Prime]),
    ];
    let plan = cheapest(&outside, &offers, FanMarket::Out)?;
    assert_eq!((plan.total_cents, plan.subscriptions.len()), (1798, 2));
    Ok(())
}

#[test]
fn many_networks_in_a_month_make_live_tv_cheapest() -> Result<(), String> {
    let offers = offers();
    let games = [
        regional("fox", date(12, 6), Outlet::Fox),
        national("espn", date(12, 7), &[Outlet::Espn]),
        national("nbc", date(12, 13), &[Outlet::Nbc]),
        regional("cbs", date(12, 20), Outlet::Cbs),
        national("nfln", date(12, 26), &[Outlet::Nfln]),
    ];
    let plan = cheapest(&games, &offers, FanMarket::In)?;
    // FOX One + ESPN + Peacock + Paramount+ is $73.96 but nothing else
    // carries NFL Network, so YouTube TV ($89.99) covers all five.
    assert_eq!(names(&plan, &offers), ["youtube-tv"]);
    assert_eq!(plan.total_cents, 8999);
    Ok(())
}

#[test]
fn ties_go_to_fewer_subscriptions() -> Result<(), String> {
    let offers = vec![
        offer("prime", &[Outlet::Prime], 500, Period::Month),
        offer("netflix", &[Outlet::Netflix], 500, Period::Month),
        offer(
            "both",
            &[Outlet::Prime, Outlet::Netflix],
            1000,
            Period::Month,
        ),
    ];
    let games = [
        national("a", date(12, 1), &[Outlet::Prime]),
        national("b", date(12, 2), &[Outlet::Netflix]),
    ];
    let plan = cheapest(&games, &offers, FanMarket::In)?;
    assert_eq!(names(&plan, &offers), ["both"]);
    Ok(())
}

#[test]
fn free_unavailable_and_unknown_games_cost_nothing() -> Result<(), String> {
    let offers = vec![offer("prime", &[Outlet::Prime], 899, Period::Month)];
    let games = [
        national("free", date(9, 5), &[Outlet::Youtube]),
        national("cable", date(9, 8), &[Outlet::Nfln]),
        WatchGame {
            id: "week18".into(),
            date: date(1, 10),
            broadcasts: Vec::new(),
        },
    ];
    let plan = cheapest(&games, &offers, FanMarket::Out)?;
    assert_eq!(plan.total_cents, 0);
    assert_eq!(plan.subscriptions, Vec::new());
    assert_eq!(
        plan.coverage,
        [Coverage::Free, Coverage::Unavailable, Coverage::Unknown]
    );
    Ok(())
}

#[test]
fn rejects_games_out_of_order() {
    let games = [
        national("b", date(12, 2), &[Outlet::Prime]),
        national("a", date(12, 1), &[Outlet::Prime]),
    ];
    assert!(cheapest(&games, &offers(), FanMarket::In).is_err());
}

/// A small deterministic random number generator for the random seasons.
pub(in crate::watch) struct Lcg(pub u64);

impl Lcg {
    pub(in crate::watch) fn below(&mut self, n: u64) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 33) % n
    }
}

pub(in crate::watch) fn random_season(rng: &mut Lcg, games: usize) -> (Vec<WatchGame>, Vec<Offer>) {
    let outlets = [Outlet::Prime, Outlet::Netflix, Outlet::Espn, Outlet::Nbc];
    let mut day = 0;
    let mut schedule = Vec::new();
    for index in 0..games {
        day += rng.below(12) + u64::from(index > 0);
        let on = add_days(date(9, 1), i64::try_from(day).unwrap_or(0));
        let game = match rng.below(6) {
            0 => regional("g", on, Outlet::Fox),
            1 => regional("g", on, Outlet::Cbs),
            pick => national("g", on, &[outlets[usize::try_from(pick).unwrap_or(0) - 2]]),
        };
        schedule.push(game);
    }
    let mut offers = Vec::new();
    for (index, &outlet) in outlets
        .iter()
        .chain(&[Outlet::Fox, Outlet::Cbs])
        .enumerate()
    {
        if rng.below(4) == 0 && index > 1 {
            continue;
        }
        let period = if rng.below(5) == 0 {
            Period::Season
        } else {
            Period::Month
        };
        let mut carries = vec![outlet];
        if rng.below(3) == 0 {
            carries.push(outlets[usize::try_from(rng.below(4)).unwrap_or(0)]);
        }
        let cents = u32::try_from(rng.below(5000) + 100).unwrap_or(100);
        offers.push(offer("o", &carries, cents, period));
    }
    let mut ticket = offer("ticket", &[], 6000, Period::Season);
    ticket.out_of_market_sundays = true;
    offers.push(ticket);
    (schedule, offers)
}

/// Every pass a fan could buy: each offer started on each game day.
fn every_pass(games: &[WatchGame], offers: &[Offer], fan: FanMarket) -> Vec<(u32, u32)> {
    let mut passes = Vec::new();
    for offer in offers {
        for start in games {
            let mut mask = 0;
            for (index, game) in games.iter().enumerate() {
                let days = day_number(game.date) - day_number(start.date);
                let in_window = match offer.period {
                    Period::Month => (0..MONTH_DAYS).contains(&days),
                    Period::Season => true,
                };
                if in_window && shows_game(offer, game, fan) {
                    mask |= 1 << index;
                }
            }
            passes.push((offer.price_cents, mask));
        }
    }
    passes
}

fn coverable(games: &[WatchGame], offers: &[Offer], fan: FanMarket) -> u32 {
    let mut mask = 0;
    for (index, game) in games.iter().enumerate() {
        if offers.iter().any(|offer| shows_game(offer, game, fan)) {
            mask |= 1 << index;
        }
    }
    mask
}

fn brute_force(games: &[WatchGame], offers: &[Offer], fan: FanMarket) -> u64 {
    let passes = every_pass(games, offers, fan);
    let want = coverable(games, offers, fan);
    let mut best = u64::MAX;
    for subset in 0u32..(1 << passes.len()) {
        let mut cents = 0;
        let mut covered = 0;
        for (index, &(price, mask)) in passes.iter().enumerate() {
            if subset & (1 << index) != 0 {
                cents += u64::from(price);
                covered |= mask;
            }
        }
        if covered & want == want {
            best = best.min(cents);
        }
    }
    best
}

fn greedy(games: &[WatchGame], offers: &[Offer], fan: FanMarket) -> u64 {
    let passes = every_pass(games, offers, fan);
    let mut uncovered = coverable(games, offers, fan);
    let mut cents = 0;
    while uncovered != 0 {
        let Some(&(price, mask)) = passes
            .iter()
            .filter(|(_, mask)| mask & uncovered != 0)
            .min_by(|a, b| {
                let rate = |&(price, mask): &(u32, u32)| {
                    f64::from(price) / f64::from((mask & uncovered).count_ones())
                };
                rate(a).total_cmp(&rate(b))
            })
        else {
            break;
        };
        cents += u64::from(price);
        uncovered &= !mask;
    }
    cents
}

#[test]
fn matches_a_brute_force_search_on_small_seasons() -> Result<(), String> {
    let mut rng = Lcg(13);
    for _ in 0..60 {
        let count = usize::try_from(rng.below(3) + 2).unwrap_or(2);
        let (games, mut offers) = random_season(&mut rng, count);
        offers.truncate(3);
        offers.push(offers[0].clone());
        if let Some(ticket) = offers.last_mut() {
            ticket.out_of_market_sundays = true;
            ticket.period = Period::Season;
        }
        for fan in FanMarket::BOTH {
            let plan = cheapest(&games, &offers, fan)?;
            assert_eq!(plan.total_cents, brute_force(&games, &offers, fan));
        }
    }
    Ok(())
}

#[test]
fn never_costs_more_than_a_greedy_cover() -> Result<(), String> {
    let mut rng = Lcg(2026);
    for _ in 0..200 {
        let count = usize::try_from(rng.below(17) + 1).unwrap_or(1);
        let (games, offers) = random_season(&mut rng, count);
        for fan in FanMarket::BOTH {
            let plan = cheapest(&games, &offers, fan)?;
            assert!(plan.total_cents <= greedy(&games, &offers, fan));
            let bought: usize = plan.subscriptions.iter().map(|s| s.games.len()).sum();
            let needed = plan
                .coverage
                .iter()
                .filter(|c| matches!(c, Coverage::Subscription(_)))
                .count();
            assert_eq!(bought, needed);
        }
    }
    Ok(())
}
