//! Line units and the shapes every check measures in: a recording or a
//! pattern scaled so the cap line is at y = 0 and the base line at y = 100,
//! split into strokes.

use super::Path;

/// Units from the cap line to the base line once normalized.
pub const LINE_HEIGHT: f64 = 100.0;
/// Space between the letters of a word, in normalized units.
pub const LETTER_GAP: f64 = 15.0;

/// A normalized point, (x, y).
pub type Xy = (f64, f64);
/// A normalized path: strokes of points.
pub type Strokes = Vec<Vec<Xy>>;

/// Splits `path` into strokes at each `start` point, scaled and moved so the
/// cap line is at y = 0, the base line at y = 100 and the leftmost point at
/// x = 0. `None` when the guide lines are unusable or there are no points.
pub fn normalize(path: &Path) -> Option<Strokes> {
    let span = path.boundary.base_line - path.boundary.cap_line;
    if !span.is_finite() || span <= 0.0 || path.path.is_empty() {
        return None;
    }
    let scale = LINE_HEIGHT / span;
    let mut strokes: Strokes = Vec::new();
    for p in &path.path {
        if !p.x.is_finite() || !p.y.is_finite() {
            return None;
        }
        let point = (p.x * scale, (p.y - path.boundary.cap_line) * scale);
        match strokes.last_mut() {
            Some(stroke) if p.kind.as_deref() != Some("start") => stroke.push(point),
            _ => strokes.push(vec![point]),
        }
    }
    let min_x = strokes
        .iter()
        .flatten()
        .map(|p| p.0)
        .fold(f64::INFINITY, f64::min);
    for p in strokes.iter_mut().flatten() {
        p.0 -= min_x;
    }
    Some(strokes)
}

/// The letters' patterns side by side, `LETTER_GAP` apart, as one path.
pub fn combine(patterns: &[Path]) -> Option<Strokes> {
    let mut combined: Strokes = Vec::new();
    for pattern in patterns {
        let strokes = normalize(pattern)?;
        let offset = if combined.is_empty() {
            0.0
        } else {
            bounds(&combined).max_x + LETTER_GAP
        };
        combined.extend(
            strokes
                .into_iter()
                .map(|s| s.into_iter().map(|(x, y)| (x + offset, y)).collect()),
        );
    }
    Some(combined)
}

/// The box around a path's ink.
pub struct Bounds {
    pub max_x: f64,
    pub width: f64,
    pub height: f64,
    pub centre_y: f64,
}

pub fn bounds(strokes: &Strokes) -> Bounds {
    let points = || strokes.iter().flatten();
    let min_x = points().map(|p| p.0).fold(f64::INFINITY, f64::min);
    let max_x = points().map(|p| p.0).fold(f64::NEG_INFINITY, f64::max);
    let min_y = points().map(|p| p.1).fold(f64::INFINITY, f64::min);
    let max_y = points().map(|p| p.1).fold(f64::NEG_INFINITY, f64::max);
    Bounds {
        max_x,
        width: max_x - min_x,
        height: max_y - min_y,
        centre_y: f64::midpoint(min_y, max_y),
    }
}

pub fn distance(a: Xy, b: Xy) -> f64 {
    (a.0 - b.0).hypot(a.1 - b.1)
}
