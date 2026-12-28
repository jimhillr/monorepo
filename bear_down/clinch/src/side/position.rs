//! Where a proof stands: the results given so far to the games left, except
//! the game it is about, and the seeds the records leave the team after each
//! result of that game.

use bear_down_core::{Outcome, Team};

use crate::field::{DIVISION_SEEDS, Field, points};
use crate::side::total::Seeds;

/// Teams of one conference, a bit for each in [`Team::all`] order, so that
/// four bits in a row are a division.
pub(crate) type Teams = u16;

/// `team`'s bit.
fn bit(team: Team) -> Teams {
    1 << (team.index() % 16)
}

/// The two results a side is about.
pub(crate) const RESULTS: [Outcome; 2] = [Outcome::HomeWin, Outcome::AwayWin];

/// The team's race after one result of the game.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Race {
    /// Surely ahead of our team on record.
    pub ahead: Teams,
    /// Not surely ahead, and not surely behind.
    pub near: Teams,
    /// What records alone leave. A team that can be level or ahead counts as
    /// behind for the best seed and as ahead for the worst: another team
    /// ahead never helps.
    pub seeds: Seeds,
}

/// Our team, the game and the results of the others.
pub(crate) struct Position<'a> {
    pub field: &'a Field,
    pub team: Team,
    /// The game's place in [`Field::left`].
    pub game: usize,
    pub results: Vec<Option<Outcome>>,
    /// Each team's fewest and most half wins, without the game.
    low: [u32; 32],
    high: [u32; 32],
}

impl<'a> Position<'a> {
    pub fn new(field: &'a Field, team: Team, game: usize) -> Position<'a> {
        let mut high = field.points;
        for (index, left) in field.left.iter().enumerate() {
            if index != game {
                high[left.home.index()] += 2;
                high[left.away.index()] += 2;
            }
        }
        Position {
            field,
            team,
            game,
            results: vec![None; field.left.len()],
            low: field.points,
            high,
        }
    }

    /// Whether `game` is one a proof may split on here: left, without a
    /// result, and not the one it is about.
    pub fn is_open(&self, game: usize) -> bool {
        game != self.game && self.results.get(game) == Some(&None)
    }

    /// Gives an open game its result.
    pub fn give(&mut self, game: usize, outcome: Outcome) {
        self.results[game] = Some(outcome);
        let left = &self.field.left[game];
        let (home, away) = points(outcome);
        for (team, points) in [(left.home, home), (left.away, away)] {
            self.low[team.index()] += points;
            self.high[team.index()] -= 2 - points;
        }
    }

    /// Takes the result of [`Position::give`] back.
    pub fn take_back(&mut self, game: usize) {
        let Some(outcome) = self.results[game].take() else {
            return;
        };
        let left = &self.field.left[game];
        let (home, away) = points(outcome);
        for (team, points) in [(left.home, home), (left.away, away)] {
            self.low[team.index()] -= points;
            self.high[team.index()] += 2 - points;
        }
    }

    /// Whether every game of `team` but the one this is about has a result.
    pub fn is_fixed(&self, team: Team) -> bool {
        self.low[team.index()] == self.high[team.index()]
    }

    /// The half wins `team` has for sure, the game left out.
    pub fn least(&self, team: Team) -> u32 {
        self.low[team.index()]
    }

    /// The most half wins `team` can end on, the game left out.
    pub fn most(&self, team: Team) -> u32 {
        self.high[team.index()]
    }

    /// The race once the game ends `outcome`.
    pub fn race(&self, outcome: Outcome) -> Race {
        let game = &self.field.left[self.game];
        let (home, away) = points(outcome);
        let extra = |team: Team| {
            if team == game.home {
                home
            } else if team == game.away {
                away
            } else {
                0
            }
        };
        let ours = self.team.index();
        let (low, high) = (
            self.low[ours] + extra(self.team),
            self.high[ours] + extra(self.team),
        );
        let (mut ahead, mut near) = (0, 0);
        for other in self.team.conference().teams() {
            if other == self.team {
                continue;
            }
            let extra = extra(other);
            if self.low[other.index()] + extra > high {
                ahead |= bit(other);
            } else if self.high[other.index()] + extra >= low {
                near |= bit(other);
            }
        }
        let seeds = (self.seed(ahead), self.seed(ahead | near));
        Race { ahead, near, seeds }
    }

    /// The seed our team ends on with exactly these teams ahead of it.
    fn seed(&self, ahead: Teams) -> usize {
        let own = self.team.index() % 16 / 4;
        let count = |division: usize| (ahead >> (4 * division) & 0b1111).count_ones() as usize;
        if count(own) == 0 {
            // The winner of each division with a team ahead is ahead.
            return 1 + (0..4).filter(|&division| count(division) > 0).count();
        }
        // Of the teams ahead in each division one is its winner, and the
        // rest have wild cards first.
        let others: usize = (0..4)
            .map(|division| count(division).saturating_sub(1))
            .sum();
        let last = DIVISION_SEEDS + self.field.wild_cards;
        (DIVISION_SEEDS + 1 + others).min(last + 1)
    }

    /// The conference's teams in `teams`.
    pub fn list(&self, teams: Teams) -> impl Iterator<Item = Team> {
        let all = self.team.conference().teams();
        all.filter(move |&team| teams & bit(team) != 0)
    }

    /// Whether every team near ours, and ours, has all its games fixed.
    pub fn is_level(&self, race: Race) -> bool {
        self.is_fixed(self.team) && self.list(race.near).all(|team| self.is_fixed(team))
    }

    /// Theorem A of decision 0026: the game reaches no team that can finish
    /// level with ours. It has none of them in it, nor ours, and each ends
    /// with as many wins over, and games against, its home team as its away
    /// team. Then whatever else happens, every comparison that decides our
    /// seed reads the same after both results.
    pub fn is_out_of_reach(&self, [home, away]: [Race; 2]) -> bool {
        let game = &self.field.left[self.game];
        (home.ahead, home.near) == (away.ahead, away.near)
            && self
                .list(home.near)
                .chain([self.team])
                .all(|team| !game.has(team) && self.is_even(team))
    }

    fn is_even(&self, team: Team) -> bool {
        let game = &self.field.left[self.game];
        let mut against = [game.home, game.away].map(|other| {
            let record = self.field.standings.record_against(team, other);
            (record.wins, record.games())
        });
        for (left, result) in self.field.left.iter().zip(&self.results) {
            for (count, other) in against.iter_mut().zip([game.home, game.away]) {
                if left.has(team) && left.has(other) {
                    let Some(result) = *result else {
                        return false;
                    };
                    count.0 += u32::from(result == left.win(team));
                    count.1 += 1;
                }
            }
        }
        against[0] == against[1]
    }
}
