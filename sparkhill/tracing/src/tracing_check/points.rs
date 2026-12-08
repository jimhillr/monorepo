//! The `points` check, today's default: compares the ink as sets of points.
//!
//! Both paths are put in line units with the leftmost ink at x = 0. A
//! tracing passes when its size, height on the guide lines, the start and
//! end of every stroke and the shape of its ink are all close to the
//! pattern's. The tolerances allow for a young learner's wobbly finger, but
//! are tight enough that no letter passes as another (tested in `tests.rs`).
//! It can't see stroke order or direction: the tracing accuracy plan's
//! `curves` check is for that.

use super::geometry::{LINE_HEIGHT, Strokes, Xy, bounds, combine, distance, normalize};
use super::{Measure, Path, Reason, TracingCheck, Verdict};
use std::collections::HashMap;

/// Fewest recorded points that can count as a tracing.
pub const MIN_POINTS: usize = 10;
/// How far a stroke's start or end may be from the pattern's, as a fraction
/// of the pattern's size (its larger side).
const POINT_TOLERANCE: f64 = 0.15;
/// How far the width or height may be from the pattern's, as a fraction of
/// the pattern's size.
const SIZE_TOLERANCE: f64 = 0.25;
/// How far the vertical centre may be from the pattern's, as a fraction of
/// the line height.
const HEIGHT_TOLERANCE: f64 = 0.2;
/// How far a point of ink may be from the other path's ink (the learner's
/// from the pattern's, and the pattern's from the learner's) and still count
/// as on it, in normalized units.
const SHAPE_TOLERANCE: f64 = 8.0;
/// The share of ink that may be off the other path's ink.
const OFF_SHAPE_SHARE: f64 = 0.1;
/// Spacing of the points the shape check compares, in normalized units.
const SAMPLE_STEP: f64 = 4.0;

/// Today's check: size, place, stroke ends and ink, each as a set.
pub struct Points;

impl TracingCheck for Points {
    fn name(&self) -> &'static str {
        "points"
    }

    fn verdict(&self, expression: &str, recording: &Path) -> Verdict {
        crate::patterns::patterns(expression).map_or_else(
            || Verdict::failed(Reason::Unreadable),
            |patterns| Self::check(&patterns, recording),
        )
    }
}

impl Points {
    /// Judges `recording` against `patterns`, one per letter of what
    /// should be drawn, in order.
    #[must_use]
    pub fn check(patterns: &[Path], recording: &Path) -> Verdict {
        if recording.path.len() < MIN_POINTS {
            return Verdict::failed(Reason::TooLittleInk);
        }
        let (Some(template), Some(user)) = (
            (!patterns.is_empty()).then(|| combine(patterns)).flatten(),
            normalize(recording),
        ) else {
            return Verdict::failed(Reason::Unreadable);
        };
        let mut verdict = Verdict::default();
        size_and_place(&template, &user, &mut verdict);
        if !ends_match(&template, &user) {
            verdict.reasons.push(Reason::StrokeEnds);
        }
        let (t_ink, u_ink) = (resample(&template), resample(&user));
        let off = off_share(&u_ink, &t_ink).max(off_share(&t_ink, &u_ink));
        verdict.measures.push(Measure::new("off-shape share", off));
        if off > OFF_SHAPE_SHARE {
            verdict.reasons.push(Reason::Shape { stroke: None });
        }
        verdict
    }
}

/// Width, height and vertical centre against the pattern's.
fn size_and_place(template: &Strokes, user: &Strokes, verdict: &mut Verdict) {
    let (t, u) = (bounds(template), bounds(user));
    let size = t.width.max(t.height).max(1.0);
    let size_off = (t.width - u.width).abs().max((t.height - u.height).abs()) / size;
    let drop = (t.centre_y - u.centre_y).abs();
    verdict
        .measures
        .push(Measure::new("size difference", size_off));
    verdict
        .measures
        .push(Measure::new("height difference", drop));
    if size_off > SIZE_TOLERANCE {
        verdict.reasons.push(Reason::Size);
    }
    if drop > HEIGHT_TOLERANCE * LINE_HEIGHT {
        verdict.reasons.push(Reason::OffTheLines);
    }
}

/// Every stroke of the pattern starts and ends near some stroke of the
/// tracing, and the other way round, so nothing is missed or extra.
fn ends_match(template: &Strokes, user: &Strokes) -> bool {
    let size = {
        let t = bounds(template);
        t.width.max(t.height).max(1.0)
    };
    let near = |a: &[Xy], b: &[Xy]| {
        a.iter()
            .all(|p| b.iter().any(|q| distance(*p, *q) <= POINT_TOLERANCE * size))
    };
    let (t_ends, u_ends) = (stroke_ends(template), stroke_ends(user));
    near(&t_ends.0, &u_ends.0)
        && near(&t_ends.1, &u_ends.1)
        && near(&u_ends.0, &t_ends.0)
        && near(&u_ends.1, &t_ends.1)
}

/// Points along every stroke, about `SAMPLE_STEP` apart.
fn resample(strokes: &Strokes) -> Vec<Xy> {
    let mut points = Vec::new();
    for stroke in strokes {
        let Some(&first) = stroke.first() else {
            continue;
        };
        points.push(first);
        for w in stroke.windows(2) {
            let steps = (distance(w[0], w[1]) / SAMPLE_STEP).ceil().max(1.0);
            let mut i = 1.0;
            while i <= steps {
                let t = i / steps;
                points.push((
                    w[0].0 + (w[1].0 - w[0].0) * t,
                    w[0].1 + (w[1].1 - w[0].1) * t,
                ));
                i += 1.0;
            }
        }
    }
    points
}

/// The share of the points of `from` farther than `SHAPE_TOLERANCE` from
/// every point of `to`.
fn off_share(from: &[Xy], to: &[Xy]) -> f64 {
    if from.is_empty() || to.is_empty() {
        return 1.0;
    }
    let grid = Grid::new(to);
    let off = from.iter().filter(|p| !grid.has_near(**p)).count();
    share(off, from.len())
}

/// Points in square cells `SHAPE_TOLERANCE` wide, so finding one within
/// `SHAPE_TOLERANCE` of a point looks only in the 9 cells around it instead
/// of at every point: the check costs about the ink's length, not its
/// square, and gives the same answers.
struct Grid {
    cells: HashMap<(i64, i64), Vec<Xy>>,
}

impl Grid {
    fn new(points: &[Xy]) -> Self {
        let mut cells: HashMap<(i64, i64), Vec<Xy>> = HashMap::new();
        for &p in points {
            cells.entry(cell(p)).or_default().push(p);
        }
        Self { cells }
    }

    /// Whether some point is within `SHAPE_TOLERANCE` of `p`.
    fn has_near(&self, p: Xy) -> bool {
        let (cx, cy) = cell(p);
        (cx - 1..=cx + 1).any(|x| {
            (cy - 1..=cy + 1).any(|y| {
                self.cells
                    .get(&(x, y))
                    .is_some_and(|points| points.iter().any(|q| distance(p, *q) <= SHAPE_TOLERANCE))
            })
        })
    }
}

/// The grid cell holding `p`.
#[expect(
    clippy::cast_possible_truncation,
    reason = "ink is a few thousand units across, far inside i64"
)]
fn cell(p: Xy) -> (i64, i64) {
    (
        (p.0 / SHAPE_TOLERANCE).floor() as i64,
        (p.1 / SHAPE_TOLERANCE).floor() as i64,
    )
}

/// `part` of `whole` as a fraction; both are counts of points, far below
/// the 2^52 where an `f64` stops holding every whole number.
#[expect(
    clippy::cast_precision_loss,
    reason = "point counts are far below 2^52"
)]
fn share(part: usize, whole: usize) -> f64 {
    part as f64 / whole as f64
}

/// The first and the last point of every stroke.
fn stroke_ends(strokes: &Strokes) -> (Vec<Xy>, Vec<Xy>) {
    let starts = strokes.iter().filter_map(|s| s.first().copied()).collect();
    let ends = strokes.iter().filter_map(|s| s.last().copied()).collect();
    (starts, ends)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The grid's answer is the plain one, `to.iter().any(...)`, at every
    /// distance, the edge of `SHAPE_TOLERANCE` included.
    #[test]
    fn the_grid_finds_exactly_the_points_a_full_search_finds() {
        let to: Vec<Xy> = (0..40)
            .map(|i| {
                let i = f64::from(i);
                (i * 3.7 - 20.0, (i * 0.9).sin() * 30.0)
            })
            .collect();
        let grid = Grid::new(&to);
        for i in -120..=120 {
            for j in -60..=60 {
                let p = (f64::from(i) * 0.75, f64::from(j) * 0.75);
                let plain = to.iter().any(|q| distance(p, *q) <= SHAPE_TOLERANCE);
                assert_eq!(grid.has_near(p), plain, "{p:?}");
            }
        }
        // Exactly SHAPE_TOLERANCE away, across a cell edge, counts as near.
        let edge = Grid::new(&[(7.9, 0.0)]);
        assert!(edge.has_near((7.9 + SHAPE_TOLERANCE, 0.0)));
        assert!(!edge.has_near((7.9 + SHAPE_TOLERANCE + 0.01, 0.0)));
    }
}
