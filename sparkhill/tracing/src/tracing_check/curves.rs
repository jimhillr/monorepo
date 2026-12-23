//! The `curves` check: judges strokes, their order and direction, shape,
//! size and place on the lines as separate things, after lining the
//! tracing up with the letter (design section 2 of the tracing accuracy
//! plan, `docs/plans/2026-12-tracing-accuracy.md`).
//!
//! 1. Clean up: drop a stray tap while there are too many strokes.
//! 2. Strokes: pair the learner's strokes with the letter's in the order
//!    drawn; the wrong number is a miss of its own.
//! 3. Line up: move each letter of a word by the centre of its ink, and
//!    scale the whole tracing by one factor, the ratio of the ink's spread,
//!    both without the dots of an i or j.
//!    Sideways moves are free; the scale and the up-and-down move are kept
//!    as measures.
//! 4. Shape, order and direction, per stroke: the Fréchet distance (the
//!    leash) and the average distance under time warping, both of which
//!    walk the two strokes from start to end together. A dot is held to
//!    the leash alone.
//! 5. Size and place: the scale within a band, the move up or down within a
//!    tolerance. Height on the lines is what tells c from C and o from O.
//!
//! Every tolerance is a constant below, starting from the plan's prototype;
//! the labelled tracings of phase 7 set the ones to ship.

use super::geometry::{Strokes, Xy, distance, normalize};
use super::paths::{Ink, frechet, ink, length, resample, warped_average};
use super::points::MIN_POINTS;
use super::{Measure, Path, Reason, TracingCheck, Verdict};
use crate::letters::Letters;

/// Points each stroke is resampled to before two strokes are compared.
const POINTS_PER_STROKE: usize = 48;
/// The longest leash (Fréchet distance) a stroke may need, in line units.
pub const LEASH: f64 = 18.0;
/// The largest average distance under time warping, in line units.
const AVERAGE: f64 = 6.0;
/// The smallest and largest size, as a share of the letter's.
const SCALE_BAND: (f64, f64) = (0.75, 1.25);
/// How far up or down a letter's ink may sit from the letter's, in line units.
const DROP: f64 = 20.0;
/// A stroke shorter than this, in line units, is a stray tap when there are
/// more strokes than the letter has.
const TAP_LENGTH: f64 = 4.0;
/// A letter's stroke shorter than this, in line units, is a dot. Every set's
/// dots are under 5 and its next shortest stroke is over 20.
const DOT_LENGTH: f64 = 10.0;

/// The check that knows the letter's strokes, their order and direction,
/// judging by the letters of one set (the `letters` mode), aligned or not
/// (the `aligned` mode).
pub struct Curves(pub Letters);

impl TracingCheck for Curves {
    fn name(&self) -> &'static str {
        "curves"
    }

    fn verdict(&self, expression: &str, recording: &Path) -> Verdict {
        crate::letters::patterns(self.0, expression).map_or_else(
            || Verdict::failed(Reason::Unreadable),
            |patterns| Self::check(&patterns, recording),
        )
    }
}

impl Curves {
    /// Judges `recording` against `patterns`, one per letter of what
    /// should be drawn, in order.
    pub fn check(patterns: &[Path], recording: &Path) -> Verdict {
        if recording.path.len() < MIN_POINTS {
            return Verdict::failed(Reason::TooLittleInk);
        }
        let letters: Option<Vec<Strokes>> = patterns.iter().map(normalize).collect();
        let (Some(letters), Some(drawn)) =
            (letters.filter(|l| !l.is_empty()), normalize(recording))
        else {
            return Verdict::failed(Reason::Unreadable);
        };
        let want = letters.iter().map(Vec::len).sum();
        let drawn = without_taps(drawn, want);
        if drawn.len() != want {
            return Verdict::failed(Reason::StrokeCount {
                drawn: drawn.len(),
                want,
            });
        }
        let Some(pairs) = pair_letters(&letters, &drawn) else {
            return Verdict::failed(Reason::TooLittleInk);
        };
        judge(&pairs)
    }
}

/// One letter of the expression with the learner's strokes for it, and the
/// ink of each.
struct LetterPair<'a> {
    want: &'a [Vec<Xy>],
    drawn: &'a [Vec<Xy>],
    want_ink: Ink,
    drawn_ink: Ink,
    /// Strokes before this letter's, to number strokes across a word.
    first_stroke: usize,
}

/// `drawn` with stray taps dropped while there are more strokes than
/// `want`. Of the strokes no longer than a tap, the one farthest from the
/// other ink goes first, so the dot of an i or j stays.
fn without_taps(mut drawn: Strokes, want: usize) -> Strokes {
    while drawn.len() > want {
        let stray = (0..drawn.len())
            .filter(|&i| length(&drawn[i]) < TAP_LENGTH)
            .map(|i| {
                let away = drawn[i].first().map_or(0.0, |&p| {
                    drawn
                        .iter()
                        .enumerate()
                        .filter(|&(j, _)| j != i)
                        .flat_map(|(_, s)| s.iter())
                        .map(|&q| distance(p, q))
                        .fold(f64::INFINITY, f64::min)
                });
                (i, away)
            })
            .max_by(|a, b| a.1.total_cmp(&b.1));
        let Some((stray, _)) = stray else {
            break;
        };
        drawn.remove(stray);
    }
    drawn
}

/// The learner's strokes split among the letters, in order. `None` when a
/// letter's strokes, or the learner's for it, have no length.
fn pair_letters<'a>(letters: &'a [Strokes], drawn: &'a Strokes) -> Option<Vec<LetterPair<'a>>> {
    let mut first_stroke = 0;
    letters
        .iter()
        .map(|want| {
            let mine = &drawn[first_stroke..first_stroke + want.len()];
            let dots = want.iter().filter(|s| length(s) < DOT_LENGTH).count();
            let pair = LetterPair {
                want,
                drawn: mine,
                want_ink: ink_without_dots(want, dots)?,
                drawn_ink: ink_without_dots(mine, dots)?,
                first_stroke,
            };
            first_stroke += want.len();
            Some(pair)
        })
        .collect()
}

/// The ink of `strokes` but for the `dots` shortest of them, or of all of
/// them when nothing else is left. A tapped dot can have no length and a
/// drawn one a few units, and so far from the rest of an i or j that would
/// change the letter's size by half, so dots don't say how big or where
/// the letter is. The shortest are left out whatever order they came in,
/// so a dot drawn first is still judged as the wrong order.
fn ink_without_dots(strokes: &[Vec<Xy>], dots: usize) -> Option<Ink> {
    if dots == 0 || dots >= strokes.len() {
        return ink(strokes);
    }
    let mut rest = strokes.to_vec();
    rest.sort_by(|a, b| length(b).total_cmp(&length(a)));
    rest.truncate(strokes.len() - dots);
    ink(&rest)
}

/// Steps 3 to 5 on letters whose strokes pair up.
fn judge(pairs: &[LetterPair]) -> Verdict {
    let mut verdict = Verdict::default();
    // One scale for the whole tracing: the learner's spread over the
    // letter's, weighted by how much ink each letter has.
    let scale = pairs
        .iter()
        .map(|p| p.drawn_ink.spread * p.want_ink.length)
        .sum::<f64>()
        / (pairs
            .iter()
            .map(|p| p.want_ink.spread * p.want_ink.length)
            .sum::<f64>())
        .max(f64::MIN_POSITIVE);
    let drop = pairs
        .iter()
        .map(|p| (p.drawn_ink.centre.1 - p.want_ink.centre.1).abs())
        .fold(0.0, f64::max);
    verdict.measures.push(Measure::new("scale", scale));
    verdict.measures.push(Measure::new("drop", drop));
    if !(SCALE_BAND.0..=SCALE_BAND.1).contains(&scale) {
        verdict.reasons.push(Reason::Size);
    }
    if drop > DROP {
        verdict.reasons.push(Reason::OffTheLines);
    }
    if scale > 0.0 && scale.is_finite() {
        strokes(pairs, scale, &mut verdict);
    }
    verdict
}

/// Step 4: every stroke against its letter's stroke, lined up.
fn strokes(pairs: &[LetterPair], scale: f64, verdict: &mut Verdict) {
    let (mut worst_leash, mut worst_average) = (0.0_f64, 0.0_f64);
    for pair in pairs {
        let want: Vec<Vec<Xy>> = pair
            .want
            .iter()
            .map(|s| lined_up(s, pair.want_ink.centre, 1.0))
            .collect();
        for (i, stroke) in pair.drawn.iter().enumerate() {
            let mine = lined_up(stroke, pair.drawn_ink.centre, scale);
            let (leash, average) = (frechet(&mine, &want[i]), warped_average(&mine, &want[i]));
            worst_leash = worst_leash.max(leash);
            worst_average = worst_average.max(average);
            if !close(&mine, &want[i]) {
                verdict.reasons.push(why_stroke_missed(
                    &mine,
                    &want,
                    i,
                    pair.first_stroke + i + 1,
                ));
            }
        }
    }
    verdict.measures.push(Measure::new("leash", worst_leash));
    verdict
        .measures
        .push(Measure::new("average distance", worst_average));
}

/// `stroke` resampled, moved so `centre` is at the origin and divided by
/// `scale`.
fn lined_up(stroke: &[Xy], centre: Xy, scale: f64) -> Vec<Xy> {
    resample(stroke, POINTS_PER_STROKE)
        .into_iter()
        .map(|(x, y)| ((x - centre.0) / scale, (y - centre.1) / scale))
        .collect()
}

/// Whether two lined-up strokes are the same path, the same way round.
///
/// A dot is all one place, so its average distance is only how far off it
/// was put, and `AVERAGE` would hold it far closer than any point of
/// another stroke. The leash alone holds its place and its size.
fn close(mine: &[Xy], want: &[Xy]) -> bool {
    let dot = length(want) < DOT_LENGTH;
    frechet(mine, want) <= LEASH && (dot || warped_average(mine, want) <= AVERAGE)
}

/// Why stroke `i` of a letter missed: it is right but backwards, it is
/// another of the letter's strokes, or its shape is off. `number` counts
/// strokes across the whole tracing, from 1.
fn why_stroke_missed(mine: &[Xy], want: &[Vec<Xy>], i: usize, number: usize) -> Reason {
    let reversed: Vec<Xy> = mine.iter().rev().copied().collect();
    if close(&reversed, &want[i]) {
        Reason::Direction { stroke: number }
    } else if want
        .iter()
        .enumerate()
        .any(|(j, w)| j != i && (close(mine, w) || close(&reversed, w)))
    {
        Reason::Order { stroke: number }
    } else {
        Reason::Shape {
            stroke: Some(number),
        }
    }
}

#[cfg(test)]
#[path = "curves_tests.rs"]
mod tests;
