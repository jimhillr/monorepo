//! Plans for fans who'd rather miss some games than pay for every one
//! (Jim, 2026-12-22: "they are using the information to buy the most
//! economical option.. so most games for [minimum] cost"). For each number
//! of games, the cheapest plan that shows at least that many; the page
//! lists the ones cheaper than every plan showing more games, so each is
//! the most games for its price. "Most games for the least money" in
//! `docs/plans/2026-12-cheapest-way-to-watch.md`.
//!
//! The search is the solver's, with one more branch: at the earliest game
//! still uncovered, a plan may also skip it. Each state keeps the cheapest
//! way to cover what's left for every number of games skipped, so one
//! search gives every price at once.

use std::collections::HashMap;

use super::calendar::add_days;
use super::cover::FanMarket;
use super::offers::{Offer, Period};
use super::solver::{Coverage, MONTH_DAYS, Pass, Plan, Search, Subscription, WatchGame};

/// The most plans for fewer games the page lists, most games first.
pub const MAX_FEWER: usize = 4;

/// One way to cover the rest: what it costs, how many passes, and the
/// first step (a pass to buy, or `None` to skip the earliest game).
#[derive(Debug, Clone, Copy)]
struct Step {
    cents: u64,
    passes: u32,
    buy: Option<Pass>,
}

/// For a set of uncovered games, the cheapest way to cover them for each
/// number skipped (by index), `None` where no plan skips exactly that many.
type Ways = Vec<Option<Step>>;

/// How many games `plan` shows: free ones and those it buys a pass for.
#[must_use]
pub fn games_shown(plan: &Plan) -> usize {
    plan.coverage
        .iter()
        .filter(|coverage| matches!(coverage, Coverage::Free | Coverage::Subscription(_)))
        .count()
}

/// The plans that show fewer of `games` (sorted by date) than the cheapest
/// plan for all of them, for less: each the cheapest that shows its number
/// of games, and cheaper than any plan showing more. Most games first, at
/// most [`MAX_FEWER`], and never a plan that buys nothing. Ties go to
/// fewer subscriptions. A game left out is marked [`Coverage::Missed`].
///
/// # Errors
///
/// As [`super::cheapest`].
pub fn fewer_games(
    games: &[WatchGame],
    offers: &[Offer],
    fan: FanMarket,
) -> Result<Vec<Plan>, String> {
    let search = Search::new(games, offers, fan)?;
    let count = search.needy.len();
    if count == 0 {
        return Ok(Vec::new());
    }
    let all = u32::MAX >> (32 - count);
    let mut memo = HashMap::new();
    let ways = ways(all, &search, &mut memo);
    let mut plans = Vec::new();
    let mut cheapest = ways.first().copied().flatten().map(|step| step.cents);
    for (skipped, step) in ways.iter().enumerate().skip(1) {
        let Some(step) = step else { continue };
        if cheapest.is_some_and(|cents| step.cents >= cents) {
            continue;
        }
        cheapest = Some(step.cents);
        if step.cents == 0 {
            // Skips every game that needs a subscription: buys nothing.
            break;
        }
        plans.push(read_back(&search, &memo, all, skipped));
        if plans.len() == MAX_FEWER {
            break;
        }
    }
    Ok(plans)
}

/// The ways to cover `uncovered` (a mask over `search.needy`), kept in
/// `memo` so a plan can be read back.
fn ways(uncovered: u32, search: &Search, memo: &mut HashMap<u32, Ways>) -> Ways {
    if uncovered == 0 {
        return vec![Some(Step {
            cents: 0,
            passes: 0,
            buy: None,
        })];
    }
    if let Some(found) = memo.get(&uncovered) {
        return found.clone();
    }
    let first = uncovered.trailing_zeros() as usize;
    let mut best: Ways = Vec::new();
    let mut offer = |skipped: usize, candidate: Step| {
        if best.len() <= skipped {
            best.resize(skipped + 1, None);
        }
        let better = best[skipped].is_none_or(|current| {
            (candidate.cents, candidate.passes) < (current.cents, current.passes)
        });
        if better {
            best[skipped] = Some(candidate);
        }
    };
    let skip = ways(uncovered & !(1 << first), search, memo);
    for (skipped, rest) in skip.iter().enumerate() {
        if let Some(rest) = rest {
            offer(skipped + 1, Step { buy: None, ..*rest });
        }
    }
    for &pass in &search.passes[first] {
        let after = ways(uncovered & !pass.shows, search, memo);
        let price = u64::from(search.offers[pass.offer].price_cents);
        for (skipped, rest) in after.iter().enumerate() {
            if let Some(rest) = rest {
                offer(
                    skipped,
                    Step {
                        cents: rest.cents + price,
                        passes: rest.passes + 1,
                        buy: Some(pass),
                    },
                );
            }
        }
    }
    memo.insert(uncovered, best.clone());
    best
}

/// The way to cover `uncovered` skipping `skipped`, or `None` when it is
/// all covered.
fn step_at(memo: &HashMap<u32, Ways>, uncovered: u32, skipped: usize) -> Option<Step> {
    if uncovered == 0 {
        return None;
    }
    memo.get(&uncovered)
        .and_then(|ways| ways.get(skipped).copied().flatten())
}

/// The plan that covers `all` skipping `skipped` games, from `memo`.
fn read_back(search: &Search, memo: &HashMap<u32, Ways>, all: u32, skipped: usize) -> Plan {
    let mut coverage = search.coverage.clone();
    let mut subscriptions = Vec::new();
    let mut uncovered = all;
    let mut left = skipped;
    let total = step_at(memo, all, skipped).map_or(0, |step| step.cents);
    while let Some(step) = step_at(memo, uncovered, left) {
        let first = uncovered.trailing_zeros() as usize;
        match step.buy {
            None => {
                coverage[search.needy[first]] = Coverage::Missed;
                uncovered &= !(1 << first);
                left -= 1;
            }
            Some(pass) => {
                let start = search.games[search.needy[first]].date;
                let bought: Vec<usize> = (0..search.needy.len())
                    .filter(|&position| pass.shows & uncovered & (1 << position) != 0)
                    .map(|position| search.needy[position])
                    .collect();
                for &game in &bought {
                    coverage[game] = Coverage::Subscription(subscriptions.len());
                }
                subscriptions.push(Subscription {
                    offer: pass.offer,
                    start,
                    cancel_by: match search.offers[pass.offer].period {
                        Period::Month => Some(add_days(start, MONTH_DAYS - 1)),
                        Period::Season => None,
                    },
                    games: bought,
                });
                uncovered &= !pass.shows;
            }
        }
    }
    Plan {
        total_cents: total,
        subscriptions,
        coverage,
    }
}

#[cfg(test)]
#[path = "fewer_tests.rs"]
mod tests;
