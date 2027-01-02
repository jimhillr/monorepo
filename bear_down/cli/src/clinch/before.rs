//! The sides the rules took before the week's first game, for the week's
//! finished games on Schedule: the page named those sides, so a result is
//! good or bad for them, whatever the odds made of it (decision 0024,
//! point 3).

use bear_down_core::{Schedule, Team};

use super::{Clinch, section};
use crate::week_ahead::PlayedEntry;

/// `team`'s section as it was before the first game of the week being
/// played. `None` until a game of that week has finished, when the guide's
/// own section is the same thing.
fn before_week(schedule: &Schedule, team: Team) -> Option<Clinch> {
    let season = schedule.latest_season()?;
    let week = season.current_week()?;
    if !week.games().iter().any(|game| game.is_played()) {
        return None;
    }
    let before = schedule.as_of(season.year, week.number).ok()?;
    section(&before.latest_season()?, team)
}

/// Puts the side the rules took into each of `played`, `team`'s finished
/// games of the week.
pub fn fill(played: &mut [PlayedEntry], schedule: &Schedule, team: Team) {
    if played.is_empty() {
        return;
    }
    let before = before_week(schedule, team);
    for game in played {
        let side = before.as_ref().and_then(|before| before.side(&game.id));
        game.by_rules = side.map(|side| side.root_for.clone());
    }
}

/// The same for a stored guide, whose row an older build may have written.
pub fn refresh_before(guide: &mut serde_json::Value, schedule: &Schedule, team: Team) {
    let games = guide
        .get_mut("played")
        .and_then(|games| games.as_array_mut());
    let Some(games) = games.filter(|games| !games.is_empty()) else {
        return;
    };
    let before = before_week(schedule, team);
    for game in games.iter_mut().filter_map(|game| game.as_object_mut()) {
        let side = game
            .get("id")
            .and_then(|id| id.as_str())
            .and_then(|id| before.as_ref()?.side(id))
            .map(|side| side.root_for.clone());
        match side {
            Some(side) => game.insert("by_rules".to_string(), side.into()),
            None => game.remove("by_rules"),
        };
    }
}

#[cfg(test)]
mod tests {
    use bear_down_core::Score;

    use super::*;

    /// The 2026 season through week 15, with the Bears 11-3.
    const WEEK_15: &str = include_str!("../../../core/fixtures/season-2026-week-15.csv");

    /// Week 16 with one game over, and that game.
    fn one_final(side: &str) -> (Schedule, String) {
        let schedule = Schedule::parse(WEEK_15).unwrap_or_else(|error| panic!("{error}"));
        let mut games = schedule.games().to_vec();
        let over = games.iter_mut().find(|game| {
            game.week == 16 && [&game.away_team, &game.home_team].contains(&&side.to_string())
        });
        let Some(over) = over else {
            panic!("{side} plays in week 16");
        };
        over.score = Some(Score { home: 3, away: 30 });
        let id = over.id.clone();
        (Schedule::from_games(games), id)
    }

    #[test]
    fn a_finished_game_keeps_the_side_the_rules_took_before_the_week() {
        let schedule = Schedule::parse(WEEK_15).unwrap_or_else(|error| panic!("{error}"));
        assert!(before_week(&schedule, Team::BEARS).is_none());
        let week = schedule
            .latest_season()
            .and_then(|season| section(&season, Team::BEARS));
        let Some(side) = week.as_ref().and_then(|week| week.moves.first()) else {
            panic!("the Bears' week 16 has a game with a side");
        };
        let (schedule, id) = one_final(&side.root_for);
        assert_eq!(id, side.id);
        let mut guide = serde_json::json!({"team": "CHI", "played": [
            {"id": id, "away_score": 30},
            {"id": "2026_16_NO_ONE", "by_rules": "KC"},
        ]});
        refresh_before(&mut guide, &schedule, Team::BEARS);
        assert_eq!(guide["played"][0]["by_rules"], side.root_for);
        assert_eq!(guide["played"][0]["away_score"], 30);
        // A side from a build that knew less goes.
        assert_eq!(
            guide["played"][1],
            serde_json::json!({"id": "2026_16_NO_ONE"})
        );
        // A guide with no finished game stays as it is.
        let mut none = serde_json::json!({"team": "CHI"});
        refresh_before(&mut none, &schedule, Team::BEARS);
        assert_eq!(none, serde_json::json!({"team": "CHI"}));
    }
}
