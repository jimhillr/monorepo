//! What is known of a game's swing over a set of finishes.

use bear_down_core::Outcome;

use crate::side::sum::{Chance, step};
use crate::side::worth::{COLUMNS, ON_THE_CURVE, Rates, Worth};

/// The best and the worst seed a team can end on. One past the last seed is
/// out.
pub type Seeds = (usize, usize);

/// One side of the game against the other.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Case {
    /// At most what this side's win is worth more than the other's, at each
    /// home rate: `L` of theorem 3.
    pub least: Rates,
    /// No finish has a worse seed with this side winning.
    pub never_worse: bool,
    /// Some finish without a tied game has a better one, however ties that
    /// come down to points go.
    pub can_be_better: bool,
}

impl Case {
    /// `won` are the seeds left when this side wins, `lost` when it loses.
    fn of(worth: &Worth, won: Seeds, lost: Seeds) -> Case {
        Case {
            least: worth.gap(won.1, lost.0),
            never_worse: won.1 <= lost.0,
            can_be_better: won.1 < lost.0,
        }
    }

    /// Theorem 2: right in every finish.
    #[must_use]
    pub fn every_finish(&self) -> bool {
        self.never_worse && self.can_be_better
    }

    /// Theorems 3 and 4: positive in every column.
    #[must_use]
    pub fn on_the_curve(&self) -> bool {
        self.least[..COLUMNS].iter().all(|&least| least > 0)
    }

    #[must_use]
    pub fn proven(&self) -> bool {
        self.every_finish() || self.on_the_curve()
    }

    /// Whether some law the axioms allow has this side no better: at the low
    /// or the high end of the home range (the first and the last column are
    /// those rates), the other side's win is worth at least as much.
    fn refutes_the_other(&self) -> bool {
        self.least[0] >= 0 || self.least[COLUMNS - 1] >= 0
    }

    /// The swing at the curve's own home rate, at least.
    #[must_use]
    pub fn swing(&self) -> i64 {
        self.least[ON_THE_CURVE]
    }
}

/// Both sides of the game.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Total {
    pub home: Case,
    pub away: Case,
}

impl Total {
    /// Where the team can end on `home` seeds after a home win and on `away`
    /// seeds after an away win.
    pub(crate) fn of(worth: &Worth, home: Seeds, away: Seeds) -> Total {
        Total {
            home: Case::of(worth, home, away),
            away: Case::of(worth, away, home),
        }
    }

    /// The seed is the same after both results.
    pub(crate) fn same(worth: &Worth) -> Total {
        Total::of(worth, (1, 1), (1, 1))
    }

    /// The total over one more game, from the totals after each of its
    /// results in the order of [`crate::rules::OUTCOMES`].
    pub(crate) fn over(after: &[Total; 3], home: Chance) -> Total {
        let case = |side: fn(&Total) -> &Case| {
            let [won, lost, tied] = [side(&after[0]), side(&after[1]), side(&after[2])];
            Case {
                least: std::array::from_fn(|rate| {
                    step(won.least[rate], lost.least[rate], tied.least[rate], home)
                }),
                never_worse: won.never_worse && lost.never_worse && tied.never_worse,
                // Theorem 2 asks for a finish without a tie.
                can_be_better: won.can_be_better || lost.can_be_better,
            }
        };
        Total {
            home: case(|total| &total.home),
            away: case(|total| &total.away),
        }
    }

    /// The side it proves, if it proves one.
    #[must_use]
    pub fn side(&self) -> Option<(Outcome, &Case)> {
        if self.home.proven() {
            Some((Outcome::HomeWin, &self.home))
        } else if self.away.proven() {
            Some((Outcome::AwayWin, &self.away))
        } else {
            None
        }
    }

    /// No finish has another seed after a home win than after an away win.
    #[must_use]
    pub fn cannot_matter(&self) -> bool {
        self.home.never_worse && self.away.never_worse
    }

    /// Neither side can be proven, however far the tree goes on.
    #[must_use]
    pub fn neither(&self) -> bool {
        self.home.refutes_the_other() && self.away.refutes_the_other()
    }
}
