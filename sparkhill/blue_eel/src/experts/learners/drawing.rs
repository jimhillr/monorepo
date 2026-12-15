//! A learner's drawing as SVG parts: the guide lines and one polyline a
//! stroke, in the canvas's own pixels, fitted to the points with a margin.
//! Built only from numbers, so nothing a learner sent can become markup.

use std::fmt::Write as _;

use super::wire::Recording;

/// What the page draws.
#[derive(Debug, Clone, PartialEq)]
pub struct Drawing {
    /// `min-x min-y width height`.
    pub view_box: String,
    /// The cap, mean and base lines' heights, inside the view.
    pub lines: Vec<f64>,
    /// Each stroke's `points` attribute.
    pub strokes: Vec<String>,
    /// The view's left and right edges, for the lines.
    pub x_from: f64,
    pub x_to: f64,
}

/// The drawing of `recording`.
#[must_use]
pub fn drawing(recording: &Recording) -> Drawing {
    let b = recording.boundary;
    let xs = recording.path.iter().map(|p| p.x);
    let (mut left, mut right) = xs.fold((f64::MAX, f64::MIN), |(lo, hi), x| (lo.min(x), hi.max(x)));
    if left > right {
        (left, right) = (0.0, 100.0);
    }
    let ys = recording
        .path
        .iter()
        .map(|p| p.y)
        .chain([b.cap_line, b.beard_line]);
    let (top, bottom) = ys.fold((f64::MAX, f64::MIN), |(lo, hi), y| (lo.min(y), hi.max(y)));
    let margin = (b.base_line - b.cap_line).abs().max(10.0) * 0.2;
    let (x0, y0) = (left - margin, top - margin);
    let (w, h) = (
        (right - left + 2.0 * margin).max(1.0),
        (bottom - top + 2.0 * margin).max(1.0),
    );
    let mut strokes = Vec::new();
    let mut current = String::new();
    for point in &recording.path {
        if point.kind.as_deref() == Some("start") && !current.is_empty() {
            strokes.push(std::mem::take(&mut current));
        }
        if !current.is_empty() {
            current.push(' ');
        }
        let _ = write!(current, "{:.1},{:.1}", point.x, point.y);
        if point.kind.as_deref() == Some("end") {
            strokes.push(std::mem::take(&mut current));
        }
    }
    if !current.is_empty() {
        strokes.push(current);
    }
    Drawing {
        view_box: format!("{x0:.1} {y0:.1} {w:.1} {h:.1}"),
        lines: vec![b.cap_line, b.mean_line, b.base_line],
        strokes,
        x_from: x0,
        x_to: x0 + w,
    }
}

#[cfg(test)]
mod tests {
    use super::super::wire::{Boundary, Point};
    use super::*;

    fn point(x: f64, y: f64, kind: Option<&str>) -> Point {
        Point {
            x,
            y,
            kind: kind.map(str::to_owned),
            t: None,
        }
    }

    #[test]
    fn strokes_split_where_the_pen_lifts() {
        let recording = Recording {
            boundary: Boundary {
                cap_line: 10.0,
                mean_line: 40.0,
                base_line: 70.0,
                beard_line: 100.0,
                bottom: 120.0,
            },
            path: vec![
                point(20.0, 40.0, Some("start")),
                point(40.0, 70.0, None),
                point(40.0, 70.0, Some("end")),
                point(50.0, 40.0, Some("start")),
                point(50.0, 70.0, None),
            ],
        };
        let d = drawing(&recording);
        assert_eq!(
            d.strokes,
            vec!["20.0,40.0 40.0,70.0 40.0,70.0", "50.0,40.0 50.0,70.0"]
        );
        assert_eq!(d.lines, vec![10.0, 40.0, 70.0]);
        assert_eq!(d.view_box, "8.0 -2.0 54.0 114.0");
    }
}
