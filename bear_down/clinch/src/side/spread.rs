//! Every value a sum of games can end on, with at most the chance of each
//! (axiom 2 of [the proof](../../../docs/user/how-we-pick-proof.md): each
//! game's chance is the curve's, whatever the others did). It takes one pass
//! over the games, and it is what theorem 5 reads.

use crate::side::sum::{Chance, SURE, most};

/// A sum of one term for each game: a start, and for some games a number
/// more with that game's chance.
pub(crate) struct Spread {
    /// The least it can end on.
    low: i64,
    /// How far apart two values next to each other are.
    step: i64,
    /// At most the chance of `low + place * step`, in parts of [`SURE`].
    chances: Vec<i64>,
    /// How many steps it took to add up.
    pub steps: usize,
}

/// The chance of the other result of a game.
pub(crate) fn other(chance: Chance) -> Chance {
    Chance {
        low: SURE - chance.high,
        high: SURE - chance.low,
    }
}

impl Spread {
    /// The sum that starts at `low` and, for each of `more`, adds its
    /// number, which is above zero, with its chance.
    pub fn of(low: i64, more: &[(i64, Chance)]) -> Spread {
        let step = more.iter().fold(0, |step, &(size, _)| gcd(step, size));
        let step = step.max(1);
        let mut chances = vec![SURE];
        let mut steps = 0;
        for &(size, chance) in more {
            let size = usize::try_from(size / step).unwrap_or(0);
            let before = chances.len();
            steps += before;
            chances.resize(before + size, 0);
            // From the top down, so that each value is moved once.
            for place in (0..before).rev() {
                let now = chances[place];
                chances[place] = most(now, SURE - chance.low);
                chances[place + size] += most(now, chance.high);
            }
        }
        Spread {
            low,
            step,
            chances,
            steps,
        }
    }

    /// At most the chance that it ends on `from`, on `to` or between them.
    pub fn within(&self, from: i64, to: i64) -> i64 {
        let values = (0..).map(|place| self.low + place * self.step);
        let inside = values
            .zip(&self.chances)
            .filter(|&(value, _)| from <= value && value <= to);
        inside.map(|(_, &chance)| chance).sum::<i64>().min(SURE)
    }
}

fn gcd(one: i64, other: i64) -> i64 {
    if other == 0 {
        one
    } else {
        gcd(other, one % other)
    }
}
