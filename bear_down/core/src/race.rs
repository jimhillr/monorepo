//! Who is still in the playoff race, worked out from the schedule and
//! standings alone, with no simulation. Every answer is certain: a team is
//! only called eliminated once enough teams are already ahead of its best
//! possible finish, and only called clinched once too few teams can still
//! catch it. Ties on record are counted against the team, so a team out (or
//! in) only on tiebreakers still shows as in the hunt until its last game.
//!
//! The relevance pass (`relevance.rs`) uses [`Race::alive`] to close links,
//! and the standings page (`bear_down standings`, decision 0018) shows
//! [`Race::status`] beside every team.

use crate::games::Season;
use crate::standings::{Division, Standings, Team, wild_cards};

/// Where a team stands in the playoff race.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    /// It has won its division, whatever happens in its games left.
    ClinchedDivision,
    /// It has a playoff spot, whatever happens, but not yet its division.
    ClinchedPlayoffs,
    /// It can still make the playoffs and hasn't made them for sure.
    InTheHunt,
    /// It can't make the playoffs in any possible season.
    Eliminated,
}

impl Status {
    /// The status as fans say it.
    pub fn name(self) -> &'static str {
        match self {
            Status::ClinchedDivision => "Clinched division",
            Status::ClinchedPlayoffs => "Clinched playoff spot",
            Status::InTheHunt => "In the hunt",
            Status::Eliminated => "Eliminated",
        }
    }
}

/// Teams' standing in the race: current points and the most they can
/// still reach, in half wins (a tie is one half win).
pub struct Race {
    points: [u32; 32],
    max_points: [u32; 32],
    seeds: usize,
    wild_cards: usize,
}

impl Race {
    /// The race in `season` as `standings` has it.
    pub fn new(season: &Season<'_>, standings: &Standings) -> Self {
        let mut points = [0; 32];
        let mut max_points = [0; 32];
        for team in Team::all() {
            let record = standings.record(team);
            points[team.index()] = 2 * record.wins + record.ties;
        }
        max_points.copy_from_slice(&points);
        for game in season.regular_season().filter(|game| !game.is_played()) {
            for abbr in [&game.home_team, &game.away_team] {
                if let Some(team) = Team::from_abbr(abbr) {
                    max_points[team.index()] += 2;
                }
            }
        }
        Race {
            points,
            max_points,
            seeds: wild_cards(season.year) + 4,
            wild_cards: wild_cards(season.year),
        }
    }

    /// Whether `team` can still make the playoffs. It can't once its
    /// division has a team already ahead of its best finish (so it can't win
    /// the division) and such teams are sure to take every wild card. In
    /// each division all of them but its one winner need a wild card, and
    /// each would get it before `team`.
    pub fn alive(&self, team: Team) -> bool {
        let best = self.max_points[team.index()];
        let ahead = |division: Division| {
            division
                .teams()
                .into_iter()
                .filter(|&other| other != team && self.points[other.index()] > best)
                .count()
        };
        let wild_cards_gone: usize = team
            .conference()
            .divisions()
            .into_iter()
            .map(|division| ahead(division).saturating_sub(1))
            .sum();
        !(ahead(team.division()) > 0 && wild_cards_gone >= self.wild_cards)
    }

    /// Whether `team` has won its division for sure: no rival can reach
    /// its current points.
    pub fn clinched_division(&self, team: Team) -> bool {
        let now = self.points[team.index()];
        team.division()
            .teams()
            .iter()
            .all(|&other| other == team || self.max_points[other.index()] < now)
    }

    /// Whether `team` has a playoff spot for sure. Every team that can
    /// still reach its points could finish above it, and every other
    /// division whose teams all can't still sends a winner, which takes a
    /// seed too; if all of those together are fewer than the seeds, the
    /// team is in.
    pub fn clinched_playoffs(&self, team: Team) -> bool {
        if self.clinched_division(team) {
            return true;
        }
        let now = self.points[team.index()];
        let can_catch = |other: &Team| *other != team && self.max_points[other.index()] >= now;
        let catching = team.conference().teams().filter(can_catch).count();
        let other_winners = team
            .conference()
            .divisions()
            .into_iter()
            .filter(|&division| division != team.division())
            .filter(|division| !division.teams().iter().any(can_catch))
            .count();
        catching + other_winners < self.seeds
    }

    /// `team`'s place in the race.
    pub fn status(&self, team: Team) -> Status {
        if self.clinched_division(team) {
            Status::ClinchedDivision
        } else if self.clinched_playoffs(team) {
            Status::ClinchedPlayoffs
        } else if self.alive(team) {
            Status::InTheHunt
        } else {
            Status::Eliminated
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::games::{Game, GameType, Schedule};

    /// Every 2002 to 2025 game; see `fixtures/README.md`.
    const SEASONS: &str = include_str!("../fixtures/seasons.csv");
    /// The 2026 season through week 15; see `fixtures/README.md`.
    const SEASON_2026: &str = include_str!("../fixtures/season-2026-week-15.csv");

    fn team(abbr: &str) -> Team {
        match Team::from_abbr(abbr) {
            Some(team) => team,
            None => panic!("{abbr} should be a team"),
        }
    }

    /// `year`'s regular season with weeks from `week` on unplayed.
    fn schedule(year: u16, week: u8) -> Schedule {
        let full = match Schedule::parse(SEASONS) {
            Ok(schedule) => schedule,
            Err(error) => panic!("seasons fixture should parse: {error}"),
        };
        let games: Vec<Game> = full
            .games()
            .iter()
            .filter(|game| game.season == year && game.game_type == GameType::Regular)
            .cloned()
            .map(|mut game| {
                if game.week >= week {
                    game.score = None;
                }
                game
            })
            .collect();
        Schedule::from_games(games)
    }

    fn race(year: u16, week: u8) -> Race {
        let schedule = schedule(year, week);
        let Some(season) = schedule.season(year) else {
            panic!("schedule should have {year}");
        };
        match Standings::from_season(&season) {
            Ok(standings) => Race::new(&season, &standings),
            Err(error) => panic!("{year} should have standings: {error}"),
        }
    }

    /// The teams that played in `year`'s playoffs.
    fn playoff_teams(year: u16) -> Vec<Team> {
        let full = match Schedule::parse(SEASONS) {
            Ok(schedule) => schedule,
            Err(error) => panic!("seasons fixture should parse: {error}"),
        };
        let mut teams: Vec<Team> = full
            .games()
            .iter()
            .filter(|game| game.season == year && game.game_type != GameType::Regular)
            .flat_map(|game| [team(&game.home_team), team(&game.away_team)])
            .collect();
        teams.sort();
        teams.dedup();
        teams
    }

    #[test]
    fn nobody_has_clinched_or_is_out_before_a_game() {
        let race = race(2024, 1);
        for team in Team::all() {
            assert_eq!(race.status(team), Status::InTheHunt, "{team}");
        }
    }

    #[test]
    fn every_status_agrees_with_the_real_playoffs() {
        // Never eliminated a team that made it, never clinched one that
        // didn't, and never gave a division to a team that didn't win it.
        for year in 2020..=2025 {
            let made_it = playoff_teams(year);
            for week in 8..=19 {
                let race = race(year, week);
                for team in Team::all() {
                    let status = race.status(team);
                    let made = made_it.contains(&team);
                    match status {
                        Status::Eliminated => assert!(!made, "{year} week {week}: {team}"),
                        Status::ClinchedDivision | Status::ClinchedPlayoffs => {
                            assert!(made, "{year} week {week}: {team}");
                        }
                        Status::InTheHunt => {}
                    }
                }
            }
        }
    }

    #[test]
    fn a_team_is_out_once_one_division_uses_up_the_wild_cards() {
        // Before week 16 of 2026 the 5-9 Cowboys can reach 8-9. The Giants
        // (8-5-1) are past that in the NFC East, and so are the 49ers and
        // Seahawks, and the Bears, Lions and Vikings. That is only six
        // teams, but three of them need the three wild cards.
        let schedule = match Schedule::parse(SEASON_2026) {
            Ok(schedule) => schedule,
            Err(error) => panic!("2026 fixture should parse: {error}"),
        };
        let Some(season) = schedule.season(2026) else {
            panic!("schedule should have 2026");
        };
        let race = match Standings::from_season(&season) {
            Ok(standings) => Race::new(&season, &standings),
            Err(error) => panic!("2026 should have standings: {error}"),
        };
        assert_eq!(race.status(team("DAL")), Status::Eliminated);
        assert_ne!(race.status(team("NYG")), Status::Eliminated);
    }

    #[test]
    fn a_finished_season_settles_most_teams() {
        // After week 18 every team is in or out, except those level on
        // record with a rival at the cut, which only tiebreakers separate.
        let race = race(2024, 19);
        let settled = Team::all()
            .filter(|&team| race.status(team) != Status::InTheHunt)
            .count();
        assert!(settled >= 28, "only {settled} settled");
        assert_eq!(race.status(team("DET")), Status::ClinchedDivision);
        assert_eq!(race.status(team("CHI")), Status::Eliminated);
    }

    #[test]
    fn late_in_the_season_some_teams_have_clinched_and_some_are_out() {
        let race = race(2023, 18);
        let statuses: Vec<Status> = Team::all().map(|team| race.status(team)).collect();
        assert!(statuses.contains(&Status::ClinchedDivision));
        assert!(statuses.contains(&Status::Eliminated));
        assert!(statuses.contains(&Status::InTheHunt));
    }
}
