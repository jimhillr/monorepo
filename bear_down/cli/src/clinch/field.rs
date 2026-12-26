//! What the season has settled so far and which games are left: the facts
//! every clinching answer starts from.

use anyhow::Context as _;
use bear_down_core::standings::wild_cards;
use bear_down_core::{Outcome, Season, Standings, Team};

/// Something a team can clinch in the regular season.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Goal {
    /// Any playoff spot.
    Playoffs,
    /// First place in its division, and with it a home playoff game.
    Division,
    /// The conference's No. 3 seed or better.
    ThirdSeed,
    /// The conference's No. 2 seed or better.
    SecondSeed,
    /// The conference's No. 1 seed: the bye and home field.
    TopSeed,
}

impl Goal {
    /// Every goal, from the least a team can clinch to the most, the order
    /// every page lists them in (Jim, 2026-12-26).
    pub const ALL: [Goal; 5] = [
        Goal::Playoffs,
        Goal::Division,
        Goal::ThirdSeed,
        Goal::SecondSeed,
        Goal::TopSeed,
    ];

    /// The goal's name in `rooting.json`.
    pub fn key(self) -> &'static str {
        match self {
            Goal::Playoffs => "playoffs",
            Goal::Division => "division",
            Goal::ThirdSeed => "third_seed",
            Goal::SecondSeed => "second_seed",
            Goal::TopSeed => "top_seed",
        }
    }

    /// The lowest seed that reaches the goal, when it is a seed. The top
    /// four seeds are the division winners.
    pub fn seed(self) -> Option<usize> {
        match self {
            Goal::Playoffs | Goal::Division => None,
            Goal::ThirdSeed => Some(3),
            Goal::SecondSeed => Some(2),
            Goal::TopSeed => Some(1),
        }
    }
}

/// Which results a game may still have.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Allowed {
    pub home: bool,
    pub away: bool,
    pub tie: bool,
}

impl Allowed {
    /// Anything can happen.
    pub const ANY: Allowed = Allowed {
        home: true,
        away: true,
        tie: true,
    };

    /// Only `outcome`.
    pub fn only(outcome: Outcome) -> Allowed {
        Allowed {
            home: outcome == Outcome::HomeWin,
            away: outcome == Outcome::AwayWin,
            tie: outcome == Outcome::Tie,
        }
    }

    /// The result, when only one is left.
    pub fn single(self) -> Option<Outcome> {
        let mut left = [Outcome::HomeWin, Outcome::AwayWin, Outcome::Tie]
            .into_iter()
            .filter(|&outcome| self.allows(outcome));
        left.next().filter(|_| left.next().is_none())
    }

    pub fn allows(self, outcome: Outcome) -> bool {
        match outcome {
            Outcome::HomeWin => self.home,
            Outcome::AwayWin => self.away,
            Outcome::Tie => self.tie,
        }
    }
}

/// A regular-season game without a final.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Left {
    pub id: String,
    pub week: u8,
    pub home: Team,
    pub away: Team,
}

impl Left {
    pub fn has(&self, team: Team) -> bool {
        self.home == team || self.away == team
    }

    /// The result that has `team` win.
    pub fn win(&self, team: Team) -> Outcome {
        if self.home == team {
            Outcome::HomeWin
        } else {
            Outcome::AwayWin
        }
    }

    /// The other team.
    pub fn opponent(&self, team: Team) -> Team {
        if self.home == team {
            self.away
        } else {
            self.home
        }
    }
}

/// The half wins (home, away) a result is worth.
pub fn points(outcome: Outcome) -> (u32, u32) {
    match outcome {
        Outcome::HomeWin => (2, 0),
        Outcome::AwayWin => (0, 2),
        Outcome::Tie => (1, 1),
    }
}

/// The season as it stands.
pub struct Field {
    pub standings: Standings,
    /// Each team's half wins so far.
    pub points: [u32; 32],
    /// Every regular-season game left, in schedule order.
    pub left: Vec<Left>,
    /// Wild cards per conference.
    pub wild_cards: usize,
    /// The week being played, once it is a regular-season week.
    pub week: Option<u8>,
}

impl Field {
    /// Fails for a season with unknown teams, and for one whose teams won't
    /// all have played as many games (2022, after Bills at Bengals was
    /// called off), since counting wins no longer ranks them.
    pub fn new(season: &Season<'_>) -> anyhow::Result<Field> {
        let standings = Standings::from_season(season)?;
        let mut now = [0; 32];
        for team in Team::all() {
            let record = standings.record(team);
            now[team.index()] = 2 * record.wins + record.ties;
        }
        let team = |id: &str, abbr: &str| {
            Team::from_abbr(abbr).with_context(|| format!("{id} has an unknown team, {abbr}"))
        };
        let left = season
            .regular_season()
            .filter(|game| !game.is_played())
            .map(|game| {
                Ok(Left {
                    id: game.id.clone(),
                    week: game.week,
                    home: team(&game.id, &game.home_team)?,
                    away: team(&game.id, &game.away_team)?,
                })
            })
            .collect::<anyhow::Result<Vec<_>>>()?;
        let mut games = [0_u32; 32];
        for game in season.regular_season() {
            for abbr in [&game.home_team, &game.away_team] {
                games[team(&game.id, abbr)?.index()] += 1;
            }
        }
        anyhow::ensure!(
            games.iter().all(|&count| count == games[0]),
            "the teams don't all have the same number of games"
        );
        Ok(Field {
            standings,
            points: now,
            week: left.iter().map(|game| game.week).min(),
            left,
            wild_cards: wild_cards(season.year),
        })
    }

    /// The season once `team` has won its next game against `rival`, or
    /// `None` when they don't play again.
    pub fn after_win(&self, team: Team, rival: Team) -> Option<Field> {
        let next = self
            .left
            .iter()
            .position(|game| game.has(team) && game.has(rival))?;
        let mut left = self.left.clone();
        let game = left.remove(next);
        let mut standings = self.standings.clone();
        standings.add_result(game.home, game.away, game.win(team));
        let mut now = self.points;
        now[team.index()] += 2;
        Some(Field {
            standings,
            points: now,
            left,
            wild_cards: self.wild_cards,
            week: self.week,
        })
    }

    /// How many games `team` has left.
    pub fn games_left(&self, team: Team) -> u32 {
        self.left.iter().map(|game| u32::from(game.has(team))).sum()
    }

    /// The half wins `team` ends on if it wins every game left.
    pub fn most(&self, team: Team) -> u32 {
        self.points[team.index()] + 2 * self.games_left(team)
    }

    /// The teams `team` has to finish ahead of for `goal`.
    pub fn pool(&self, team: Team, goal: Goal) -> Vec<Team> {
        let all: Vec<Team> = match goal {
            Goal::Division => team.division().teams().to_vec(),
            Goal::Playoffs | Goal::ThirdSeed | Goal::SecondSeed | Goal::TopSeed => {
                team.conference().teams().collect()
            }
        };
        all.into_iter().filter(|&other| other != team).collect()
    }
}
