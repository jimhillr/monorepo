//! One step of the sum, in whole numbers and rounded against the pick, so
//! that a total is never above the true swing (theorem 3 of
//! [the proof](../../../docs/user/how-we-pick-proof.md)).

/// How many parts a worth or a swing is counted in: a value of 1 is a sure
/// Super Bowl.
pub const WORTH: i64 = 1 << 32;

/// How many parts a chance is counted in.
pub const SURE: i64 = 1 << CHANCE_BITS;

const CHANCE_BITS: u32 = 30;

/// A chance known to lie between two numbers of parts of [`SURE`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Chance {
    pub low: i64,
    pub high: i64,
}

impl Chance {
    /// Any chance of a tie the axioms allow: 0 to 1 in 100.
    pub const TIE: Chance = Chance {
        low: 0,
        high: SURE / 100 + 1,
    };

    /// `chance` between the two whole numbers of parts around it, or `None`
    /// when it isn't a chance strictly between 0 and 1.
    #[must_use]
    pub fn around(chance: f64) -> Option<Chance> {
        #[allow(clippy::cast_precision_loss)]
        let parts = chance * SURE as f64;
        #[allow(clippy::cast_possible_truncation)]
        let low = parts.floor() as i64;
        let inside = chance > 0.0 && chance < 1.0 && low >= 1 && low + 1 < SURE;
        inside.then_some(Chance { low, high: low + 1 })
    }
}

/// The least that `first` with `chance` and `second` otherwise can average,
/// over every chance the range allows, rounded down. It is a straight line
/// in the chance, so the least is at one of the two ends. Both values are at
/// most [`WORTH`] parts either way.
#[must_use]
pub fn least(first: i64, second: i64, chance: Chance) -> i64 {
    let end = if first >= second {
        chance.low
    } else {
        chance.high
    };
    // Shifting right rounds down, below zero too.
    ((second << CHANCE_BITS) + end * (first - second)) >> CHANCE_BITS
}

/// `L` of a node from its three children's: the home team wins the game with
/// `home`, if it isn't tied.
#[must_use]
pub fn step(home_win: i64, away_win: i64, tie: i64, home: Chance) -> i64 {
    least(tie, least(home_win, away_win, home), Chance::TIE)
}
