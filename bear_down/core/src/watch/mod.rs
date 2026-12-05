//! The data behind "the cheapest way to watch every game" (BEAR-013): who
//! shows each game, what each service costs and where each team's home
//! market is. The plan is `docs/plans/2026-12-cheapest-way-to-watch.md`.

mod markets;
mod offers;
mod outlet;
mod season_file;

pub use markets::{Market, parse_markets};
pub use offers::{Offer, Period, parse_offers};
pub use outlet::{
    Broadcast, Outlet, Reach, Weekday, is_sunday_afternoon, sunday_afternoon_network, weekday,
    with_local_simulcast,
};
pub use season_file::{GameEntry, SeasonFile};

/// The committed 2026 season file.
pub const BROADCASTS_2026: &str = include_str!("../../../data/broadcasts/2026.toml");

/// The committed offers file.
pub const SERVICES: &str = include_str!("../../../data/watch/services.toml");

/// The committed markets file.
pub const MARKETS: &str = include_str!("../../../data/watch/markets.toml");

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

    #[test]
    fn committed_markets_cover_every_team() {
        assert_eq!(parse_markets(MARKETS).map(|markets| markets.len()), Ok(32));
    }
}
