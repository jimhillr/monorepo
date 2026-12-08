//! The rigid pieces of a stroke as cubic segments: an exact line, an arc of
//! a perfect circle fitted to the traced points it replaces, and a smooth
//! curve fitted the same way. Every piece starts and ends exactly on its
//! two anchors, so pieces join and a stroke keeps its start and end.

use super::super::{Cubic, Xy};
use std::f64::consts::{FRAC_PI_2, PI, TAU};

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

/// `a` scaled to length 1, or (1, 0) for a zero vector.
pub fn unit(a: Xy) -> Xy {
    let n = norm(a);
    if n > 1e-9 {
        scale(a, 1.0 / n)
    } else {
        (1.0, 0.0)
    }
}

/// The straight line from `a` to `b`.
pub fn line(a: Xy, b: Xy) -> Cubic {
    let d = sub(b, a);
    [
        a,
        add(a, scale(d, 1.0 / 3.0)),
        add(a, scale(d, 2.0 / 3.0)),
        b,
    ]
}

/// A circle: centre and radius.
#[derive(Clone, Copy, Debug)]
pub struct Circle {
    pub centre: Xy,
    pub radius: f64,
}

/// Squared distance of `points` from the circle through `a` centred on `c`.
fn misfit(points: &[Xy], a: Xy, c: Xy) -> f64 {
    let r = norm(sub(a, c));
    points.iter().map(|&p| (norm(sub(p, c)) - r).powi(2)).sum()
}

/// The circle through `a` and `b` that best fits `points` (least squares
/// on the distance from the circle). Its centre is on the perpendicular
/// bisector of `a` and `b`, searched in steps then narrowed.
pub fn circle_through(a: Xy, b: Xy, points: &[Xy]) -> Circle {
    let mid = scale(add(a, b), 0.5);
    let along = unit(sub(b, a));
    let normal = (-along.1, along.0);
    let at = |s: f64| add(mid, scale(normal, s));
    let cost = |s: f64| misfit(points, a, at(s));
    // A step in tenths of a unit over 400 units either side.
    let mut best = (f64::INFINITY, 0.0);
    for k in -4000..=4000 {
        let s = f64::from(k) / 10.0;
        let e = cost(s);
        if e < best.0 {
            best = (e, s);
        }
    }
    // Golden-section search within a step either side.
    let (mut lo, mut hi) = (best.1 - 0.1, best.1 + 0.1);
    let golden = (5.0_f64.sqrt() - 1.0) / 2.0;
    for _ in 0..60 {
        let (x1, x2) = (hi - golden * (hi - lo), lo + golden * (hi - lo));
        if cost(x1) < cost(x2) {
            hi = x2;
        } else {
            lo = x1;
        }
    }
    let centre = at(f64::midpoint(lo, hi));
    Circle {
        centre,
        radius: norm(sub(a, centre)),
    }
}

/// Anchors closer than this, in line units, close a loop (an o): the
/// circle is fitted through the first alone, as through two points so
/// close the fit would swing on how they happen to lie.
const LOOP: f64 = 8.0;

/// The circle through `a` that best fits `points`: from the centre of
/// their spread, steps that shrink until they stop helping.
pub fn circle_around(a: Xy, points: &[Xy]) -> Circle {
    let count = f64::from(u32::try_from(points.len().max(1)).unwrap_or(u32::MAX));
    let mean = scale(
        points.iter().fold((0.0, 0.0), |s, &p| add(s, p)),
        1.0 / count,
    );
    let cost = |c: Xy| misfit(points, a, c);
    let mut centre = mean;
    let mut step = 8.0;
    while step > 1e-4 {
        let better = [(step, 0.0), (-step, 0.0), (0.0, step), (0.0, -step)]
            .into_iter()
            .map(|d| add(centre, d))
            .find(|&c| cost(c) < cost(centre));
        match better {
            Some(c) => centre = c,
            None => step /= 2.0,
        }
    }
    Circle {
        centre,
        radius: norm(sub(a, centre)),
    }
}

fn angle(c: Xy, p: Xy) -> f64 {
    (p.1 - c.1).atan2(p.0 - c.0)
}

/// `a` brought into -PI..PI.
fn wrapped(a: f64) -> f64 {
    let mut a = a % TAU;
    if a > PI {
        a -= TAU;
    } else if a < -PI {
        a += TAU;
    }
    a
}

/// How far, in radians and which way, `points` turn about `c`.
fn turned(c: Xy, points: &[Xy]) -> f64 {
    points
        .windows(2)
        .map(|w| wrapped(angle(c, w[1]) - angle(c, w[0])))
        .sum()
}

/// The arc from `a` to `b` of the circle that best fits `points` (the
/// traced points from `a` to `b`), running the way they run. A loop's
/// circle passes through `a`, and its last segment ends on `b` a little
/// off it.
pub fn arc(a: Xy, b: Xy, points: &[Xy]) -> Vec<Cubic> {
    let circle = if norm(sub(b, a)) < LOOP {
        circle_around(a, points)
    } else {
        circle_through(a, b, points)
    };
    arc_on(
        Oval {
            centre: circle.centre,
            radii: (circle.radius, circle.radius),
        },
        a,
        b,
        points,
    )
}

/// An ellipse with its axes level and upright: a circle when its radii are
/// equal.
#[derive(Clone, Copy, Debug)]
pub struct Oval {
    pub centre: Xy,
    pub radii: Xy,
}

/// The arc of `oval` from `a` to `b` (both on it, or nearly), running the
/// way `points` turn about its centre: a cubic segment per quarter turn,
/// the first starting on `a` and the last ending on `b`.
pub fn arc_on(oval: Oval, a: Xy, b: Xy, points: &[Xy]) -> Vec<Cubic> {
    let (centre, (rx, ry)) = (oval.centre, oval.radii);
    // On the unit circle the oval is stretched from.
    let to_unit = |p: Xy| ((p.0 - centre.0) / rx, (p.1 - centre.1) / ry);
    let from_unit = |p: Xy| (centre.0 + rx * p.0, centre.1 + ry * p.1);
    let unit_points: Vec<Xy> = points.iter().map(|&p| to_unit(p)).collect();
    let (from, to) = (angle((0.0, 0.0), to_unit(a)), angle((0.0, 0.0), to_unit(b)));
    let traced = turned((0.0, 0.0), &unit_points);
    // The sweep from `a` to `b` closest to the turn the points make: the
    // same way round, and once round a loop such as an o.
    let base = wrapped(to - from);
    let sweep = [base - TAU, base, base + TAU]
        .into_iter()
        .min_by(|x, y| (x - traced).abs().total_cmp(&(y - traced).abs()))
        .unwrap_or(base);
    let pieces = (sweep.abs() / FRAC_PI_2).ceil().max(1.0);
    let step = sweep / pieces;
    // The usual handle length for a cubic that follows a circular arc; a
    // cubic stretched with the circle follows the oval.
    let handle = 4.0 / 3.0 * (step / 4.0).tan();
    let on = |t: f64| (t.cos(), t.sin());
    let tangent = |t: f64| (-t.sin(), t.cos());
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a whole number of quarter turns, at least 1"
    )]
    let count = pieces as usize;
    let mut out: Vec<Cubic> = Vec::new();
    let mut t = from;
    for i in 0..count {
        let next = t + step;
        let (p0, p3) = (on(t), on(next));
        let segment = [
            p0,
            add(p0, scale(tangent(t), handle)),
            sub(p3, scale(tangent(next), handle)),
            p3,
        ]
        .map(from_unit);
        let start = if i == 0 { a } else { segment[0] };
        let end = if i + 1 == count { b } else { segment[3] };
        out.push([start, segment[1], segment[2], end]);
        t = next;
    }
    out
}

/// The direction an arc or line leaves its start (`at_start`) or arrives at
/// its end.
pub fn end_direction(segments: &[Cubic], at_start: bool) -> Xy {
    let pick = |s: &Cubic| {
        if at_start {
            let d = sub(s[1], s[0]);
            if norm(d) > 1e-9 { d } else { sub(s[3], s[0]) }
        } else {
            let d = sub(s[3], s[2]);
            if norm(d) > 1e-9 { d } else { sub(s[3], s[0]) }
        }
    };
    let seg = if at_start {
        segments.first()
    } else {
        segments.last()
    };
    seg.map_or((1.0, 0.0), |s| unit(pick(s)))
}

/// A smooth curve from `a` to `b`, leaving along `out_dir` and arriving
/// along `in_dir`, fitted to `points` (least squares on the handle
/// lengths, chord-length parameters).
pub fn smooth(a: Xy, b: Xy, out_dir: Xy, in_dir: Xy, points: &[Xy]) -> Cubic {
    let chord = norm(sub(b, a));
    let fallback = [
        a,
        add(a, scale(out_dir, chord / 3.0)),
        sub(b, scale(in_dir, chord / 3.0)),
        b,
    ];
    let mut lengths = vec![0.0];
    for w in points.windows(2) {
        let last = lengths.last().copied().unwrap_or(0.0);
        lengths.push(last + norm(sub(w[1], w[0])));
    }
    let total = lengths.last().copied().unwrap_or(0.0);
    if total <= 1e-9 || points.len() < 3 {
        return fallback;
    }
    // Normal equations for the two handle lengths.
    let (mut c11, mut c12, mut c22, mut x1, mut x2) = (0.0, 0.0, 0.0, 0.0, 0.0);
    for (&p, l) in points.iter().zip(&lengths) {
        let at = l / total;
        let left = 1.0 - at;
        // The Bernstein weights of the four points.
        let w = [
            left * left * left,
            3.0 * left * left * at,
            3.0 * left * at * at,
            at * at * at,
        ];
        let out_term = scale(out_dir, w[1]);
        let in_term = scale(in_dir, -w[2]);
        let rest = sub(p, add(scale(a, w[0] + w[1]), scale(b, w[2] + w[3])));
        c11 += dot(out_term, out_term);
        c12 += dot(out_term, in_term);
        c22 += dot(in_term, in_term);
        x1 += dot(out_term, rest);
        x2 += dot(in_term, rest);
    }
    let det = c11 * c22 - c12 * c12;
    if det.abs() < 1e-12 {
        return fallback;
    }
    let alpha = (x1 * c22 - x2 * c12) / det;
    let beta = (c11 * x2 - c12 * x1) / det;
    if alpha <= chord * 0.05 || beta <= chord * 0.05 {
        return fallback;
    }
    [
        a,
        add(a, scale(out_dir, alpha)),
        sub(b, scale(in_dir, beta)),
        b,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_half_circle_of_points_gives_its_circle() {
        let points: Vec<Xy> = (0..=40)
            .map(|k| {
                let t = PI * f64::from(k) / 40.0;
                (50.0 + 20.0 * t.cos(), 50.0 - 20.0 * t.sin())
            })
            .collect();
        let c = circle_through(points[0], points[40], &points);
        assert!((c.radius - 20.0).abs() < 0.01, "{c:?}");
        let segments = arc(points[0], points[40], &points);
        assert_eq!(segments.len(), 2);
        assert_eq!(segments[0][0], points[0]);
        assert_eq!(segments[1][3], points[40]);
        // Over the top (y smaller), as the points went.
        assert!(segments[0][3].1 < 40.0, "{segments:?}");
    }

    #[test]
    fn a_nearly_closed_loop_goes_all_the_way_round() {
        let points: Vec<Xy> = (0..=100)
            .map(|k| {
                let t = -0.1 - 6.1 * f64::from(k) / 100.0;
                (20.0 * t.cos(), 20.0 * t.sin())
            })
            .collect();
        let segments = arc(points[0], points[100], &points);
        assert_eq!(segments.len(), 4);
    }

    #[test]
    fn a_line_is_straight() {
        let l = line((0.0, 0.0), (3.0, 6.0));
        assert_eq!(l[1], (1.0, 2.0));
        assert_eq!(l[2], (2.0, 4.0));
    }
}
