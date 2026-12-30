//! The shape of the league's schedule, which the method rests on, and each
//! game's chances.

use bear_down_core::{Conference, Outcome, Season, Team};

use super::Refusal;

/// The chances of a win and of a loss, seen from one side. They needn't be
/// chances: `1` and `-1` in place of one game's chances turn every sum they
/// are in into "home win less away win" for that game.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Odds {
    pub win: f64,
    pub loss: f64,
}

/// One regular-season game.
#[derive(Debug, Clone)]
pub struct Game {
    pub id: String,
    pub week: u8,
    pub home: Team,
    pub away: Team,
    /// Whether it has no result yet.
    pub left: bool,
    /// The home team's odds. A game already played has a 1 and a 0, and one
    /// that ended tied has a half for each side.
    pub odds: Odds,
}

impl Game {
    fn has(&self, team: Team) -> bool {
        self.home == team || self.away == team
    }

    /// `team`'s odds; it has to play in the game.
    fn odds_of(&self, team: Team) -> Odds {
        if self.home == team {
            self.odds
        } else {
            Odds {
                win: self.odds.loss,
                loss: self.odds.win,
            }
        }
    }
}

/// Every regular-season game with its odds.
#[derive(Debug, Clone)]
pub struct Games(pub Vec<Game>);

impl Games {
    /// The season's games. `chance` gives the home team's chance in a game
    /// that is left.
    pub fn new(
        season: &Season<'_>,
        chance: impl Fn(Team, Team, &bear_down_core::Game) -> f64,
    ) -> Result<Self, Refusal> {
        let team = |abbr: &str| Team::from_abbr(abbr).ok_or(Refusal::Shape);
        season
            .regular_season()
            .map(|game| {
                let (home, away) = (team(&game.home_team)?, team(&game.away_team)?);
                let win = match game.outcome() {
                    Some(Outcome::HomeWin) => 1.0,
                    Some(Outcome::AwayWin) => 0.0,
                    Some(Outcome::Tie) => 0.5,
                    None => chance(home, away, game),
                };
                Ok(Game {
                    id: game.id.clone(),
                    week: game.week,
                    home,
                    away,
                    left: !game.is_played(),
                    odds: Odds {
                        win,
                        loss: 1.0 - win,
                    },
                })
            })
            .collect::<Result<_, _>>()
            .map(Games)
    }

    /// The same games with "home win less away win" in place of `game`.
    pub fn with_swing(&self, game: usize) -> Games {
        let mut games = self.clone();
        games.0[game].odds = Odds {
            win: 1.0,
            loss: -1.0,
        };
        games
    }

    /// The same games with `game` won by the home team, or lost.
    pub fn with_result(&self, game: usize, home_wins: bool) -> Games {
        let mut games = self.clone();
        let win = f64::from(u8::from(home_wins));
        games.0[game].odds = Odds {
            win,
            loss: 1.0 - win,
        };
        games
    }

    /// `team`'s odds in each of its games against teams that `opponent`
    /// picks.
    pub fn odds(&self, team: Team, opponent: impl Fn(Team) -> bool) -> impl Iterator<Item = Odds> {
        self.0
            .iter()
            .filter(move |game| {
                (game.home == team && opponent(game.away))
                    || (game.away == team && opponent(game.home))
            })
            .map(move |game| game.odds_of(team))
    }

    /// `team`'s odds in its only game against `opponent`.
    /// [`Groups::new`] has made sure that there is one.
    pub fn single(&self, team: Team, opponent: Team) -> Odds {
        self.odds(team, |other| other == opponent)
            .next()
            .unwrap_or(Odds {
                win: 0.0,
                loss: 0.0,
            })
    }

    fn meetings(&self, team: Team, other: Team) -> usize {
        self.0
            .iter()
            .filter(|game| game.has(team) && game.has(other))
            .count()
    }
}

/// A conference's teams by division and by place: `[division][place]`.
///
/// Divisions 0 and 1 play all 16 games against each other, and so do 2 and
/// 3. Outside those, each team plays the one team at its own place in each
/// of the two divisions of the other pair, so the four teams of a place form
/// a loop.
#[derive(Debug, Clone)]
pub struct Groups(pub [[Team; 4]; 4]);

/// The part of a conference that a game belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    /// One division's own table: a game inside it, or against the other
    /// conference.
    Division(usize),
    /// The 16 games inside a pair of divisions.
    Pair(usize),
    /// The loop of the teams at one place.
    Loop,
}

impl Groups {
    /// Finds the shape in the schedule, and refuses one that doesn't have
    /// it.
    pub fn new(conference: Conference, games: &Games) -> Result<Self, Refusal> {
        let [first, rest @ ..] = conference.divisions().map(|division| division.teams());
        let full = |a: &[Team; 4], b: &[Team; 4]| {
            a.iter()
                .all(|&x| b.iter().all(|&y| games.meetings(x, y) == 1))
        };
        let paired = rest
            .iter()
            .position(|other| full(&first, other))
            .ok_or(Refusal::Shape)?;
        let (third, fourth) = match paired {
            0 => (rest[1], rest[2]),
            1 => (rest[0], rest[2]),
            _ => (rest[0], rest[1]),
        };
        let mut groups = [first, rest[paired], third, fourth];
        for place in 0..4 {
            let rival = |team: Team, division: &[Team; 4]| {
                division
                    .iter()
                    .copied()
                    .find(|&other| games.meetings(team, other) == 1)
                    .ok_or(Refusal::Shape)
            };
            groups[2][place] = rival(first[place], &third)?;
            groups[3][place] = rival(first[place], &fourth)?;
            groups[1][place] = rival(groups[2][place], &rest[paired])?;
        }
        let groups = Groups(groups);
        if groups.fits(games) {
            Ok(groups)
        } else {
            Err(Refusal::Shape)
        }
    }

    /// Whether every team appears once and meets every other team of the
    /// conference as often as the shape says, with 4 or 5 games outside it.
    fn fits(&self, games: &Games) -> bool {
        let all: Vec<(usize, usize, Team)> = self
            .0
            .iter()
            .enumerate()
            .flat_map(|(division, teams)| {
                teams
                    .iter()
                    .enumerate()
                    .map(move |(place, &team)| (division, place, team))
            })
            .collect();
        all.iter().all(|&(division, place, team)| {
            let inside = all.iter().all(|&(d, p, other)| {
                let meetings = if d == division {
                    usize::from(p != place) * 2
                } else if d / 2 == division / 2 || p == place {
                    1
                } else {
                    0
                };
                (d, p) == (division, place)
                    || (other != team && games.meetings(team, other) == meetings)
            });
            let outside = games
                .odds(team, |other| other.conference() != team.conference())
                .count();
            inside && (4..=5).contains(&outside)
        })
    }

    /// A team's division and place, if it is in this conference.
    pub fn find(&self, team: Team) -> Option<(usize, usize)> {
        (0..4)
            .flat_map(|division| (0..4).map(move |place| (division, place)))
            .find(|&(division, place)| self.0[division][place] == team)
    }

    /// The part of the conference that `game` belongs to; `None` when
    /// neither team is in it.
    pub fn part(&self, game: &Game) -> Option<Part> {
        match (self.find(game.home), self.find(game.away)) {
            (None, None) => None,
            (Some((division, _)), None) | (None, Some((division, _))) => {
                Some(Part::Division(division))
            }
            (Some((a, _)), Some((b, _))) if a == b => Some(Part::Division(a)),
            (Some((a, _)), Some((b, _))) if a / 2 == b / 2 => Some(Part::Pair(a / 2)),
            _ => Some(Part::Loop),
        }
    }
}
