//! The cheapest set of subscriptions that shows every remaining game
//! (BEAR-013, phase 2 of `docs/plans/2026-12-cheapest-way-to-watch.md`).
//!
//! A monthly offer is a 30-day pass a fan can start on any game day and
//! cancel before it renews; a season offer is one pass for the rest of the
//! season. The search is exact: dynamic programming over the set of games
//! still uncovered, always branching on the earliest one and trying only
//! the passes that show it. A pass that shows the earliest uncovered game
//! never does worse by starting on that game's day, since every game still
//! uncovered is on or after it, so starting there is enough.

use std::collections::HashMap;

use super::calendar::{add_days, day_number};
use super::cover::{FanMarket, is_free, shows};
use super::offers::{Offer, Period};
use super::outlet::Broadcast;
use crate::games::Date;

/// How long a monthly pass lasts, counting the day it starts.
pub const MONTH_DAYS: i64 = 30;

/// The most games that need a subscription the solver takes on. A team
/// has at most 17 regular-season games; the limit keeps the search fast.
pub const MAX_GAMES: usize = 24;

/// One of the team's remaining games and how it is shown.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WatchGame {
    /// The nflverse game id.
    pub id: String,
    /// The day it is played.
    pub date: Date,
    /// How it is shown; empty when nobody knows yet (week 18 before its
    /// slots are set, or a game the data doesn't cover).
    pub broadcasts: Vec<Broadcast>,
}

/// One subscription in a plan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Subscription {
    /// The offer, as an index into the offers passed in.
    pub offer: usize,
    /// The day to subscribe: the first game it is bought for.
    pub start: Date,
    /// The last day before a monthly offer renews (`start` plus 29 days),
    /// or `None` for a season offer.
    pub cancel_by: Option<Date>,
    /// The games it is bought for, as indices into the games passed in.
    pub games: Vec<usize>,
}

/// How a fan sees one game under a plan.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Coverage {
    /// Free to anyone (a national game on `YouTube`).
    Free,
    /// On the plan's subscription with this index.
    Subscription(usize),
    /// No offer shows it to this fan.
    Unavailable,
    /// Its outlet isn't known yet.
    Unknown,
    /// A plan for fewer games leaves it out, though an offer shows it.
    Missed,
}

/// The cheapest plan for one fan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan {
    /// The total price in US cents.
    pub total_cents: u64,
    /// The subscriptions, in date order.
    pub subscriptions: Vec<Subscription>,
    /// How each game passed in is seen, in the same order.
    pub coverage: Vec<Coverage>,
}

/// A pass the search can buy: an offer started on a game, and the games it
/// then shows, as a mask over the games that need a subscription.
#[derive(Debug, Clone, Copy)]
pub(super) struct Pass {
    pub offer: usize,
    pub shows: u32,
}

/// The best way to cover a set of games: price, then number of passes, and
/// the first pass to buy.
#[derive(Debug, Clone, Copy)]
struct Best {
    cents: u64,
    passes: u32,
    first: Option<Pass>,
}

const NOTHING_LEFT: Best = Best {
    cents: 0,
    passes: 0,
    first: None,
};

/// The cheapest plan that shows every game in `games` (sorted by date) to
/// a fan in `fan`'s market. Ties go to fewer subscriptions, then to fewer
/// services, then to the services listed first. Games that are free,
/// unavailable or not yet known are left out of the total and marked in
/// `coverage`.
///
/// # Errors
///
/// When `games` isn't in date order, more than [`MAX_GAMES`] games need a
/// subscription, or more than [`super::MAX_OFFERS`] offers show them.
pub fn cheapest(games: &[WatchGame], offers: &[Offer], fan: FanMarket) -> Result<Plan, String> {
    Ok(super::choices(games, offers, fan)?.best)
}

/// The games one fan needs a subscription for, and every pass that could
/// show them: what each search over a set of offers starts from.
pub(super) struct Search<'a> {
    pub games: &'a [WatchGame],
    pub offers: &'a [Offer],
    /// How each game is seen before anything is bought.
    pub coverage: Vec<Coverage>,
    /// The games that need a subscription, as indices into `games`.
    pub needy: Vec<usize>,
    /// For each game in `needy`, the passes that start on it.
    pub passes: Vec<Vec<Pass>>,
}

/// A plan the search found with the offers it was allowed.
pub(super) struct Found {
    /// The plan.
    pub plan: Plan,
    /// How many subscriptions it buys.
    pub passes: u32,
    /// The offers it buys, as a mask over offer indices.
    pub services: u32,
}

impl<'a> Search<'a> {
    /// Sorts `games` into free, unavailable, unknown and needing a
    /// subscription, and lists every pass.
    ///
    /// # Errors
    ///
    /// When `games` isn't in date order, or more than [`MAX_GAMES`] games
    /// need a subscription.
    pub fn new(
        games: &'a [WatchGame],
        offers: &'a [Offer],
        fan: FanMarket,
    ) -> Result<Self, String> {
        if games.windows(2).any(|pair| pair[0].date > pair[1].date) {
            return Err("games are not in date order".into());
        }
        let mut coverage = vec![Coverage::Unknown; games.len()];
        let mut needy = Vec::new();
        for (index, game) in games.iter().enumerate() {
            coverage[index] = if game.broadcasts.is_empty() {
                Coverage::Unknown
            } else if game.broadcasts.iter().any(|&broadcast| is_free(broadcast)) {
                Coverage::Free
            } else if offers.iter().any(|offer| shows_game(offer, game, fan)) {
                needy.push(index);
                continue;
            } else {
                Coverage::Unavailable
            };
        }
        if needy.len() > MAX_GAMES {
            return Err(format!(
                "{} games need a subscription; the most is {MAX_GAMES}",
                needy.len()
            ));
        }
        let passes = passes_by_first_game(games, &needy, offers, fan);
        Ok(Self {
            games,
            offers,
            coverage,
            needy,
            passes,
        })
    }

    /// The offers that show at least one game that needs a subscription,
    /// as a mask over offer indices.
    pub fn useful(&self) -> u32 {
        self.passes
            .iter()
            .flatten()
            .fold(0, |mask, pass| mask | (1 << pass.offer))
    }

    /// The cheapest plan that buys only the offers in `allowed` (a mask
    /// over offer indices), or `None` when they can't show every game that
    /// needs a subscription.
    pub fn run(&self, allowed: u32) -> Option<Found> {
        let starts = |first: &Vec<Pass>| first.iter().any(|pass| allowed & (1 << pass.offer) != 0);
        if !self.passes.iter().all(starts) {
            return None;
        }
        let all = if self.needy.is_empty() {
            0
        } else {
            u32::MAX >> (32 - self.needy.len())
        };
        let mut memo = HashMap::new();
        let best = solve(all, &self.passes, self.offers, allowed, &mut memo);
        let mut coverage = self.coverage.clone();
        let mut subscriptions = Vec::new();
        let mut services = 0;
        let mut uncovered = all;
        let mut step = best;
        while let Some(pass) = step.first {
            let first = uncovered.trailing_zeros() as usize;
            let start = self.games[self.needy[first]].date;
            let bought: Vec<usize> = (0..self.needy.len())
                .filter(|&position| pass.shows & uncovered & (1 << position) != 0)
                .map(|position| self.needy[position])
                .collect();
            for &game in &bought {
                coverage[game] = Coverage::Subscription(subscriptions.len());
            }
            services |= 1 << pass.offer;
            subscriptions.push(Subscription {
                offer: pass.offer,
                start,
                cancel_by: match self.offers[pass.offer].period {
                    Period::Month => Some(add_days(start, MONTH_DAYS - 1)),
                    Period::Season => None,
                },
                games: bought,
            });
            uncovered &= !pass.shows;
            step = memo.get(&uncovered).copied().unwrap_or(NOTHING_LEFT);
        }
        Some(Found {
            plan: Plan {
                total_cents: best.cents,
                subscriptions,
                coverage,
            },
            passes: best.passes,
            services,
        })
    }
}

/// Whether `offer` shows any of `game`'s broadcasts to the fan.
fn shows_game(offer: &Offer, game: &WatchGame, fan: FanMarket) -> bool {
    game.broadcasts
        .iter()
        .any(|&broadcast| shows(offer, broadcast, fan))
}

/// For each game that needs a subscription (by position in `needy`), every
/// pass that starts on it and shows it, with the later games it also shows.
fn passes_by_first_game(
    games: &[WatchGame],
    needy: &[usize],
    offers: &[Offer],
    fan: FanMarket,
) -> Vec<Vec<Pass>> {
    needy
        .iter()
        .enumerate()
        .map(|(first, &start_game)| {
            let start = day_number(games[start_game].date);
            offers
                .iter()
                .enumerate()
                .filter(|(_, offer)| shows_game(offer, &games[start_game], fan))
                .map(|(offer_index, offer)| {
                    let mut mask = 0u32;
                    for (position, &game) in needy.iter().enumerate().skip(first) {
                        let in_window = match offer.period {
                            Period::Month => day_number(games[game].date) - start < MONTH_DAYS,
                            Period::Season => true,
                        };
                        if in_window && shows_game(offer, &games[game], fan) {
                            mask |= 1 << position;
                        }
                    }
                    Pass {
                        offer: offer_index,
                        shows: mask,
                    }
                })
                .collect()
        })
        .collect()
}

/// The cheapest way to cover the games in `uncovered` with the offers in
/// `allowed`, remembered in `memo` so the plan can be read back. The
/// caller checks that every game has an allowed pass.
fn solve(
    uncovered: u32,
    passes: &[Vec<Pass>],
    offers: &[Offer],
    allowed: u32,
    memo: &mut HashMap<u32, Best>,
) -> Best {
    if uncovered == 0 {
        return NOTHING_LEFT;
    }
    if let Some(&best) = memo.get(&uncovered) {
        return best;
    }
    let first = uncovered.trailing_zeros() as usize;
    let mut best: Option<Best> = None;
    for &pass in passes[first]
        .iter()
        .filter(|pass| allowed & (1 << pass.offer) != 0)
    {
        let rest = solve(uncovered & !pass.shows, passes, offers, allowed, memo);
        let candidate = Best {
            cents: rest.cents + u64::from(offers[pass.offer].price_cents),
            passes: rest.passes + 1,
            first: Some(pass),
        };
        if best.is_none_or(|best| (candidate.cents, candidate.passes) < (best.cents, best.passes)) {
            best = Some(candidate);
        }
    }
    // Every game has an allowed pass, so `best` is set.
    let best = best.unwrap_or(Best {
        cents: u64::MAX / 2,
        passes: u32::MAX / 2,
        first: None,
    });
    memo.insert(uncovered, best);
    best
}

#[cfg(test)]
#[path = "solver_tests.rs"]
pub(super) mod tests;
