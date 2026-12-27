//! A logistic regression with one slope, by Newton's method.

use anyhow::bail;
use bear_down_clinch::curve::{Curve, logistic};

/// One decided game: how far ahead the home team was, and whether it won.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sample {
    pub gap: f64,
    pub home_won: bool,
}

/// Steps allowed; a fit takes about five.
const STEPS: u32 = 50;
/// A step this small changes nothing the file keeps.
const DONE: f64 = 1e-12;

/// The curve most likely to have given these results, with the standard
/// errors of its two numbers.
pub fn fit(samples: &[Sample]) -> anyhow::Result<Curve> {
    let (mut home_edge, mut slope) = (0.0_f64, 0.0_f64);
    for _ in 0..STEPS {
        let sums = Sums::at(samples, home_edge, slope);
        let determinant = sums.determinant();
        if !determinant.is_finite() || determinant <= 0.0 {
            bail!("these games don't settle a curve: every gap is the same, or there are too few");
        }
        let edge_step = (sums.gaps_squared * sums.miss - sums.gaps * sums.miss_gap) / determinant;
        let slope_step = (sums.weight * sums.miss_gap - sums.gaps * sums.miss) / determinant;
        home_edge += edge_step;
        slope += slope_step;
        if edge_step.abs() < DONE && slope_step.abs() < DONE {
            let sums = Sums::at(samples, home_edge, slope);
            let determinant = sums.determinant();
            return Ok(Curve {
                games: u32::try_from(samples.len())?,
                home_wins: u32::try_from(samples.iter().filter(|game| game.home_won).count())?,
                home_edge,
                home_edge_error: (sums.gaps_squared / determinant).sqrt(),
                slope,
                slope_error: (sums.weight / determinant).sqrt(),
            });
        }
    }
    bail!("the fit didn't settle in {STEPS} steps")
}

/// The slope and the curvature of the log-likelihood at one curve.
#[derive(Default)]
struct Sums {
    miss: f64,
    miss_gap: f64,
    weight: f64,
    gaps: f64,
    gaps_squared: f64,
}

impl Sums {
    fn at(samples: &[Sample], home_edge: f64, slope: f64) -> Self {
        let mut sums = Sums::default();
        for sample in samples {
            let chance = logistic(home_edge + slope * sample.gap);
            let miss = f64::from(u8::from(sample.home_won)) - chance;
            let weight = chance * (1.0 - chance);
            sums.miss += miss;
            sums.miss_gap += miss * sample.gap;
            sums.weight += weight;
            sums.gaps += weight * sample.gap;
            sums.gaps_squared += weight * sample.gap * sample.gap;
        }
        sums
    }

    fn determinant(&self) -> f64 {
        self.weight * self.gaps_squared - self.gaps * self.gaps
    }
}
