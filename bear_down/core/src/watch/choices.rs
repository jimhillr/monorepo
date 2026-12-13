//! The cheapest plan and the runner-up (BEAR-013, phase 2 of
//! `docs/plans/2026-12-cheapest-way-to-watch.md`): the next cheapest plan
//! with a different set of services, so a fan can pay a little more for
//! convenience, such as one live-TV service instead of three streamers.
//!
//! Both come from the exact search in `solver.rs`, run over sets of
//! offers. The cheapest plan is the search over every offer; fewer
//! services then breaks a tie by trying the smallest sets of offers first.
//! A plan whose services differ from the cheapest plan's, and aren't just
//! more of them, leaves out at least one of its offers, so the runner-up
//! is the cheapest search that leaves out one.

use std::cmp::Reverse;

use super::cover::FanMarket;
use super::offers::Offer;
use super::solver::{Found, Plan, Search, WatchGame};

/// The most offers the search takes on, counting only those that show a
/// game a fan needs a subscription for. Ties try sets of them, so the
/// limit keeps that fast.
pub const MAX_OFFERS: usize = 12;

/// The most a runner-up may cost over the cheapest plan, in US cents
/// ($10, from the plan).
pub const RUNNER_UP_WITHIN_CENTS: u64 = 1_000;

/// The cheapest plan for one fan and, when there is one, the runner-up.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Choices {
    /// The cheapest plan: ties go to fewer subscriptions, then to fewer
    /// services, then to the services listed first.
    pub best: Plan,
    /// The next cheapest plan that doesn't buy every service `best` buys
    /// and costs at most [`RUNNER_UP_WITHIN_CENTS`] more, with the same
    /// ties. It shows the same games. `None` when there is no such plan.
    pub runner_up: Option<Plan>,
}

/// The cheapest plan that shows every game in `games` (sorted by date) to
/// a fan in `fan`'s market, and the runner-up.
///
/// # Errors
///
/// When `games` isn't in date order, more than
/// [`MAX_GAMES`](super::MAX_GAMES) games need a subscription, or more than
/// [`MAX_OFFERS`] offers show them.
pub fn choices(games: &[WatchGame], offers: &[Offer], fan: FanMarket) -> Result<Choices, String> {
    let search = Search::new(games, offers, fan)?;
    let useful = search.useful();
    if useful.count_ones() as usize > MAX_OFFERS || offers.len() > 32 {
        return Err(format!(
            "{} offers show these games; the most is {MAX_OFFERS}",
            useful.count_ones()
        ));
    }
    let sets = subsets_smallest_first(useful);
    let top = search
        .run(useful)
        .ok_or("the offers that show a game can't show them all")?;
    let best = fewest_services(&search, &sets, |_| true, &top).unwrap_or(top);
    let leaves_one_out = |set: u32| set & best.services != best.services;
    let runner_up = (0..32)
        .filter(|offer| best.services & (1 << offer) != 0)
        .filter_map(|offer| search.run(useful & !(1 << offer)))
        .min_by_key(|found| (found.plan.total_cents, found.passes))
        .filter(|found| found.plan.total_cents <= best.plan.total_cents + RUNNER_UP_WITHIN_CENTS)
        .map(|found| {
            fewest_services(&search, &sets, leaves_one_out, &found)
                .unwrap_or(found)
                .plan
        });
    Ok(Choices {
        best: best.plan,
        runner_up,
    })
}

/// Every subset of `mask`, smallest first, then by the lowest offers.
fn subsets_smallest_first(mask: u32) -> Vec<u32> {
    let mut sets = Vec::new();
    let mut set = mask;
    loop {
        sets.push(set);
        if set == 0 {
            break;
        }
        set = (set - 1) & mask;
    }
    sets.sort_by_key(|&set| (set.count_ones(), Reverse(set.reverse_bits())));
    sets
}

/// The plan from the smallest set in `sets` that `keep` accepts and whose
/// search matches `target`'s price and number of subscriptions.
fn fewest_services(
    search: &Search,
    sets: &[u32],
    keep: impl Fn(u32) -> bool,
    target: &Found,
) -> Option<Found> {
    sets.iter()
        .filter(|&&set| set.count_ones() <= target.services.count_ones() && keep(set))
        .filter_map(|&set| search.run(set))
        .find(|found| {
            (found.plan.total_cents, found.passes) == (target.plan.total_cents, target.passes)
        })
}

#[cfg(test)]
#[path = "choices_tests.rs"]
mod tests;
