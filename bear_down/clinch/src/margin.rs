//! Strength of victory and strength of schedule while games are left,
//! exactly (decision 0026, Lemma 3).
//!
//! Two teams level on record, with all their own games fixed, compare the
//! records of the teams they beat (or played). The difference is a sum with
//! one term for each game left, and no game touches another's term. So the
//! most and the least it can end on are found by adding, with no search,
//! and a tie whose range stays on one side of zero is settled in every
//! finish.

use bear_down_core::{Outcome, Standings, Step, Team, Tiebreak};

use crate::field::{Allowed, Field, points};
use crate::rules::OUTCOMES;

/// The two steps that read other teams' records.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Strength {
    /// The records of the teams beaten, once for each win.
    Victory,
    /// The records of the teams played, once for each game.
    Schedule,
}

/// The least and the most a margin can end on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Range {
    pub low: i64,
    pub high: i64,
}

impl Range {
    /// Level in every finish.
    pub const LEVEL: Range = Range { low: 0, high: 0 };

    /// Counts one game left, whose home and away team's half wins count
    /// `home` and `away` times. `false` for a game with no result allowed or
    /// a sum too big to hold, and the range is then not to be used.
    #[must_use]
    pub fn add(&mut self, home: i64, away: i64, allowed: Allowed) -> bool {
        let mut term: Option<(i64, i64)> = None;
        for outcome in OUTCOMES {
            if !allowed.allows(outcome) {
                continue;
            }
            let Some(worth) = worth(home, away, outcome) else {
                return false;
            };
            term = Some(match term {
                None => (worth, worth),
                Some((low, high)) => (low.min(worth), high.max(worth)),
            });
        }
        let Some((low, high)) = term else {
            return false;
        };
        let (Some(low), Some(high)) = (self.low.checked_add(low), self.high.checked_add(high))
        else {
            return false;
        };
        *self = Range { low, high };
        true
    }
}

/// What one game's result adds to a margin in which the home team's half
/// wins count `home` times and the away team's `away` times.
pub(crate) fn worth(home: i64, away: i64, outcome: Outcome) -> Option<i64> {
    match points(outcome) {
        (2, 0) => home.checked_add(home),
        (0, 2) => away.checked_add(away),
        _ => home.checked_add(away),
    }
}

/// How much each team's half wins count toward one team's lead over
/// another: above zero for a team whose wins help the first, below zero
/// for one whose wins help the second.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Margin {
    pub weights: [i64; 32],
}

impl Margin {
    /// `team`'s lead over `rival`, read from `standings` in which all their
    /// own games have a result. Each side's sum is over its own number of
    /// wins (or games), so each is multiplied by the other's: the two are
    /// then compared as whole numbers. A side with no wins counts as 0.
    pub fn new(standings: &Standings, team: Team, rival: Team, kind: Strength) -> Margin {
        let count = |of: Team| {
            let mut times = [0_i64; 32];
            for other in Team::all() {
                let record = standings.record_against(of, other);
                times[other.index()] = i64::from(match kind {
                    Strength::Victory => record.wins,
                    Strength::Schedule => record.games(),
                });
            }
            let total: i64 = times.iter().sum();
            (times, total.max(1))
        };
        let (ours, our_total) = count(team);
        let (theirs, their_total) = count(rival);
        let mut weights = [0; 32];
        for (index, weight) in weights.iter_mut().enumerate() {
            *weight = ours[index] * their_total - theirs[index] * our_total;
        }
        Margin { weights }
    }

    /// The least and the most it can end on: the records so far, and one
    /// term for each game left with the results `allowed` leaves it. `None`
    /// when it can't be added up.
    pub fn range(&self, field: &Field, allowed: &[Allowed]) -> Option<Range> {
        if allowed.len() != field.left.len() {
            return None;
        }
        let mut now = 0_i64;
        for (weight, &points) in self.weights.iter().zip(&field.points) {
            now = now.checked_add(weight.checked_mul(i64::from(points))?)?;
        }
        let mut range = Range {
            low: now,
            high: now,
        };
        for (game, &allowed) in field.left.iter().zip(allowed) {
            let home = self.weights[game.home.index()];
            let away = self.weights[game.away.index()];
            if !range.add(home, away, allowed) {
                return None;
            }
        }
        Some(range)
    }

    /// What `outcome` of the game at `index` in [`Field::left`] adds.
    pub fn term(&self, field: &Field, index: usize, outcome: Outcome) -> i64 {
        let game = &field.left[index];
        let home = self.weights[game.home.index()];
        let away = self.weights[game.away.index()];
        worth(home, away, outcome).unwrap_or(0)
    }
}

/// The games left and the results each may still have.
#[derive(Clone, Copy)]
pub struct Open<'a> {
    pub field: &'a Field,
    pub allowed: &'a [Allowed],
}

impl Open<'_> {
    /// Whether `tie`, a step the standings code took in one finish, comes
    /// out the same in every finish that is still allowed. `standings` is
    /// that finish.
    ///
    /// The steps before strength read only the tied teams' own games, so
    /// with those fixed they are the same in every finish. At strength of
    /// victory the teams kept have to be level with each other and ahead of
    /// the rest in every finish. At strength of schedule all of them have to
    /// be level on strength of victory in every finish too. Points and the
    /// coin toss are never settled.
    pub fn settled(self, standings: &Standings, tie: &Tiebreak) -> bool {
        match tie.step {
            None => false,
            Some(Step::StrengthOfVictory) => {
                self.own_games_fixed(tie) && self.keeps(standings, tie, Strength::Victory)
            }
            Some(Step::StrengthOfSchedule) => {
                self.own_games_fixed(tie)
                    && self.all_level(standings, &tie.group, Strength::Victory)
                    && self.keeps(standings, tie, Strength::Schedule)
            }
            Some(_) => true,
        }
    }

    /// Whether every game a tied team plays has one result left, which
    /// Lemma 3 rests on.
    fn own_games_fixed(self, tie: &Tiebreak) -> bool {
        self.field
            .left
            .iter()
            .zip(self.allowed)
            .all(|(game, allowed)| {
                allowed.single().is_some() || !tie.group.iter().any(|&team| game.has(team))
            })
    }

    fn range(
        self,
        standings: &Standings,
        team: Team,
        rival: Team,
        kind: Strength,
    ) -> Option<Range> {
        Margin::new(standings, team, rival, kind).range(self.field, self.allowed)
    }

    fn all_level(self, standings: &Standings, teams: &[Team], kind: Strength) -> bool {
        teams.split_first().is_some_and(|(&first, rest)| {
            rest.iter()
                .all(|&other| self.range(standings, first, other, kind) == Some(Range::LEVEL))
        })
    }

    fn keeps(self, standings: &Standings, tie: &Tiebreak, kind: Strength) -> bool {
        self.all_level(standings, &tie.kept, kind)
            && tie.kept.first().is_some_and(|&kept| {
                tie.group
                    .iter()
                    .filter(|&team| !tie.kept.contains(team))
                    .all(|&lost| {
                        self.range(standings, kept, lost, kind)
                            .is_some_and(|range| range.low > 0)
                    })
            })
    }
}
