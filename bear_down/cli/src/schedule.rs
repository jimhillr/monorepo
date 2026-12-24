//! `games.csv` as every command reads it: nflverse's schedule with the
//! moved games and the last week's times as the league has them
//! (`bear_down_core::watch::with_league_slots`). The guide, the odds
//! Container, `stale` and the pages all parse it here, so they agree on
//! each kickoff and on the inputs key. The backtest alone reads the file as
//! it is: it needs no kickoffs.

use bear_down_core::Schedule;
use bear_down_core::watch::{BROADCASTS_2026, SeasonFile, with_league_slots};

/// Parses `games.csv`'s text.
///
/// # Errors
///
/// When it, or the committed season file, doesn't parse.
pub fn parse(csv: &str) -> anyhow::Result<Schedule> {
    let file = SeasonFile::parse(BROADCASTS_2026).map_err(anyhow::Error::msg)?;
    Ok(with_league_slots(&Schedule::parse(csv)?, &file))
}

/// Why `schedule` can't be trusted for new odds yet: most of the week's
/// games still to play have no betting line. nflverse now and then publishes
/// `games.csv` without them for one update, about 10 minutes (8 times from
/// 2026-12-07 to 2026-12-24), and odds built then fall back to Elo for the
/// whole week, so picks change and change back with no news (decision 0022).
/// `None` when the lines are there, and in the playoffs, whose lines come
/// after the matchup.
pub fn lines_lost(schedule: &Schedule) -> Option<String> {
    let season = schedule.latest_season()?;
    let week = season.current_week()?;
    let left: Vec<_> = week
        .remaining()
        .filter(|game| !game.game_type.is_playoff())
        .collect();
    let lost = left
        .iter()
        .filter(|game| game.spread_line.is_none())
        .count();
    (lost * 2 > left.len()).then(|| {
        format!(
            "games.csv has lost the betting lines of {lost} of week {}'s {} games still to play",
            week.number,
            left.len()
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Week 18 of 2025 not yet played, every game with its line.
    const GAMES: &str = include_str!("../fixtures/compute/games.csv");

    /// `GAMES` with only the first `keep` of the unplayed games' lines.
    fn with_lines(keep: usize) -> Option<String> {
        let mut schedule = match parse(GAMES) {
            Ok(schedule) => schedule.games().to_vec(),
            Err(error) => panic!("the fixture should parse: {error}"),
        };
        schedule
            .iter_mut()
            .filter(|game| game.season == 2025 && !game.is_played())
            .skip(keep)
            .for_each(|game| game.spread_line = None);
        lines_lost(&Schedule::from_games(schedule))
    }

    #[test]
    fn a_week_that_lost_most_of_its_lines_is_noticed() {
        // All 16 there, and a few not posted yet, as early in a week.
        assert_eq!(with_lines(16), None);
        assert_eq!(with_lines(14), None);
        assert_eq!(with_lines(8), None);
        // As on 2026-12-24 at 15:05 UTC: only Thursday's game kept its line.
        assert_eq!(
            with_lines(1).as_deref(),
            Some("games.csv has lost the betting lines of 15 of week 18's 16 games still to play")
        );
        assert!(with_lines(0).is_some());
    }
}
