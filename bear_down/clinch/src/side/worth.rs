//! What each seed is worth: its chance of winning the Super Bowl in the
//! league's bracket between equal teams (axiom 1), as exact polynomials in
//! the home rate, and their Bernstein columns over the range of home rates a
//! pick has to hold for (theorems 1 and 4 of
//! [the proof](../../../docs/user/how-we-pick-proof.md)).

use crate::curve::{Yearly, logistic};
use crate::side::sum::WORTH;

/// The degree the polynomials are written in.
const DEGREE: usize = 6;

/// The columns of theorem 4: a pick is proven when it holds with each.
pub const COLUMNS: usize = DEGREE + 1;

/// The columns, and the home rate of the curve itself after them: the swing
/// that puts the picks in order.
pub const RATES: usize = COLUMNS + 1;

/// The place of the curve's own home rate among [`RATES`].
pub const ON_THE_CURVE: usize = COLUMNS;

/// A home rate is counted in this many parts, so that every column is an
/// exact fraction in an `i128`.
const PARTS: i128 = 10_000;

/// The coefficients of 1, h, h² and so on.
pub type Polynomial = [i64; DEGREE + 1];

/// One number for each of [`RATES`].
pub type Rates = [i64; RATES];

/// Twice the chance that each seed, the best first, wins the Super Bowl: its
/// chance of winning the conference, where the better seed is at home and
/// the home team wins with chance h. The best seeds have a week off, as many
/// as it takes to leave four after the first round, and every round pairs
/// the best seed left with the worst.
#[must_use]
pub fn roads(seeds: usize) -> Vec<Polynomial> {
    let mut roads = vec![[0; DEGREE + 1]; seeds];
    let mut one = [0; DEGREE + 1];
    one[0] = 1;
    let alive: Vec<usize> = (0..seeds).collect();
    round(&alive, one, &mut roads);
    roads
}

/// Plays the round of the seeds still `alive`, reached with `chance`.
fn round(alive: &[usize], chance: Polynomial, roads: &mut [Polynomial]) {
    if let [winner] = alive {
        for (sum, part) in roads[*winner].iter_mut().zip(chance) {
            *sum += part;
        }
        return;
    }
    let off = if alive.len() > 4 { 8 - alive.len() } else { 0 };
    let playing = &alive[off..];
    let games = playing.len() / 2;
    for upsets in 0..1_usize << games {
        let mut left = alive[..off].to_vec();
        let mut chance = chance;
        for game in 0..games {
            let away_wins = upsets & (1 << game) != 0;
            let (home, away) = (playing[game], playing[playing.len() - 1 - game]);
            left.push(if away_wins { away } else { home });
            chance = times(chance, away_wins);
        }
        left.sort_unstable();
        round(&left, chance, roads);
    }
}

/// `chance` times h, or times 1 - h when the away team wins. No seed plays
/// more than three rounds and no round has more than three games, two and
/// one, so the degree stays inside [`DEGREE`].
fn times(chance: Polynomial, away_wins: bool) -> Polynomial {
    let shifted: Polynomial =
        std::array::from_fn(|power| if power == 0 { 0 } else { chance[power - 1] });
    if away_wins {
        std::array::from_fn(|power| chance[power] - shifted[power])
    } else {
        shifted
    }
}

/// The value of `road` / 2 in the column with these home rates, in parts of
/// [`WORTH`], rounded down and up. With six equal rates it is the value at
/// that rate; with some at one end of a range and the rest at the other it
/// is a Bernstein coefficient over the range (the polynomial's blossom).
fn column(road: &Polynomial, rates: [i128; DEGREE]) -> (i64, i64) {
    // The sums of products of `count` of the rates.
    let mut products = [0_i128; DEGREE + 1];
    products[0] = 1;
    for rate in rates {
        for count in (1..=DEGREE).rev() {
            products[count] += products[count - 1] * rate;
        }
    }
    // One denominator for all: 60 is a multiple of every choice of so many
    // of six (1, 6, 15 and 20).
    let choices = [1, 6, 15, 20, 15, 6, 1];
    let mut top = 0_i128;
    let mut scale = PARTS.pow(6);
    for (count, choices) in choices.into_iter().enumerate() {
        top += i128::from(road[count]) * products[count] * (60 / choices) * scale;
        scale /= PARTS;
    }
    let bottom = 2 * 60 * PARTS.pow(6);
    let parts = top * i128::from(WORTH);
    let down = parts.div_euclid(bottom);
    let up = down + i128::from(parts.rem_euclid(bottom) != 0);
    // A chance is at most 1, so both fit.
    (
        i64::try_from(down).unwrap_or(i64::MIN),
        i64::try_from(up).unwrap_or(i64::MAX),
    )
}

/// What each seed is worth at each of [`RATES`], rounded down and up. The
/// last row is a team that is out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Worth {
    low: Vec<Rates>,
    high: Vec<Rates>,
}

impl Worth {
    /// For a conference with `seeds` seeds and the home rates of `yearly`,
    /// the range widened to whole ten-thousandths. `None` unless a better
    /// seed is worth more in every column, which is what the proof needs.
    #[must_use]
    pub fn of(seeds: usize, yearly: &Yearly) -> Option<Worth> {
        #[allow(clippy::cast_precision_loss)]
        let parts = |rate: f64| rate * PARTS as f64;
        #[allow(clippy::cast_possible_truncation)]
        let [low, high, curve] = [
            parts(yearly.home_range.low).floor(),
            parts(yearly.home_range.high).ceil(),
            parts(logistic(yearly.curve.home_edge)).round(),
        ]
        .map(|rate| rate as i128);
        let range = 0 < low && low <= high && high < PARTS;
        if !(range && (low..=high).contains(&curve)) {
            return None;
        }
        let rates = |rate: usize| -> [i128; DEGREE] {
            std::array::from_fn(|place| match rate {
                ON_THE_CURVE => curve,
                _ if place < rate => high,
                _ => low,
            })
        };
        let rows: Vec<[(i64, i64); RATES]> = roads(seeds)
            .iter()
            .map(|road| std::array::from_fn(|rate| column(road, rates(rate))))
            .chain([[(0, 0); RATES]])
            .collect();
        let falls = rows
            .windows(2)
            .all(|pair| (0..RATES).all(|rate| pair[0][rate].0 > pair[1][rate].1));
        falls.then(|| Worth {
            low: rows.iter().map(|row| row.map(|value| value.0)).collect(),
            high: rows.iter().map(|row| row.map(|value| value.1)).collect(),
        })
    }

    /// The least that ending on `one` is worth more than ending on `other`,
    /// at each rate. Seeds count from 1, and one past the last is out.
    #[must_use]
    pub fn gap(&self, one: usize, other: usize) -> Rates {
        if one == other {
            return [0; RATES];
        }
        std::array::from_fn(|rate| self.low[one - 1][rate] - self.high[other - 1][rate])
    }
}
