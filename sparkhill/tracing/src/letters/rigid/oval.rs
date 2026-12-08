//! Arcs of an oval (an ellipse with its axes level and upright), for the
//! round capitals that a circle would squash (O, C, G, Q): the traced
//! letters are about half again as tall as they are wide.

use super::super::{Cubic, Xy};
use super::shapes::{Oval, arc_on};

/// How much more an anchor counts than a traced point in the fit, so the
/// oval passes through the anchors.
const ANCHOR_WEIGHT: f64 = 1000.0;

/// Solves `m x = v` for four unknowns (Gaussian elimination with partial
/// pivoting); `None` when `m` is singular.
fn solve(mut m: [[f64; 4]; 4], mut v: [f64; 4]) -> Option<[f64; 4]> {
    for col in 0..4 {
        let pivot = (col..4).max_by(|&i, &j| m[i][col].abs().total_cmp(&m[j][col].abs()))?;
        if m[pivot][col].abs() < 1e-12 {
            return None;
        }
        m.swap(col, pivot);
        v.swap(col, pivot);
        let (above, below) = m.split_at_mut(col + 1);
        let pivot_row = above[col];
        for (offset, row) in below.iter_mut().enumerate() {
            let f = row[col] / pivot_row[col];
            for (cell, p) in row.iter_mut().zip(pivot_row).skip(col) {
                *cell -= f * p;
            }
            v[col + 1 + offset] -= f * v[col];
        }
    }
    let mut x = [0.0; 4];
    for row in (0..4).rev() {
        let rest: f64 = (row + 1..4).map(|k| m[row][k] * x[k]).sum();
        x[row] = (v[row] - rest) / m[row][row];
    }
    Some(x)
}

/// The oval that best fits `points` and passes (nearly) through `anchors`:
/// least squares on `xx x² + yy y² + x1 x + y1 y = 1`.
pub fn fit(points: &[Xy], anchors: &[Xy]) -> Option<Oval> {
    let mut normal = [[0.0; 4]; 4];
    let mut rhs = [0.0; 4];
    let weighted = points
        .iter()
        .map(|&p| (p, 1.0))
        .chain(anchors.iter().map(|&p| (p, ANCHOR_WEIGHT)));
    for ((px, py), w) in weighted {
        let row = [px * px, py * py, px, py];
        for i in 0..4 {
            for j in 0..4 {
                normal[i][j] += w * row[i] * row[j];
            }
            rhs[i] += w * row[i];
        }
    }
    let [xx, yy, x1, y1] = solve(normal, rhs)?;
    // xx (x - cx)² + yy (y - cy)² = level: an oval when level / xx and
    // level / yy are both positive (xx and yy are negative when the origin
    // is outside it).
    let centre = (-x1 / (2.0 * xx), -y1 / (2.0 * yy));
    let level = 1.0 + xx * centre.0 * centre.0 + yy * centre.1 * centre.1;
    let radii = (level / xx, level / yy);
    (radii.0 > 0.0 && radii.1 > 0.0).then(|| Oval {
        centre,
        radii: (radii.0.sqrt(), radii.1.sqrt()),
    })
}

/// The arc from `a` to `b` of the oval that best fits `points`, running
/// the way they run; `None` when they fit no oval.
pub fn oval_arc(a: Xy, b: Xy, points: &[Xy]) -> Option<Vec<Cubic>> {
    fit(points, &[a, b]).map(|oval| arc_on(oval, a, b, points))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::TAU;

    #[test]
    fn points_on_an_oval_give_it_back() {
        let points: Vec<Xy> = (0..=60)
            .map(|k| {
                let t = TAU * f64::from(k) / 64.0;
                (30.0 + 25.0 * t.cos(), 50.0 + 45.0 * t.sin())
            })
            .collect();
        let oval = fit(&points, &[points[0], points[60]]).unwrap_or_else(|| panic!("no oval"));
        assert!((oval.centre.0 - 30.0).abs() < 1e-6, "{oval:?}");
        assert!((oval.radii.0 - 25.0).abs() < 1e-6, "{oval:?}");
        assert!((oval.radii.1 - 45.0).abs() < 1e-6, "{oval:?}");
    }
}
