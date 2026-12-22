//! A kept drawing as an SVG file, for the guardian's export: the cap,
//! mean and base lines and one polyline a stroke, in the canvas's own
//! pixels, fitted to the points with a margin. Built only from numbers,
//! so nothing a learner sent can become markup. Blue Eel draws the same
//! on the expert's page (`../blue_eel/src/experts/learners/drawing.rs`).

use std::fmt::Write as _;

use super::Recording;

/// `recording` as a standalone SVG document.
#[must_use]
pub fn svg(recording: &Recording) -> String {
    let b = recording.boundary;
    let (mut left, mut right) = recording
        .path
        .iter()
        .fold((f64::MAX, f64::MIN), |(lo, hi), p| {
            (lo.min(p.x), hi.max(p.x))
        });
    if left > right {
        (left, right) = (0.0, 100.0);
    }
    let (top, bottom) = recording
        .path
        .iter()
        .map(|p| p.y)
        .chain([b.cap_line, b.beard_line])
        .fold((f64::MAX, f64::MIN), |(lo, hi), y| (lo.min(y), hi.max(y)));
    let margin = (b.base_line - b.cap_line).abs().max(10.0) * 0.2;
    let (x0, y0) = (left - margin, top - margin);
    let w = (right - left + 2.0 * margin).max(1.0);
    let h = (bottom - top + 2.0 * margin).max(1.0);
    let mut out = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="{x0:.1} {y0:.1} {w:.1} {h:.1}">"#
    );
    for y in [b.cap_line, b.mean_line, b.base_line] {
        let _ = write!(
            out,
            r##"<line x1="{x0:.1}" x2="{:.1}" y1="{y:.1}" y2="{y:.1}" stroke="#9ab" stroke-width="1"/>"##,
            x0 + w
        );
    }
    for stroke in strokes(recording) {
        let _ = write!(
            out,
            r##"<polyline points="{stroke}" fill="none" stroke="#123" stroke-width="3" stroke-linecap="round" stroke-linejoin="round"/>"##
        );
    }
    out.push_str("</svg>\n");
    out
}

/// Each stroke's `points`, split where the pen lifts.
fn strokes(recording: &Recording) -> Vec<String> {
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
    strokes
}

#[cfg(test)]
mod tests {
    use super::super::{Boundary, Point};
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
    fn strokes_split_where_the_pen_lifts_and_fit_the_view() {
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
        let svg = svg(&recording);
        assert!(svg.starts_with(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="8.0 -2.0 54.0 114.0">"#
        ));
        assert_eq!(svg.matches("<polyline").count(), 2);
        assert_eq!(svg.matches("<line").count(), 3);
        assert!(svg.contains(r#"points="20.0,40.0 40.0,70.0 40.0,70.0""#));
        assert!(svg.contains(r#"points="50.0,40.0 50.0,70.0""#));
    }
}
