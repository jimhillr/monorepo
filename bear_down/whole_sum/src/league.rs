//! One conference's games, sorted by the shape of the schedule: inside a
//! division, between the two divisions of a pair, the single games between
//! the pairs, and the games against the other conference.

use bear_down_core::{Conference, Team};

/// One game of the season with the chance that the home team wins it: 1 or
/// 0 for a game that has been played.
#[derive(Debug, Clone, Copy)]
pub struct Fixture {
    pub home: Team,
    pub away: Team,
    pub chance: f64,
}

/// The six pairs of a division's four teams.
pub const PAIRS: [(usize, usize); 6] = [(0, 1), (0, 2), (0, 3), (1, 2), (1, 3), (2, 3)];

/// A game between a team of the first pair of divisions and one of the
/// second.
#[derive(Debug, Clone, Copy)]
pub struct Single {
    /// The team of the first pair, 0 to 7.
    pub first: usize,
    /// The team of the second pair, 8 to 15.
    pub second: usize,
    /// The chance that `first` wins.
    pub chance: f64,
}

/// A conference. Teams are numbered 0 to 15: four times the division plus
/// the place in it. Divisions 0 and 1 play all 16 games between them, and
/// so do 2 and 3.
#[derive(Debug, Clone)]
pub struct League {
    pub teams: [Team; 16],
    /// `[division][pair]`: the chance that the pair's first team wins 0, 1
    /// or 2 of their two games.
    pub inside: [[[f64; 3]; 6]; 4],
    /// `[pair of divisions][i][j]`: the chance that team `i` of its first
    /// division beats team `j` of its second.
    pub between: [[[f64; 4]; 4]; 2],
    /// The 16 games between the two pairs of divisions.
    pub singles: Vec<Single>,
    /// `[team][shared][own]`: the chance of that many wins against the four
    /// teams of the other conference that its whole division plays, and in
    /// its one game there that no division rival shares.
    pub outside: [[[f64; 2]; 5]; 16],
}

/// The schedule doesn't have the league's shape.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shape(pub &'static str);

impl std::fmt::Display for Shape {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "the schedule doesn't have the league's shape: {}",
            self.0
        )
    }
}

impl std::error::Error for Shape {}

/// The chance of each number of wins in games with these chances.
fn spread<const N: usize>(chances: &[f64]) -> Option<[f64; N]> {
    if chances.len() + 1 != N {
        return None;
    }
    let mut spread = [0.0; N];
    spread[0] = 1.0;
    for &chance in chances {
        for wins in (0..N).rev() {
            let one_less = if wins > 0 { spread[wins - 1] } else { 0.0 };
            spread[wins] = spread[wins] * (1.0 - chance) + one_less * chance;
        }
    }
    Some(spread)
}

impl League {
    /// `conference` with these games.
    ///
    /// # Errors
    ///
    /// When the games aren't a 17-game season of today's league.
    pub fn new(conference: Conference, fixtures: &[Fixture]) -> Result<League, Shape> {
        let divisions = conference.divisions();
        let division_of = |team: Team| divisions.iter().position(|&d| d == team.division());
        // Which divisions play all 16 games between them.
        let mut met = [[0_usize; 4]; 4];
        for fixture in fixtures {
            if let (Some(a), Some(b)) = (division_of(fixture.home), division_of(fixture.away)) {
                met[a][b] += 1;
                met[b][a] += 1;
            }
        }
        let partner = (1..4)
            .find(|&other| met[0][other] == 16)
            .ok_or(Shape("no division plays the first one 16 times"))?;
        let rest: Vec<usize> = (1..4).filter(|&other| other != partner).collect();
        if met[rest[0]][rest[1]] != 16 {
            return Err(Shape("the other two divisions don't play 16 games"));
        }
        let order = [0, partner, rest[0], rest[1]];
        let mut teams = [divisions[0].teams()[0]; 16];
        for (slot, &division) in order.iter().enumerate() {
            for (place, team) in divisions[division].teams().into_iter().enumerate() {
                teams[slot * 4 + place] = team;
            }
        }
        let number = |team: Team| teams.iter().position(|&other| other == team);

        let mut inside: [[Vec<f64>; 6]; 4] = Default::default();
        let mut between = [[[-1.0; 4]; 4]; 2];
        let mut singles = Vec::new();
        let mut outside: [Vec<(Team, f64)>; 16] = Default::default();
        for fixture in fixtures {
            match (number(fixture.home), number(fixture.away)) {
                (Some(home), Some(away)) => {
                    let (low, high, chance) = if home < away {
                        (home, away, fixture.chance)
                    } else {
                        (away, home, 1.0 - fixture.chance)
                    };
                    if low / 4 == high / 4 {
                        let pair = PAIRS
                            .iter()
                            .position(|&pair| pair == (low % 4, high % 4))
                            .ok_or(Shape("a team plays itself"))?;
                        inside[low / 4][pair].push(chance);
                    } else if low / 8 == high / 8 {
                        let cell = &mut between[low / 8][low % 4][high % 4];
                        if *cell >= 0.0 {
                            return Err(Shape("two games between teams of paired divisions"));
                        }
                        *cell = chance;
                    } else {
                        singles.push(Single {
                            first: low,
                            second: high,
                            chance,
                        });
                    }
                }
                (Some(team), None) => outside[team].push((fixture.away, fixture.chance)),
                (None, Some(team)) => outside[team].push((fixture.home, 1.0 - fixture.chance)),
                (None, None) => {}
            }
        }
        if between
            .iter()
            .flatten()
            .flatten()
            .any(|&chance| chance < 0.0)
        {
            return Err(Shape("a game between paired divisions is missing"));
        }
        let mut league = League {
            teams,
            inside: [[[0.0; 3]; 6]; 4],
            between,
            singles,
            outside: [[[0.0; 2]; 5]; 16],
        };
        for division in 0..4 {
            for pair in 0..6 {
                league.inside[division][pair] = spread(&inside[division][pair])
                    .ok_or(Shape("division rivals don't play twice"))?;
            }
        }
        league.check_singles()?;
        for team in 0..16 {
            let division = team / 4 * 4;
            let shared = |opponent: Team| {
                (division..division + 4)
                    .all(|rival| outside[rival].iter().any(|&(other, _)| other == opponent))
            };
            let chances = |wanted: bool| -> Vec<f64> {
                outside[team]
                    .iter()
                    .filter(|&&(opponent, _)| shared(opponent) == wanted)
                    .map(|&(_, chance)| chance)
                    .collect()
            };
            let all: [f64; 5] = spread(&chances(true))
                .ok_or(Shape("a division doesn't share four opponents outside"))?;
            let own: [f64; 2] =
                spread(&chances(false)).ok_or(Shape("a team's own game outside is missing"))?;
            for (a, &all) in all.iter().enumerate() {
                for (b, &own) in own.iter().enumerate() {
                    league.outside[team][a][b] = all * own;
                }
            }
            // Two division rivals sharing some but not all would be a
            // common opponent the tables don't count.
            let lonely = outside[team]
                .iter()
                .filter(|&&(opponent, _)| !shared(opponent))
                .all(|&(opponent, _)| {
                    (division..division + 4)
                        .filter(|&rival| rival != team)
                        .all(|rival| outside[rival].iter().all(|&(other, _)| other != opponent))
                });
            if !lonely {
                return Err(Shape("division rivals share a single opponent outside"));
            }
        }
        Ok(league)
    }

    /// Every team has one game against each division of the other pair, and
    /// no two division rivals play the same team there.
    fn check_singles(&self) -> Result<(), Shape> {
        if self.singles.len() != 16 {
            return Err(Shape("not 16 games between the pairs of divisions"));
        }
        for team in 0..16 {
            let mut divisions: Vec<usize> = self
                .singles
                .iter()
                .filter_map(|game| match team {
                    _ if game.first == team => Some(game.second / 4),
                    _ if game.second == team => Some(game.first / 4),
                    _ => None,
                })
                .collect();
            divisions.sort_unstable();
            let other = if team < 8 { [2, 3] } else { [0, 1] };
            if divisions != other {
                return Err(Shape("a team doesn't play one game in each other division"));
            }
        }
        for game in &self.singles {
            let shared = self.singles.iter().any(|other| {
                (other.first != game.first
                    && other.first / 4 == game.first / 4
                    && other.second == game.second)
                    || (other.second != game.second
                        && other.second / 4 == game.second / 4
                        && other.first == game.first)
            });
            if shared {
                return Err(Shape("division rivals share a single opponent"));
            }
        }
        Ok(())
    }

    /// The number of `team`, when it is in this conference.
    pub fn number(&self, team: Team) -> Option<usize> {
        self.teams.iter().position(|&other| other == team)
    }
}
