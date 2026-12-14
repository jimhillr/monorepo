//! Market-informed ratings (decision 0020): what the betting lines for this
//! week and next say about each team, carried into every later game.
//!
//! The simulator plays games with a line by the line and every later game
//! by Elo. When the line says a team is much better or worse than its Elo
//! rating (a quarterback out, a trade), Elo snapped back to the old rating
//! two weeks out. [`market_ratings`] moves each team's rating
//! [`EloParams::market_weight`] of the way toward what its lines imply, for
//! the rest of the simulated season. The tuning is in `docs/elo-tuning.md`.

use std::collections::HashMap;

use crate::elo::{EloParams, Ratings, franchise};
use crate::games::{Game, Schedule};
use crate::sim::spread_win_probability;

/// The most sure a line is read as, so a huge spread can't imply an
/// unbounded Elo gap.
const LINE_CLAMP: f64 = 0.01;

/// The home team's Elo edge, home field included, that gives the same win
/// chance as a line of `spread` (the home team's expected margin).
#[must_use]
pub fn line_edge(spread: f64) -> f64 {
    let p = spread_win_probability(spread).clamp(LINE_CLAMP, 1.0 - LINE_CLAMP);
    400.0 * (p / (1.0 - p)).log10()
}

/// For each team with a line in `games`, the Elo points its lines put it
/// above (or below) its Elo rating: each game's gap between the line's edge
/// and Elo's is split evenly between the two teams, and a team with two
/// games gets the mean of its two shares. Games without a line are skipped.
#[must_use]
pub fn line_gaps(ratings: &Ratings, games: &[&Game]) -> HashMap<String, f64> {
    let mut sums: HashMap<String, (f64, u32)> = HashMap::new();
    for game in games {
        let Some(spread) = game.spread_line else {
            continue;
        };
        let gap = line_edge(spread) - ratings.elo_home_edge(game);
        for (team, share) in [(&game.home_team, gap / 2.0), (&game.away_team, -gap / 2.0)] {
            let sum = sums.entry(franchise(team).to_owned()).or_default();
            sum.0 += share;
            sum.1 += 1;
        }
    }
    sums.into_iter()
        .map(|(team, (total, games))| (team, total / f64::from(games)))
        .collect()
}

/// [`Ratings::from_schedule`] with each team moved
/// [`EloParams::market_weight`] of its [`line_gaps`] toward its betting
/// lines in the latest season's current week and the next (the lines
/// [`Schedule::as_of`] keeps, so the backtest sees exactly this). With no
/// unplayed game left, or a weight of 0, it is Elo alone.
#[must_use]
pub fn market_ratings(schedule: &Schedule, params: EloParams) -> Ratings {
    let ratings = Ratings::from_schedule(schedule, params);
    let Some(season) = schedule.latest_season() else {
        return ratings;
    };
    let Some(week) = season.current_week().map(|week| week.number) else {
        return ratings;
    };
    let lined: Vec<&Game> = season
        .regular_season()
        .filter(|game| !game.is_played() && (game.week == week || game.week == week + 1))
        .collect();
    let shifts = line_gaps(&ratings, &lined)
        .into_iter()
        .map(|(team, gap)| (team, params.market_weight * gap))
        .collect();
    ratings.with_market(shifts)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elo::win_probability;

    const SEASONS: &str = include_str!("../fixtures/seasons.csv");

    fn close(actual: f64, expected: f64) {
        assert!(
            (actual - expected).abs() < 1e-9,
            "expected {expected}, got {actual}"
        );
    }

    fn schedule() -> Schedule {
        Schedule::parse(SEASONS).unwrap_or_else(|error| panic!("seasons.csv: {error}"))
    }

    #[test]
    fn a_line_edge_gives_the_lines_win_chance() {
        // The normal CDF is an approximation good to about 1e-7.
        assert!(line_edge(0.0).abs() < 1e-3);
        for spread in [-10.0, -3.0, 2.5, 7.0] {
            close(
                win_probability(line_edge(spread)),
                spread_win_probability(spread),
            );
        }
        close(line_edge(6.0), -line_edge(-6.0));
        // A 60-point line is read as 99%, not certain.
        assert!(line_edge(60.0) < 800.0);
    }

    #[test]
    fn at_full_weight_a_lone_game_plays_like_its_line() {
        let before = schedule()
            .as_of(2023, 10)
            .unwrap_or_else(|error| panic!("{error}"));
        let elo = Ratings::from_schedule(&before, EloParams::default());
        let season = before.latest_season().unwrap_or_else(|| panic!("2023"));
        let game = season
            .regular_season()
            .find(|game| game.week == 10 && game.spread_line.is_some())
            .unwrap_or_else(|| panic!("a week 10 game with a line"));
        let gaps = line_gaps(&elo, &[game]);
        let shifted = elo.with_market(gaps);
        let spread = game.spread_line.unwrap_or(f64::NAN);
        close(shifted.home_edge(game), line_edge(spread));
        // Results still update Elo alone.
        close(shifted.elo_home_edge(game), elo.elo_home_edge(game));
    }

    #[test]
    fn only_this_week_and_next_move_ratings() {
        let full = schedule();
        let before = full
            .as_of(2024, 6)
            .unwrap_or_else(|error| panic!("{error}"));
        let params = EloParams::default();
        let market = market_ratings(&before, params);
        let elo = Ratings::from_schedule(&before, params);
        let season = before.latest_season().unwrap_or_else(|| panic!("2024"));
        let mut moved = 0;
        for game in season.regular_season().filter(|game| game.week >= 6) {
            let lined = game.week <= 7;
            assert_eq!(game.spread_line.is_some(), lined, "{}", game.id);
            if lined && (market.home_edge(game) - elo.home_edge(game)).abs() > 1e-9 {
                moved += 1;
            }
        }
        assert!(moved > 20, "only {moved} games moved");
        // Weight 0 is Elo alone.
        let off = market_ratings(
            &before,
            EloParams {
                market_weight: 0.0,
                ..params
            },
        );
        for game in season.regular_season() {
            close(off.home_edge(game), elo.home_edge(game));
        }
        assert_eq!(market.without_market(), elo);
    }

    #[test]
    fn a_finished_season_is_elo_alone() {
        let full = schedule();
        let params = EloParams::default();
        assert_eq!(
            market_ratings(&full, params),
            Ratings::from_schedule(&full, params)
        );
    }
}
