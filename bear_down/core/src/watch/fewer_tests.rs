//! Tests for plans that show fewer games: a hand-checked December, and
//! random seasons checked against the cheapest plan for every subset.

use super::*;
use crate::watch::flex_risk::plan_shows;
use crate::watch::outlet::Outlet;
use crate::watch::solver::cheapest;
use crate::watch::solver::tests::{
    Lcg, date, december, national, offer, offers, random_season, regional,
};

fn names(plan: &Plan, offers: &[Offer]) -> Vec<String> {
    plan.subscriptions
        .iter()
        .map(|subscription| offers[subscription.offer].id.clone())
        .collect()
}

#[test]
fn in_market_drops_the_dearest_network_first() -> Result<(), String> {
    let offers = offers();
    let games = december();
    assert_eq!(cheapest(&games, &offers, FanMarket::In)?.total_cents, 4696);
    let plans = fewer_games(&games, &offers, FanMarket::In)?;
    let summary: Vec<(u64, usize)> = plans
        .iter()
        .map(|plan| (plan.total_cents, games_shown(plan)))
        .collect();
    assert_eq!(summary, vec![(2697, 3), (1798, 2), (899, 1)]);
    // Three of four leaves out the FOX game, which needs FOX One ($19.99).
    assert_eq!(plans[0].coverage[0], Coverage::Missed);
    assert_eq!(
        names(&plans[0], &offers),
        vec!["prime", "netflix", "paramount"]
    );
    Ok(())
}

#[test]
fn out_of_market_can_skip_sunday_ticket() -> Result<(), String> {
    let offers = offers();
    let games = december();
    let plans = fewer_games(&games, &offers, FanMarket::Out)?;
    let summary: Vec<(u64, usize)> = plans
        .iter()
        .map(|plan| (plan.total_cents, games_shown(plan)))
        .collect();
    assert_eq!(summary, vec![(11_699, 3), (1798, 2), (899, 1)]);
    assert!(!names(&plans[1], &offers).contains(&"sunday-ticket".to_owned()));
    Ok(())
}

#[test]
fn a_plan_that_buys_nothing_is_never_listed() -> Result<(), String> {
    let offers = vec![offer(
        "prime",
        &[Outlet::Prime],
        899,
        crate::watch::offers::Period::Month,
    )];
    let games = vec![national("prime", date(12, 17), &[Outlet::Prime])];
    assert!(fewer_games(&games, &offers, FanMarket::In)?.is_empty());
    // Nothing needs a subscription: nothing to drop.
    assert!(fewer_games(&[], &offers, FanMarket::In)?.is_empty());
    Ok(())
}

#[test]
fn a_month_that_covers_two_games_drops_both_together() -> Result<(), String> {
    // Two FOX games ten days apart: one FOX One month shows both, so one
    // game for less isn't on offer, only none.
    let offers = offers();
    let games = vec![
        regional("a", date(12, 6), Outlet::Fox),
        regional("b", date(12, 13), Outlet::Fox),
        national("c", date(12, 17), &[Outlet::Prime]),
    ];
    let plans = fewer_games(&games, &offers, FanMarket::In)?;
    let summary: Vec<(u64, usize)> = plans
        .iter()
        .map(|plan| (plan.total_cents, games_shown(plan)))
        .collect();
    assert_eq!(summary, vec![(1999, 2), (899, 1)]);
    Ok(())
}

/// The cheapest plan that shows at least `k` of the games that need a
/// subscription, for each `k`, from the cheapest plan for every subset.
fn brute_force(games: &[WatchGame], offers: &[Offer], fan: FanMarket) -> Vec<Option<u64>> {
    let count = games.len();
    let mut exact = vec![None; count + 1];
    for subset in 0..(1u32 << count) {
        let kept: Vec<WatchGame> = (0..count)
            .filter(|&index| subset & (1 << index) != 0)
            .map(|index| games[index].clone())
            .collect();
        let Ok(plan) = cheapest(&kept, offers, fan) else {
            continue;
        };
        let shown = games_shown(&plan);
        let cents = plan.total_cents;
        if exact[shown].is_none_or(|best| cents < best) {
            exact[shown] = Some(cents);
        }
    }
    // At least k: the cheapest of exactly k or more.
    let mut at_least = vec![None; count + 1];
    let mut best: Option<u64> = None;
    for k in (0..=count).rev() {
        if let Some(cents) = exact[k] {
            best = Some(best.map_or(cents, |b: u64| b.min(cents)));
        }
        at_least[k] = best;
    }
    at_least
}

#[test]
fn each_plan_is_the_most_games_for_its_price() -> Result<(), String> {
    let mut rng = Lcg(22);
    for _ in 0..80 {
        let count = usize::try_from(rng.below(6) + 1).unwrap_or(1);
        let (games, offers) = random_season(&mut rng, count);
        for fan in FanMarket::BOTH {
            let Ok(full) = cheapest(&games, &offers, fan) else {
                continue;
            };
            let at_least = brute_force(&games, &offers, fan);
            let plans = fewer_games(&games, &offers, fan)?;
            let mut above = full.total_cents;
            let mut shown_above = games_shown(&full);
            for plan in &plans {
                let shown = games_shown(plan);
                assert!(shown < shown_above && plan.total_cents < above);
                assert_eq!(Some(plan.total_cents), at_least[shown]);
                // Nothing showing more games costs as little.
                assert!(at_least[shown + 1].is_none_or(|cents| cents > plan.total_cents));
                let sum: u64 = plan
                    .subscriptions
                    .iter()
                    .map(|s| u64::from(offers[s.offer].price_cents))
                    .sum();
                assert_eq!(sum, plan.total_cents);
                for (game, coverage) in games.iter().zip(&plan.coverage) {
                    match coverage {
                        Coverage::Subscription(_) | Coverage::Free => {
                            assert!(plan_shows(plan, &offers, fan, game));
                        }
                        Coverage::Missed => assert!(!plan_shows(plan, &offers, fan, game)),
                        _ => {}
                    }
                }
                above = plan.total_cents;
                shown_above = shown;
            }
            // Every cheaper price on the frontier is listed, up to the cap.
            let frontier = (1..games_shown(&full))
                .rev()
                .filter(|&k| {
                    at_least[k].is_some_and(|cents| {
                        cents > 0 && at_least[k + 1].is_some_and(|more| cents < more)
                    })
                })
                .count();
            assert_eq!(plans.len(), frontier.min(MAX_FEWER));
        }
    }
    Ok(())
}
