//! What the season has settled so far and which games are left: the facts
//! every clinching answer starts from.

use bear_down_core::standings::wild_cards;
use bear_down_core::{Outcome, Season, Standings, Team};

/// Something a team can clinch in the regular season. Every goal is a seed or
/// better, so each one is part of the next.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Goal {
    /// Any playoff spot: the last seed or better.
    Playoffs,
    /// First place in its division, and with it a home playoff game: the No.
    /// 4 seed or better.
    Division,
    /// Any other seed or better. [`Goal::seeded`] makes it.
    Seed(usize),
}

/// The seeds that go to division winners.
pub const DIVISION_SEEDS: usize = 4;

impl Goal {
    /// The conference's No. 1 seed: the bye and home field.
    pub const TOP_SEED: Goal = Goal::Seed(1);

    /// The `seed` or better, in a conference with `wild_cards` wild cards.
    pub fn seeded(seed: usize, wild_cards: usize) -> Goal {
        if seed >= DIVISION_SEEDS + wild_cards {
            Goal::Playoffs
        } else if seed == DIVISION_SEEDS {
            Goal::Division
        } else {
            Goal::Seed(seed)
        }
    }

    /// The lowest seed that reaches the goal.
    pub fn seed(self, wild_cards: usize) -> usize {
        match self {
            Goal::Playoffs => DIVISION_SEEDS + wild_cards,
            Goal::Division => DIVISION_SEEDS,
            Goal::Seed(seed) => seed,
        }
    }

    /// The goal's name in `rooting.json`.
    pub fn key(self) -> String {
        match self {
            Goal::Playoffs => "playoffs".to_string(),
            Goal::Division => "division".to_string(),
            Goal::Seed(seed) => format!("seed_{seed}"),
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
        match (self.home, self.away, self.tie) {
            (true, false, false) => Some(Outcome::HomeWin),
            (false, true, false) => Some(Outcome::AwayWin),
            (false, false, true) => Some(Outcome::Tie),
            _ => None,
        }
    }

    /// Whether no result is left, which no real game has.
    pub fn is_empty(self) -> bool {
        !(self.home || self.away || self.tie)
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
    /// Whether it is at a neutral site.
    pub neutral: bool,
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

/// Why a season has no clinching answers.
#[derive(Debug)]
pub enum FieldError {
    /// The standings can't be made from it.
    Season(bear_down_core::Error),
    /// A game names a team that isn't one.
    UnknownTeam { game: String, team: String },
    /// The teams won't all have played as many games.
    UnevenGames,
}

impl std::fmt::Display for FieldError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            FieldError::Season(error) => write!(f, "{error}"),
            FieldError::UnknownTeam { game, team } => {
                write!(f, "{game} has an unknown team, {team}")
            }
            FieldError::UnevenGames => {
                write!(f, "the teams don't all have the same number of games")
            }
        }
    }
}

impl std::error::Error for FieldError {}

/// The season as it stands.
#[derive(Clone, PartialEq)]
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
    pub fn new(season: &Season<'_>) -> Result<Field, FieldError> {
        let standings = Standings::from_season(season).map_err(FieldError::Season)?;
        let mut now = [0; 32];
        for team in Team::all() {
            let record = standings.record(team);
            now[team.index()] = 2 * record.wins + record.ties;
        }
        let team = |id: &str, abbr: &str| {
            Team::from_abbr(abbr).ok_or_else(|| FieldError::UnknownTeam {
                game: id.to_string(),
                team: abbr.to_string(),
            })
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
                    neutral: game.neutral_site,
                })
            })
            .collect::<Result<Vec<_>, FieldError>>()?;
        let mut games = [0_u32; 32];
        for game in season.regular_season() {
            for abbr in [&game.home_team, &game.away_team] {
                games[team(&game.id, abbr)?.index()] += 1;
            }
        }
        if games.iter().any(|&count| count != games[0]) {
            return Err(FieldError::UnevenGames);
        }
        Ok(Field {
            standings,
            points: now,
            week: left.iter().map(|game| game.week).min(),
            left,
            wild_cards: wild_cards(season.year),
        })
    }

    /// The season with `outcome` as the final of the game at `index` in
    /// [`Field::left`]. Its week stays the one being played.
    #[must_use]
    pub fn after(&self, index: usize, outcome: Outcome) -> Field {
        let mut field = self.clone();
        if index < field.left.len() {
            let game = field.left.remove(index);
            let (home, away) = points(outcome);
            field.standings.add_result(game.home, game.away, outcome);
            field.points[game.home.index()] += home;
            field.points[game.away.index()] += away;
        }
        field
    }

    /// Every goal, from the least a team can clinch to the most, the order
    /// every page lists them in (Jim, 2026-12-26).
    pub fn goals(&self) -> Vec<Goal> {
        (1..=DIVISION_SEEDS + self.wild_cards)
            .rev()
            .map(|seed| Goal::seeded(seed, self.wild_cards))
            .collect()
    }

    /// The season once `winner` has won `game` (its place in
    /// [`Field::left`]), or `None` when it isn't in it.
    pub fn with_win(&self, game: usize, winner: Team) -> Option<Field> {
        let played = self.left.get(game).filter(|played| played.has(winner))?;
        let result = played.win(winner);
        let mut standings = self.standings.clone();
        standings.add_result(played.home, played.away, result);
        let mut now = self.points;
        let (home, away) = points(result);
        now[played.home.index()] += home;
        now[played.away.index()] += away;
        let mut left = self.left.clone();
        left.remove(game);
        Some(Field {
            standings,
            points: now,
            week: left.iter().map(|game| game.week).min(),
            left,
            wild_cards: self.wild_cards,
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
            Goal::Playoffs | Goal::Seed(_) => team.conference().teams().collect(),
        };
        all.into_iter().filter(|&other| other != team).collect()
    }
}
