//! What the watch freshness evals check (BEAR-013, phase 4 of
//! `docs/plans/2026-12-cheapest-way-to-watch.md`): in season, no price in
//! `data/watch/services.toml` checked over 45 days ago, and no game still to
//! be played without an outlet or with a kickoff its channel can't show. A wrong answer costs a fan real money, so
//! the build reports them and a `cd` eval fails on each.

use super::calendar::{add_days, day_number};
use super::offers::Offer;
use super::season_file::SeasonFile;
use super::slots::kickoffs_to_check;
use super::team_games::LAST_WEEK;
use crate::games::{Date, GameType, Season};

/// The oldest a price may be, in days, while the season is on.
pub const MAX_PRICE_AGE_DAYS: i64 = 45;

/// How long before the first game prices must be fresh, in days: fans plan
/// their subscriptions before kickoff.
pub const PRESEASON_DAYS: i64 = 14;

/// An offer whose price is overdue for a check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StaleOffer {
    /// The offer's id in the offers file.
    pub id: String,
    /// When its price was last checked.
    pub checked: Date,
    /// How many days ago that was.
    pub age_days: i64,
}

/// What is out of date on `today`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Freshness {
    /// From two weeks before the first game until the last game is played.
    /// Out of season nothing is reported.
    pub in_season: bool,
    /// Offers checked over [`MAX_PRICE_AGE_DAYS`] ago, oldest first.
    pub stale_offers: Vec<StaleOffer>,
    /// Ids of regular-season games still to be played that neither the
    /// season file nor the Sunday afternoon rule gives an outlet, in date
    /// order.
    pub games_without_outlet: Vec<String>,
    /// Ids of regular-season games still to be played whose day or time
    /// can't be right for their channel, or isn't set when it should be.
    pub kickoffs_to_check: Vec<String>,
}

/// Checks `offers` and the outlets of `season`'s remaining games on
/// `today`.
///
/// # Errors
///
/// When an offer's `checked` is not a date.
pub fn freshness(
    season: &Season,
    file: &SeasonFile,
    offers: &[Offer],
    today: Date,
) -> Result<Freshness, String> {
    let in_season = is_in_season(season, today);
    if !in_season {
        return Ok(Freshness {
            in_season,
            stale_offers: Vec::new(),
            games_without_outlet: Vec::new(),
            kickoffs_to_check: Vec::new(),
        });
    }
    let mut stale_offers = Vec::new();
    for offer in offers {
        let checked = offer.checked_on()?;
        let age_days = day_number(today) - day_number(checked);
        if age_days > MAX_PRICE_AGE_DAYS {
            stale_offers.push(StaleOffer {
                id: offer.id.clone(),
                checked,
                age_days,
            });
        }
    }
    stale_offers.sort_by(|a, b| (b.age_days, &a.id).cmp(&(a.age_days, &b.id)));
    Ok(Freshness {
        in_season,
        stale_offers,
        games_without_outlet: games_without_outlet(season, file),
        kickoffs_to_check: kickoffs_to_check(season, file),
    })
}

/// Whether fans are planning or watching `season` on `today`.
fn is_in_season(season: &Season, today: Date) -> bool {
    let Some(first) = season.games().iter().map(|game| game.gameday).min() else {
        return false;
    };
    season.remaining().next().is_some() && today >= add_days(first, -PRESEASON_DAYS)
}

/// The remaining regular-season games with no outlet. The last week's
/// slots are set only once the week before is played, so its games count
/// only from then.
fn games_without_outlet(season: &Season, file: &SeasonFile) -> Vec<String> {
    let last_week_is_set = season
        .week(LAST_WEEK - 1)
        .is_none_or(|week| week.remaining().next().is_none());
    let mut games: Vec<_> = season
        .remaining()
        .filter(|game| game.game_type == GameType::Regular)
        .filter(|game| {
            if game.week >= LAST_WEEK {
                // The Sunday afternoon rule would guess, so only the file counts.
                last_week_is_set && file.entry(&game.id).is_none()
            } else {
                file.broadcasts(game).is_empty()
            }
        })
        .collect();
    games.sort_by_key(|game| (game.gameday, game.gametime.map(|k| (k.hour, k.minute))));
    games.into_iter().map(|game| game.id.clone()).collect()
}

#[cfg(test)]
#[path = "freshness_tests.rs"]
mod tests;
