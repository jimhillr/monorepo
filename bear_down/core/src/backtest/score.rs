//! Scores for a set of forecasts: each a probability and what happened.

/// Forecasts and their results: `(probability, result)`, where the result is
/// 1 if the event happened, 0 if not (0.5 for a tied game).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Forecasts(Vec<(f64, f64)>);

/// How good a set of forecasts was.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Scores {
    /// How many forecasts were scored.
    pub count: usize,
    /// The mean of `(probability - result)^2`. Lower is better; always
    /// saying 50% scores 0.25.
    pub brier: f64,
    /// The mean of `-ln(probability given to what happened)`. Lower is
    /// better; it punishes confident misses harder than the Brier score.
    pub log_loss: f64,
    /// The Brier score of always saying the share of events that happened.
    /// A model has to beat this to know anything.
    pub base_rate_brier: f64,
    /// The calibration slope: results regressed on the forecasts' log-odds.
    /// 1 is calibrated, under 1 is overconfident (the odds are too extreme)
    /// and over 1 is not confident enough. `None` when it can't be fitted.
    pub slope: Option<f64>,
}

/// One range of forecasts: what was said against what happened.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bin {
    /// The range's lower edge, included.
    pub low: f64,
    /// The range's upper edge, excluded (included for the last range).
    pub high: f64,
    /// How many forecasts fell in the range.
    pub count: usize,
    /// Their mean probability.
    pub predicted: f64,
    /// The share that happened.
    pub actual: f64,
}

/// The smallest and largest probability the log scores use, so a forecast of
/// exactly 0 or 1 from a finite simulation doesn't score infinity.
const CLAMP: f64 = 1e-4;

impl Forecasts {
    /// No forecasts yet.
    pub fn new() -> Self {
        Forecasts::default()
    }

    /// Adds a forecast of `probability` for an event whose `result` is 1
    /// (happened), 0 (didn't) or 0.5 (a tie).
    pub fn push(&mut self, probability: f64, result: f64) {
        self.0.push((probability, result));
    }

    /// Adds every forecast in `other`.
    pub fn extend(&mut self, other: &Forecasts) {
        self.0.extend_from_slice(&other.0);
    }

    /// How many forecasts there are.
    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// Whether there are none.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// The forecasts, in the order they were added.
    pub fn pairs(&self) -> &[(f64, f64)] {
        &self.0
    }

    /// The scores, or `None` with no forecasts.
    pub fn scores(&self) -> Option<Scores> {
        if self.0.is_empty() {
            return None;
        }
        let count = self.0.len();
        let n = count as f64;
        let mean =
            |score: fn(f64, f64) -> f64| self.0.iter().map(|&(p, y)| score(p, y)).sum::<f64>() / n;
        let base_rate = self.0.iter().map(|&(_, y)| y).sum::<f64>() / n;
        Some(Scores {
            count,
            brier: mean(|p, y| (p - y).powi(2)),
            log_loss: mean(|p, y| {
                let p = p.clamp(CLAMP, 1.0 - CLAMP);
                -(y * p.ln() + (1.0 - y) * (1.0 - p).ln())
            }),
            base_rate_brier: self
                .0
                .iter()
                .map(|&(_, y)| (base_rate - y).powi(2))
                .sum::<f64>()
                / n,
            slope: self.slope(),
        })
    }

    /// Fits `result ~ sigmoid(a + b * logit(probability))` by Newton's
    /// method and returns `b`.
    fn slope(&self) -> Option<f64> {
        let (mut a, mut b) = (0.0_f64, 1.0_f64);
        for _ in 0..50 {
            let (mut g0, mut g1, mut h00, mut h01, mut h11) = (0.0, 0.0, 0.0, 0.0, 0.0);
            for &(p, y) in &self.0 {
                let p = p.clamp(CLAMP, 1.0 - CLAMP);
                let x = (p / (1.0 - p)).ln();
                let q = 1.0 / (1.0 + (-(a + b * x)).exp());
                let weight = q * (1.0 - q);
                g0 += y - q;
                g1 += (y - q) * x;
                h00 += weight;
                h01 += weight * x;
                h11 += weight * x * x;
            }
            let det = h00 * h11 - h01 * h01;
            if det.abs() < 1e-12 {
                return None;
            }
            a += (h11 * g0 - h01 * g1) / det;
            b += (h00 * g1 - h01 * g0) / det;
        }
        b.is_finite().then_some(b)
    }

    /// Sorts the forecasts into the ranges between `edges` (ascending) and
    /// compares what was said with what happened in each. Empty ranges are
    /// left out.
    pub fn bins(&self, edges: &[f64]) -> Vec<Bin> {
        edges
            .windows(2)
            .enumerate()
            .filter_map(|(index, edge)| {
                let last = index + 2 == edges.len();
                let inside: Vec<(f64, f64)> = self
                    .0
                    .iter()
                    .copied()
                    .filter(|&(p, _)| p >= edge[0] && (p < edge[1] || (last && p <= edge[1])))
                    .collect();
                let n = inside.len() as f64;
                (!inside.is_empty()).then(|| Bin {
                    low: edge[0],
                    high: edge[1],
                    count: inside.len(),
                    predicted: inside.iter().map(|&(p, _)| p).sum::<f64>() / n,
                    actual: inside.iter().map(|&(_, y)| y).sum::<f64>() / n,
                })
            })
            .collect()
    }

    /// The same forecasts seen from the favorite's side: a forecast under
    /// 50% becomes its complement, so bins from 50% up cover every game.
    pub fn favorites(&self) -> Forecasts {
        Forecasts(
            self.0
                .iter()
                .map(|&(p, y)| if p >= 0.5 { (p, y) } else { (1.0 - p, 1.0 - y) })
                .collect(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(actual: f64, expected: f64, within: f64) {
        assert!(
            (actual - expected).abs() < within,
            "expected {expected}, got {actual}"
        );
    }

    /// Forecasts of `p` that come true `hits` times in `of`.
    fn group(forecasts: &mut Forecasts, p: f64, hits: u32, of: u32) {
        for index in 0..of {
            forecasts.push(p, if index < hits { 1.0 } else { 0.0 });
        }
    }

    #[test]
    fn no_forecasts_have_no_scores() {
        assert_eq!(Forecasts::new().scores(), None);
        assert!(Forecasts::new().is_empty());
    }

    #[test]
    fn coin_flips_score_a_quarter() {
        let mut forecasts = Forecasts::new();
        group(&mut forecasts, 0.5, 50, 100);
        let scores = forecasts.scores().unwrap_or_else(|| panic!("no scores"));
        assert_eq!(scores.count, 100);
        close(scores.brier, 0.25, 1e-12);
        close(scores.base_rate_brier, 0.25, 1e-12);
        close(scores.log_loss, std::f64::consts::LN_2, 1e-12);
    }

    #[test]
    fn calibrated_forecasts_have_slope_one() {
        let mut forecasts = Forecasts::new();
        group(&mut forecasts, 0.2, 200, 1000);
        group(&mut forecasts, 0.5, 500, 1000);
        group(&mut forecasts, 0.8, 800, 1000);
        let slope = forecasts.scores().and_then(|scores| scores.slope);
        close(slope.unwrap_or(f64::NAN), 1.0, 1e-6);
    }

    #[test]
    fn overconfident_forecasts_have_a_slope_under_one() {
        // Said 10% and 90%; happened 30% and 70%.
        let mut forecasts = Forecasts::new();
        group(&mut forecasts, 0.1, 300, 1000);
        group(&mut forecasts, 0.9, 700, 1000);
        let slope = forecasts.scores().and_then(|scores| scores.slope);
        assert!(slope.is_some_and(|slope| slope < 0.5), "{slope:?}");
    }

    #[test]
    fn cautious_forecasts_have_a_slope_over_one() {
        let mut forecasts = Forecasts::new();
        group(&mut forecasts, 0.4, 200, 1000);
        group(&mut forecasts, 0.6, 800, 1000);
        let slope = forecasts.scores().and_then(|scores| scores.slope);
        assert!(slope.is_some_and(|slope| slope > 2.0), "{slope:?}");
    }

    #[test]
    fn certain_forecasts_do_not_score_infinity() {
        let mut forecasts = Forecasts::new();
        forecasts.push(1.0, 0.0);
        forecasts.push(0.0, 0.0);
        let scores = forecasts.scores().unwrap_or_else(|| panic!("no scores"));
        assert!(scores.log_loss.is_finite());
    }

    #[test]
    fn bins_compare_said_with_happened() {
        let mut forecasts = Forecasts::new();
        group(&mut forecasts, 0.25, 1, 4);
        group(&mut forecasts, 0.75, 4, 4);
        forecasts.push(1.0, 1.0);
        let bins = forecasts.bins(&[0.0, 0.5, 1.0]);
        assert_eq!(bins.len(), 2);
        assert_eq!(bins[0].count, 4);
        close(bins[0].predicted, 0.25, 1e-12);
        close(bins[0].actual, 0.25, 1e-12);
        // The last range includes its upper edge.
        assert_eq!(bins[1].count, 5);
        close(bins[1].actual, 1.0, 1e-12);
        assert!(forecasts.bins(&[0.3, 0.4]).is_empty());
    }

    #[test]
    fn favorites_fold_underdogs_over() {
        let mut forecasts = Forecasts::new();
        forecasts.push(0.3, 0.0);
        forecasts.push(0.6, 0.0);
        assert_eq!(forecasts.favorites().pairs(), &[(0.7, 1.0), (0.6, 0.0)]);
    }
}
