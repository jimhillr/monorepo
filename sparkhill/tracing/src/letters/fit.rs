//! The one-off fitter that made the first letter files from the recorded
//! patterns in `patterns.json`: least-squares cubic fitting (Schneider's
//! algorithm, "An Algorithm for Automatically Fitting Digitized Curves",
//! Graphics Gems, 1990), split at sharp corners and wherever a curve drifts
//! more than [`TOLERANCE`] from a recorded point.
//!
//! The files are the truth once an expert has corrected them, so this only
//! writes them when asked:
//! `FIT_LETTERS=1 cargo test fit_letters_from_patterns -- --ignored` in
//! `tracing`. It refuses to run without `FIT_LETTERS`.

use super::{Cubic, Letter, Xy, point_at, svg};
use crate::tracing_scorecard::cases;

/// The farthest a fitted curve may be from a recorded point, in line units,
/// before rounding to the file's one decimal place.
pub const TOLERANCE: f64 = 0.9;
/// A turn sharper than this many degrees, over [`CORNER_REACH`] either
/// side, is a corner, where a stroke is split before fitting.
const CORNER_DEGREES: f64 = 55.0;
/// How far either side of a point, in line units, its turn is measured.
const CORNER_REACH: f64 = 4.0;
/// Newton steps to improve the parameters before splitting a piece.
const REPARAMETERIZE_STEPS: usize = 12;

/// `points` (one stroke, in line units) as joined cubic segments.
pub fn fit_stroke(points: &[Xy]) -> Vec<Cubic> {
    let mut pts: Vec<Xy> = Vec::with_capacity(points.len());
    for &p in points {
        if pts.last() != Some(&p) {
            pts.push(p);
        }
    }
    let Some(&first) = pts.first() else {
        return Vec::new();
    };
    if pts.len() < 2 {
        return vec![[first; 4]];
    }
    let mut segments = Vec::new();
    let mut start = 0;
    for corner in corners(&pts).into_iter().chain([pts.len() - 1]) {
        let piece = &pts[start..=corner];
        if piece.len() >= 2 {
            let (t1, t2) = (end_tangent(piece), end_tangent_back(piece));
            fit_piece(piece, t1, t2, &mut segments);
        }
        start = corner;
    }
    segments
}

/// Indexes of the points where the stroke turns sharply, at most one per
/// run of sharp points (the sharpest).
fn corners(pts: &[Xy]) -> Vec<usize> {
    let lengths = along(pts);
    let total = lengths.last().copied().unwrap_or(0.0);
    let angle = |i: usize| {
        let (here, at) = (pts[i], lengths[i]);
        if at < CORNER_REACH || total - at < CORNER_REACH {
            return 0.0;
        }
        let back = pts[lengths
            .iter()
            .rposition(|&l| l <= at - CORNER_REACH)
            .unwrap_or(0)];
        let ahead = pts[lengths
            .iter()
            .position(|&l| l >= at + CORNER_REACH)
            .unwrap_or(pts.len() - 1)];
        let (a, b) = (sub(here, back), sub(ahead, here));
        let cos = dot(a, b) / (norm(a) * norm(b)).max(f64::MIN_POSITIVE);
        cos.clamp(-1.0, 1.0).acos().to_degrees()
    };
    let mut found = Vec::new();
    let mut run: Option<(usize, f64)> = None;
    for i in 1..pts.len() - 1 {
        let a = angle(i);
        if a > CORNER_DEGREES {
            if run.is_none_or(|(_, best)| a > best) {
                run = Some((i, a));
            }
        } else if let Some((at, _)) = run.take() {
            found.push(at);
        }
    }
    found.extend(run.map(|(at, _)| at));
    found
}

/// Fits `pts` with one cubic leaving along `t1` and arriving along `t2`,
/// or splits it at the worst point and fits each half.
fn fit_piece(pts: &[Xy], t1: Xy, t2: Xy, out: &mut Vec<Cubic>) {
    if pts.len() == 2 {
        let third = norm(sub(pts[1], pts[0])) / 3.0;
        out.push([
            pts[0],
            add(pts[0], scale(t1, third)),
            add(pts[1], scale(t2, third)),
            pts[1],
        ]);
        return;
    }
    let mut u = chord_parameters(pts);
    let mut curve = least_squares(pts, &u, t1, t2);
    let (mut error, mut worst) = max_error(pts, &curve, &u);
    for _ in 0..REPARAMETERIZE_STEPS {
        if error <= TOLERANCE {
            break;
        }
        u = reparameterize(pts, &curve, &u);
        curve = least_squares(pts, &u, t1, t2);
        (error, worst) = max_error(pts, &curve, &u);
    }
    if error <= TOLERANCE {
        out.push(curve);
        return;
    }
    let worst = worst.clamp(1, pts.len() - 2);
    let centre = unit(sub(pts[worst - 1], pts[worst + 1]));
    fit_piece(&pts[..=worst], t1, centre, out);
    fit_piece(&pts[worst..], scale(centre, -1.0), t2, out);
}

/// The cubic from `pts[0]` to the last point, along the given tangents,
/// whose control points' distances best fit the points at parameters `u`.
fn least_squares(pts: &[Xy], u: &[f64], t1: Xy, t2: Xy) -> Cubic {
    let (p0, p3) = (pts[0], pts[pts.len() - 1]);
    let (mut c00, mut c01, mut c11, mut x0, mut x1) = (0.0, 0.0, 0.0, 0.0, 0.0);
    for (&p, &t) in pts.iter().zip(u) {
        let s = 1.0 - t;
        let (b0, b1, b2, b3) = (s * s * s, 3.0 * s * s * t, 3.0 * s * t * t, t * t * t);
        let (a1, a2) = (scale(t1, b1), scale(t2, b2));
        c00 += dot(a1, a1);
        c01 += dot(a1, a2);
        c11 += dot(a2, a2);
        let rest = sub(p, add(scale(p0, b0 + b1), scale(p3, b2 + b3)));
        x0 += dot(a1, rest);
        x1 += dot(a2, rest);
    }
    let det = c00 * c11 - c01 * c01;
    let chord = norm(sub(p3, p0));
    let (mut alpha1, mut alpha2) = if det.abs() > 1e-12 {
        ((x0 * c11 - x1 * c01) / det, (c00 * x1 - c01 * x0) / det)
    } else {
        (chord / 3.0, chord / 3.0)
    };
    // A negative or tiny distance makes a loop or a cusp: fall back to the
    // usual third of the chord.
    if alpha1 < 1e-6 * chord || alpha2 < 1e-6 * chord {
        (alpha1, alpha2) = (chord / 3.0, chord / 3.0);
    }
    [
        p0,
        add(p0, scale(t1, alpha1)),
        add(p3, scale(t2, alpha2)),
        p3,
    ]
}

/// The farthest any point is from the curve at its parameter, and where.
fn max_error(pts: &[Xy], curve: &Cubic, u: &[f64]) -> (f64, usize) {
    pts.iter()
        .zip(u)
        .enumerate()
        .map(|(i, (&p, &t))| (norm(sub(point_at(curve, t), p)), i))
        .fold(
            (0.0, pts.len() / 2),
            |best, e| if e.0 > best.0 { e } else { best },
        )
}

/// One Newton step per point towards the parameter nearest it.
fn reparameterize(pts: &[Xy], curve: &Cubic, u: &[f64]) -> Vec<f64> {
    let d1: [Xy; 3] = [0, 1, 2].map(|i| scale(sub(curve[i + 1], curve[i]), 3.0));
    let d2: [Xy; 2] = [0, 1].map(|i| scale(sub(d1[i + 1], d1[i]), 2.0));
    pts.iter()
        .zip(u)
        .map(|(&p, &t)| {
            let s = 1.0 - t;
            let q = sub(point_at(curve, t), p);
            let q1 = add(
                add(scale(d1[0], s * s), scale(d1[1], 2.0 * s * t)),
                scale(d1[2], t * t),
            );
            let q2 = add(scale(d2[0], s), scale(d2[1], t));
            let den = dot(q1, q1) + dot(q, q2);
            if den.abs() < 1e-12 {
                t
            } else {
                (t - dot(q, q1) / den).clamp(0.0, 1.0)
            }
        })
        .collect()
}

/// Each point's distance along the stroke, as a share of the whole.
fn chord_parameters(pts: &[Xy]) -> Vec<f64> {
    let lengths = along(pts);
    let total = lengths
        .last()
        .copied()
        .unwrap_or(0.0)
        .max(f64::MIN_POSITIVE);
    lengths.into_iter().map(|l| l / total).collect()
}

/// Each point's distance from the start, along the stroke.
fn along(pts: &[Xy]) -> Vec<f64> {
    let mut total = 0.0;
    let mut out = vec![0.0];
    for w in pts.windows(2) {
        total += norm(sub(w[1], w[0]));
        out.push(total);
    }
    out
}

/// The direction a piece leaves its start, from the first point a little
/// way along, so one jittery point doesn't set it.
fn end_tangent(pts: &[Xy]) -> Xy {
    let start = pts[0];
    let ahead = pts
        .iter()
        .find(|&&p| norm(sub(p, start)) >= 2.0)
        .copied()
        .unwrap_or(pts[pts.len() - 1]);
    unit(sub(ahead, start))
}

/// The direction back from a piece's end into it.
fn end_tangent_back(pts: &[Xy]) -> Xy {
    let reversed: Vec<Xy> = pts.iter().rev().copied().collect();
    end_tangent(&reversed)
}

fn add(a: Xy, b: Xy) -> Xy {
    (a.0 + b.0, a.1 + b.1)
}
fn sub(a: Xy, b: Xy) -> Xy {
    (a.0 - b.0, a.1 - b.1)
}
fn scale(a: Xy, k: f64) -> Xy {
    (a.0 * k, a.1 * k)
}
fn dot(a: Xy, b: Xy) -> f64 {
    a.0 * b.0 + a.1 * b.1
}
fn norm(a: Xy) -> f64 {
    a.0.hypot(a.1)
}
fn unit(a: Xy) -> Xy {
    let n = norm(a);
    if n > 0.0 {
        scale(a, 1.0 / n)
    } else {
        (1.0, 0.0)
    }
}

/// The file name for `c`: `lower-a` or `upper-a`.
pub fn file_stem(c: char) -> String {
    let case = if c.is_uppercase() { "upper" } else { "lower" };
    format!("{case}-{}", c.to_ascii_lowercase())
}

/// What a person opening the file reads as its title.
pub fn title(c: char) -> String {
    let case = if c.is_uppercase() {
        "Capital"
    } else {
        "Lower-case"
    };
    format!("{case} {c}, strokes in writing order")
}

/// The letter `c` fitted from its recorded pattern.
pub fn fit_letter(c: char) -> Letter {
    Letter {
        strokes: cases::strokes(&c.to_string())
            .iter()
            .map(|s| fit_stroke(s))
            .collect(),
    }
}

#[test]
#[ignore = "one-off: rewrites the letter files an expert may have corrected"]
fn fit_letters_from_patterns() {
    assert!(
        std::env::var_os("FIT_LETTERS").is_some(),
        "set FIT_LETTERS=1 to overwrite tracing/letters/"
    );
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/letters");
    let _ = std::fs::create_dir_all(dir);
    for c in ('a'..='z').chain('A'..='Z') {
        let file = format!("{dir}/{}.svg", file_stem(c));
        let text = svg::write(&fit_letter(c), &title(c));
        if let Err(e) = std::fs::write(&file, text) {
            panic!("can't write {file}: {e}");
        }
    }
}
