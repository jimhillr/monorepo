//! Which version of the picks is in use
//! ([decision 0030](../../docs/decisions/0030-picks-have-versions-and-a-score.md)).
//!
//! The first number changes with the rules of what counts as proven, the win
//! chance curve among them, which needs Jim's yes. The second changes when the
//! same rules settle more games.
//! Each version's score is in `bear_down/data/pick-versions/`.

use std::fmt;

use crate::side::{MOST_WORK, Work};

/// One version of the picks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Version {
    /// The rules of what counts as proven.
    pub rules: u16,
    /// How far the calculator gets under those rules.
    pub reach: u16,
    /// The most work one search may do for a game.
    pub most_work: usize,
    /// Whether it has the limit on how often a game turns a tie on strength
    /// of victory around (theorem 5 of the proof).
    pub limit: bool,
}

impl Version {
    /// How far one search of this version goes.
    #[must_use]
    pub fn work(&self) -> Work {
        self.work_up_to(self.most_work)
    }

    /// The same with another limit on the work.
    #[must_use]
    pub fn work_up_to(&self, most: usize) -> Work {
        Work {
            most,
            limit: self.limit,
        }
    }
}

/// Decision 0027 worked out by [`crate::side`]: one curve all season, no ties
/// in the games still to play, and equal positions added up once where the
/// tree is too much work. Version 1 is the estimated picks of
/// `bear_down/core`, whose own changes are dated in its `MODEL_VERSION`. No
/// page ever used 2.0 to 3.1, so only their scores are kept.
pub const V4_0: Version = Version {
    rules: 4,
    reach: 0,
    most_work: MOST_WORK,
    limit: false,
};

/// The rules of 4.0, with one more lemma: where a game can only turn a tie
/// on strength of victory or of schedule around, the chance of that is at
/// most what the spread of the other games leaves it (theorem 5).
pub const V4_1: Version = Version {
    rules: 4,
    reach: 1,
    most_work: MOST_WORK,
    limit: true,
};

/// The version of the proven picks in use. This line is the way back: name
/// the version before it.
pub const PROVEN: Version = V4_1;

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}", self.rules, self.reach)
    }
}
