//! Path measures for the `curves` check: even resampling, ink centre and
//! spread, and two distances that walk two paths from start to end together.
//! All in line units (`geometry.rs`).

use super::geometry::{Xy, distance};

/// How long a stroke is, along its points.
pub fn length(stroke: &[Xy]) -> f64 {
    stroke.windows(2).map(|w| distance(w[0], w[1])).sum()
}

/// `n` points spread evenly along `stroke` by length, first and last
/// included, so a fast pen and a slow pen give the same points.
pub fn resample(stroke: &[Xy], n: usize) -> Vec<Xy> {
    let (Some(&first), Some(&last)) = (stroke.first(), stroke.last()) else {
        return Vec::new();
    };
    let step = length(stroke) / count(n.saturating_sub(1)).max(1.0);
    if n < 2 || stroke.len() < 2 || step <= 0.0 {
        return vec![first; n];
    }
    let mut out = Vec::with_capacity(n);
    out.push(first);
    // `walked` is the length from the start to `stroke[i - 1]`.
    let (mut i, mut walked) = (1, 0.0);
    for k in 1..n - 1 {
        let target = step * count(k);
        while i < stroke.len() - 1 && walked + distance(stroke[i - 1], stroke[i]) < target {
            walked += distance(stroke[i - 1], stroke[i]);
            i += 1;
        }
        let (from, to) = (stroke[i - 1], stroke[i]);
        let seg = distance(from, to);
        let along = if seg > 0.0 {
            ((target - walked) / seg).clamp(0.0, 1.0)
        } else {
            0.0
        };
        out.push((
            from.0 + (to.0 - from.0) * along,
            from.1 + (to.1 - from.1) * along,
        ));
    }
    out.push(last);
    out
}

/// A count as an `f64`. Counts of points are far below 2^32.
pub fn count(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap_or(u32::MAX))
}

/// The centre of a set of strokes' ink, weighted by length, and how far
/// the ink spreads from it (the root mean square distance).
#[derive(Clone, Copy, Debug)]
pub struct Ink {
    pub centre: Xy,
    pub spread: f64,
    pub length: f64,
}

/// `None` when the strokes have no length, such as a single tap.
pub fn ink(strokes: &[Vec<Xy>]) -> Option<Ink> {
    let segments = || {
        strokes.iter().flat_map(|s| {
            s.windows(2).map(|w| {
                let mid = (f64::midpoint(w[0].0, w[1].0), f64::midpoint(w[0].1, w[1].1));
                (distance(w[0], w[1]), mid)
            })
        })
    };
    let length: f64 = segments().map(|(l, _)| l).sum();
    if length <= 0.0 {
        return None;
    }
    let (sx, sy) = segments().fold((0.0, 0.0), |(x, y), (l, m)| (x + l * m.0, y + l * m.1));
    let centre = (sx / length, sy / length);
    let var: f64 = segments()
        .map(|(l, m)| l * distance(m, centre).powi(2))
        .sum();
    Some(Ink {
        centre,
        spread: (var / length).sqrt(),
        length,
    })
}

/// The Fréchet distance: the shortest leash that lets a person on `a` and a
/// dog on `b` both walk from start to end without going back. A path drawn
/// backwards or out of order needs a leash as long as the path.
pub fn frechet(a: &[Xy], b: &[Xy]) -> f64 {
    walk(a, b, f64::max)
}

/// The average distance between `a` and `b` under dynamic time warping:
/// each point paired with one on the other path, in order, so the total
/// distance is least. Forgives one bad wobble that the leash alone punishes.
pub fn warped_average(a: &[Xy], b: &[Xy]) -> f64 {
    walk(a, b, |best, d| best + d) / count(a.len() + b.len()).max(1.0)
}

/// The best walk from the start of both paths to the end of both, where
/// each step moves along one path or both, scored by `join(best so far,
/// this pair's distance)`. Keeps one row of the table at a time.
fn walk(a: &[Xy], b: &[Xy], join: impl Fn(f64, f64) -> f64) -> f64 {
    if a.is_empty() || b.is_empty() {
        return f64::INFINITY;
    }
    let mut prev = vec![0.0_f64; b.len()];
    let mut cur = vec![0.0_f64; b.len()];
    for (i, &p) in a.iter().enumerate() {
        for (j, &q) in b.iter().enumerate() {
            let d = distance(p, q);
            let best = match (i, j) {
                (0, 0) => None,
                (0, _) => Some(cur[j - 1]),
                (_, 0) => Some(prev[j]),
                _ => Some(prev[j].min(prev[j - 1]).min(cur[j - 1])),
            };
            cur[j] = best.map_or(d, |best| join(best, d));
        }
        std::mem::swap(&mut prev, &mut cur);
    }
    prev[b.len() - 1]
}
