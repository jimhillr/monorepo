//! The shapes the screen is drawn from, as triangles: a stroke as a smooth
//! ribbon that tapers at both ends like a pen line, a dot, and a straight
//! bar. Everything here is plain geometry in world units, so it is tested
//! without a window; `shapes.rs` turns it into Bevy meshes.

use bevy::math::Vec2;

/// Triangles: corner positions and, three at a time, the corners of each.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Triangles {
    pub positions: Vec<Vec2>,
    pub indices: Vec<u32>,
}

impl Triangles {
    /// Adds `other`'s triangles to these.
    pub fn extend(&mut self, other: Triangles) {
        let base = u32::try_from(self.positions.len()).unwrap_or(u32::MAX);
        self.positions.extend(other.positions);
        self.indices
            .extend(other.indices.into_iter().map(|i| i + base));
    }

    /// How many triangles there are.
    #[must_use]
    pub fn count(&self) -> usize {
        self.indices.len() / 3
    }
}

/// Corners on each side of a dot or a stroke's round end.
const ROUND: u32 = 16;
/// Points added between each pair of a stroke's points when smoothing it.
const STEPS: usize = 4;
/// Points closer than this, in world units, are treated as one.
const CLOSE: f32 = 0.5;

/// A filled circle.
#[must_use]
pub fn dot(middle: Vec2, radius: f32) -> Triangles {
    let mut positions = vec![middle];
    let mut indices = Vec::new();
    for i in 0..ROUND {
        let angle = std::f32::consts::TAU * f32::from(u16::try_from(i).unwrap_or(0))
            / f32::from(u16::try_from(ROUND).unwrap_or(1));
        positions.push(middle + Vec2::from_angle(angle) * radius);
        indices.extend([0, 1 + i, 1 + (i + 1) % ROUND]);
    }
    Triangles { positions, indices }
}

/// A straight bar `width` thick from `a` to `b`.
#[must_use]
pub fn bar(a: Vec2, b: Vec2, width: f32) -> Triangles {
    let along = (b - a).normalize_or_zero();
    let side = along.perp() * width / 2.0;
    Triangles {
        positions: vec![a + side, a - side, b + side, b - side],
        indices: vec![0, 1, 2, 1, 3, 2],
    }
}

/// A dashed bar from `a` to `b`: dashes `dash` long with `gap` between.
#[must_use]
pub fn dashes(a: Vec2, b: Vec2, width: f32, dash: f32, gap: f32) -> Triangles {
    let mut out = Triangles::default();
    let length = (b - a).length();
    let along = (b - a).normalize_or_zero();
    let mut at = 0.0;
    while at < length && dash > 0.0 {
        let end = (at + dash).min(length);
        out.extend(bar(a + along * at, a + along * end, width));
        at += dash + gap;
    }
    out
}

/// The points of a stroke with near repeats dropped and a Catmull-Rom curve
/// through them, so a few pointer samples draw a smooth line.
#[must_use]
pub fn smooth(points: &[Vec2]) -> Vec<Vec2> {
    let mut kept: Vec<Vec2> = Vec::with_capacity(points.len());
    for &p in points {
        if kept.last().is_none_or(|last| last.distance(p) >= CLOSE) {
            kept.push(p);
        }
    }
    if kept.len() < 3 {
        return kept;
    }
    let at = |i: isize| kept[crate::num::clamp_index(i, kept.len())];
    let mut out = Vec::with_capacity(kept.len() * STEPS);
    let last = isize::try_from(kept.len()).unwrap_or(isize::MAX) - 1;
    for i in 0..last {
        let (p0, p1, p2, p3) = (at(i - 1), at(i), at(i + 1), at(i + 2));
        for s in 0..STEPS {
            let t = crate::num::f32_of(s) / crate::num::f32_of(STEPS);
            let t2 = t * t;
            let t3 = t2 * t;
            out.push(
                0.5 * (2.0 * p1
                    + (p2 - p0) * t
                    + (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * t2
                    + (3.0 * p1 - p0 - 3.0 * p2 + p3) * t3),
            );
        }
    }
    out.push(kept[kept.len() - 1]);
    out
}

/// A pen line through `points`, `width` thick in the middle and tapering
/// to `end` of that at both ends over about two widths, with round ends.
/// A stroke of one point is a dot.
#[must_use]
pub fn ribbon(points: &[Vec2], width: f32, end: f32) -> Triangles {
    let line = smooth(points);
    match line.len() {
        0 => return Triangles::default(),
        1 => return dot(line[0], width * end / 2.0),
        _ => {}
    }
    let mut along = vec![0.0_f32];
    for pair in line.windows(2) {
        along.push(along[along.len() - 1] + pair[0].distance(pair[1]));
    }
    let length = along[along.len() - 1];
    let taper = 2.0 * width;
    let half_width = |d: f32| {
        let nearest_end = d.min(length - d).max(0.0);
        let f = (nearest_end / taper).min(1.0);
        width / 2.0 * (end + (1.0 - end) * f)
    };
    let mut out = Triangles::default();
    for (i, &p) in line.iter().enumerate() {
        let before = line[i.saturating_sub(1)];
        let after = line[(i + 1).min(line.len() - 1)];
        let normal = (after - before).normalize_or_zero().perp();
        let h = half_width(along[i]);
        out.positions.push(p + normal * h);
        out.positions.push(p - normal * h);
    }
    let last = u32::try_from(line.len() - 1).unwrap_or(0);
    for i in 0..last {
        let (l, r) = (2 * i, 2 * i + 1);
        out.indices.extend([l, r, l + 2, r, r + 2, l + 2]);
    }
    out.extend(dot(line[0], half_width(0.0)));
    out.extend(dot(line[line.len() - 1], half_width(length)));
    out
}

/// A rectangle with rounded corners, filled.
#[must_use]
pub fn rounded_rect(middle: Vec2, size: Vec2, radius: f32) -> Triangles {
    let r = radius.min(size.x / 2.0).min(size.y / 2.0);
    let inner = size / 2.0 - Vec2::splat(r);
    let mut out = Triangles::default();
    // The middle cross, then a quarter circle in each corner.
    out.extend(bar(
        middle - Vec2::new(inner.x + r, 0.0),
        middle + Vec2::new(inner.x + r, 0.0),
        2.0 * inner.y,
    ));
    out.extend(bar(
        middle - Vec2::new(0.0, inner.y + r),
        middle + Vec2::new(0.0, inner.y + r),
        2.0 * inner.x,
    ));
    for corner in [
        Vec2::new(inner.x, inner.y),
        Vec2::new(-inner.x, inner.y),
        Vec2::new(-inner.x, -inner.y),
        Vec2::new(inner.x, -inner.y),
    ] {
        out.extend(dot(middle + corner, r));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn valid(t: &Triangles) {
        assert_eq!(t.indices.len() % 3, 0);
        let n = t.positions.len();
        assert!(
            t.indices.iter().all(|&i| (i as usize) < n),
            "an index past {n}"
        );
        assert!(t.positions.iter().all(|p| p.is_finite()));
    }

    #[test]
    fn a_dot_is_a_fan_of_triangles_at_its_radius() {
        let d = dot(Vec2::new(3.0, 4.0), 2.0);
        valid(&d);
        assert_eq!(d.count(), ROUND as usize);
        assert!(
            d.positions[1..]
                .iter()
                .all(|p| (p.distance(Vec2::new(3.0, 4.0)) - 2.0).abs() < 1e-4)
        );
    }

    #[test]
    fn a_ribbon_tapers_to_its_ends_and_is_full_width_in_the_middle() {
        let points: Vec<Vec2> = (0..=50_u16)
            .map(|i| Vec2::new(f32::from(i) * 4.0, 0.0))
            .collect();
        let r = ribbon(&points, 10.0, 0.4);
        valid(&r);
        let widths: Vec<f32> = r
            .positions
            .chunks(2)
            .map(|pair| pair[0].distance(pair[1]))
            .collect();
        let middle = widths[widths.len() / 4];
        assert!((middle - 10.0).abs() < 0.01, "middle {middle}");
        assert!((widths[0] - 4.0).abs() < 0.01, "start {}", widths[0]);
    }

    #[test]
    fn a_ribbon_of_one_point_is_a_dot_and_of_none_is_nothing() {
        assert_eq!(ribbon(&[], 10.0, 0.4), Triangles::default());
        let one = ribbon(&[Vec2::ONE, Vec2::ONE + 0.1], 10.0, 0.5);
        assert_eq!(one, dot(Vec2::ONE, 2.5));
    }

    #[test]
    fn smoothing_passes_through_every_kept_point() {
        let points = [
            Vec2::ZERO,
            Vec2::new(10.0, 0.0),
            Vec2::new(10.0, 10.0),
            Vec2::new(0.0, 10.0),
        ];
        let line = smooth(&points);
        for p in points {
            assert!(
                line.iter().any(|q| q.distance(p) < 1e-4),
                "{p} is off the curve"
            );
        }
        assert_eq!(line.len(), (points.len() - 1) * STEPS + 1);
    }

    #[test]
    fn dashes_leave_gaps() {
        let d = dashes(Vec2::ZERO, Vec2::new(100.0, 0.0), 2.0, 10.0, 10.0);
        valid(&d);
        assert_eq!(d.count(), 5 * 2);
    }

    #[test]
    fn a_rounded_rectangle_stays_inside_its_box() {
        let r = rounded_rect(Vec2::ZERO, Vec2::new(200.0, 50.0), 8.0);
        valid(&r);
        assert!(
            r.positions
                .iter()
                .all(|p| p.x.abs() <= 100.0 + 1e-3 && p.y.abs() <= 25.0 + 1e-3)
        );
    }

    #[test]
    fn extending_shifts_the_other_shapes_indices() {
        let mut t = dot(Vec2::ZERO, 1.0);
        let before = u32::try_from(t.positions.len()).unwrap_or(0);
        t.extend(bar(Vec2::ZERO, Vec2::X, 1.0));
        valid(&t);
        assert_eq!(
            t.indices[t.indices.len() - 6..],
            [0, 1, 2, 1, 3, 2].map(|i| i + before)
        );
    }
}
