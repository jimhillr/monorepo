//! A team's remaining games, with how each is shown, for the solver.

use super::season_file::SeasonFile;
use super::solver::WatchGame;
use crate::games::{GameType, Season};

/// The last regular-season week. Its slots are set only after the week
/// before, so its games count as not yet known until the season file
/// lists them (the Sunday afternoon rule would guess).
pub const LAST_WEEK: u8 = 18;

/// `team`'s regular-season games not yet played, in date order, with
/// their broadcasts from `file`. Playoff games are left out until their
/// networks are known.
#[must_use]
pub fn remaining_games(season: &Season, file: &SeasonFile, team: &str) -> Vec<WatchGame> {
    let mut games: Vec<_> = season
        .remaining()
        .filter(|game| game.game_type == GameType::Regular && game.involves(team))
        .collect();
    games.sort_by_key(|game| (game.gameday, game.gametime.map(|k| (k.hour, k.minute))));
    games
        .into_iter()
        .map(|game| WatchGame {
            id: game.id.clone(),
            date: game.gameday,
            broadcasts: if game.week >= LAST_WEEK && file.entry(&game.id).is_none() {
                Vec::new()
            } else {
                file.broadcasts(game)
            },
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::games::Schedule;
    use crate::watch::outlet::{Outlet, Reach};

    const HEADER: &str = "game_id,season,game_type,week,gameday,gametime,away_team,away_score,home_team,home_score,location,result,spread_line,div_game";

    fn row(
        id: &str,
        week: u8,
        day: &str,
        time: &str,
        away: &str,
        home: &str,
        score: &str,
    ) -> String {
        let (away_score, home_score) = score.split_once('-').unwrap_or(("", ""));
        format!(
            "{id},2026,REG,{week},{day},{time},{away},{away_score},{home},{home_score},Home,,,0"
        )
    }

    #[test]
    fn lists_unplayed_games_and_leaves_week_18_unknown() -> Result<(), String> {
        let csv = [
            HEADER.to_owned(),
            row(
                "2026_14_CHI_GB",
                14,
                "2026-12-06",
                "13:00",
                "CHI",
                "GB",
                "20-17",
            ),
            row("2026_15_KC_CHI", 15, "2026-12-13", "13:00", "KC", "CHI", ""),
            row("2026_16_GB_CHI", 16, "2026-12-25", "20:15", "GB", "CHI", ""),
            row(
                "2026_15_DET_MIN",
                15,
                "2026-12-13",
                "13:00",
                "DET",
                "MIN",
                "",
            ),
            row(
                "2026_18_CHI_DET",
                18,
                "2027-01-10",
                "13:00",
                "CHI",
                "DET",
                "",
            ),
        ]
        .join("\n");
        let schedule = Schedule::parse(&csv).map_err(|error| error.to_string())?;
        let season = schedule.latest_season().ok_or("no season")?;
        let file = SeasonFile::parse(
            "season = 2026\n[[game]]\nid = \"2026_16_GB_CHI\"\noutlets = [\"NETFLIX\"]\n\
             source = \"https://example.com\"\nchecked = \"2026-12-05\"\n",
        )?;
        let games = remaining_games(&season, &file, "CHI");
        let ids: Vec<&str> = games.iter().map(|game| game.id.as_str()).collect();
        assert_eq!(ids, ["2026_15_KC_CHI", "2026_16_GB_CHI", "2026_18_CHI_DET"]);
        assert_eq!(games[0].broadcasts[0].outlet, Outlet::Cbs);
        assert_eq!(games[0].broadcasts[0].reach, Reach::Regional);
        assert_eq!(games[1].broadcasts[0].outlet, Outlet::Netflix);
        assert_eq!(games[2].broadcasts, Vec::new());
        Ok(())
    }
}
