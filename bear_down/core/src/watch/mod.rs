//! The data behind "the cheapest way to watch every game" (BEAR-013): who
//! shows each game, what each service costs and where each team's home
//! market is, and the cheapest plan to watch them. The plan is `docs/plans/2026-12-cheapest-way-to-watch.md`.

mod calendar;
mod choices;
mod cover;
mod cross_flex;
mod deals;
mod fewer;
mod flex;
mod flex_risk;
mod freshness;
mod markets;
mod offers;
mod outlet;
mod season_file;
mod slots;
mod solver;
mod team_games;

pub use calendar::{add_days, day_number, from_day_number};
pub use choices::{Choices, MAX_OFFERS, RUNNER_UP_WITHIN_CENTS, choices};
pub use cover::{FanMarket, is_free, shows};
pub use cross_flex::{
    CROSS_WEEKS, CrossFlex, CrossHeldOut, CrossModel, PRIOR_GAMES, RECENT_SEASONS, cross_band,
    cross_notice_days, fit_cross, held_out_cross, parse_cross,
};
pub use deals::{Deal, StaleDeal, parse_deals, stale_deals};
pub use fewer::{MAX_FEWER, fewer_games, games_shown};
pub use flex::{
    Candidate, Flex, FlexModel, HeldOut, HeldOutScores, MAX_CHANCE, MIN_COMPLETE_SEASONS,
    STAKES_EDGES, STAKES_WEEKS_AHEAD, Window, candidates, fit, held_out, parse_complete_seasons,
    parse_history, rule_network, settled_slots, simulated_playoff_odds, stakes_bin,
};
pub use flex_risk::{
    FanGames, FlexRisk, GameRisk, Move, RobustPlan, WARN_ABOVE, flex_losses, flex_risk, moved_date,
    plan_shows, sunday_of,
};
pub use freshness::{Freshness, MAX_PRICE_AGE_DAYS, PRESEASON_DAYS, StaleOffer, freshness};
pub use markets::{Market, parse_markets};
pub use offers::{Offer, Period, parse_offers};
pub use outlet::{
    Broadcast, Outlet, Reach, Weekday, is_sunday_afternoon, sunday_afternoon_network, weekday,
    with_local_simulcast,
};
pub use season_file::{GameEntry, SeasonFile};
pub use slots::{Moved, with_league_slots};
pub use solver::{Coverage, MAX_GAMES, MONTH_DAYS, Plan, Subscription, WatchGame, cheapest};
pub use team_games::{LAST_WEEK, remaining_games};

/// The committed 2026 season file.
pub const BROADCASTS_2026: &str = include_str!("../../../data/broadcasts/2026.toml");

/// The committed offers file.
pub const SERVICES: &str = include_str!("../../../data/watch/services.toml");

/// The committed deals file.
pub const DEALS: &str = include_str!("../../../data/watch/deals.toml");

/// The committed markets file.
pub const MARKETS: &str = include_str!("../../../data/watch/markets.toml");

/// The committed flex history.
pub const FLEX_HISTORY: &str = include_str!("../../../data/flex/history.csv");

/// The committed Sunday afternoon cross-flexes (CBS to FOX or back).
pub const FLEX_CROSS: &str = include_str!("../../../data/flex/cross.csv");

/// The committed list of seasons the flex history lists in full.
pub const FLEX_SEASONS: &str = include_str!("../../../data/flex/seasons.toml");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn committed_season_file_parses() -> Result<(), String> {
        let file = SeasonFile::parse(BROADCASTS_2026)?;
        assert_eq!(file.season, 2026);
        assert!(file.entries().count() > 0);
        Ok(())
    }

    #[test]
    fn committed_offers_parse() -> Result<(), String> {
        let offers = parse_offers(SERVICES)?;
        assert!(offers.iter().any(|offer| offer.out_of_market_sundays));
        assert!(
            offers
                .iter()
                .any(|offer| offer.carries.contains(&Outlet::Local))
        );
        Ok(())
    }

    /// An outlet no offer carries would tell a fan nothing shows the game.
    #[test]
    fn committed_offers_carry_every_listed_outlet() -> Result<(), String> {
        let file = SeasonFile::parse(BROADCASTS_2026)?;
        let offers = parse_offers(SERVICES)?;
        for entry in file.entries() {
            for outlet in &entry.outlets {
                assert!(
                    offers.iter().any(|offer| offer.carries.contains(outlet)),
                    "{}: no offer carries {outlet}",
                    entry.id
                );
            }
        }
        Ok(())
    }

    #[test]
    fn committed_deals_parse() -> Result<(), String> {
        let offers = parse_offers(SERVICES)?;
        assert!(!parse_deals(DEALS, &offers)?.is_empty());
        Ok(())
    }

    #[test]
    fn committed_markets_cover_every_team() {
        assert_eq!(parse_markets(MARKETS).map(|markets| markets.len()), Ok(32));
    }
}
