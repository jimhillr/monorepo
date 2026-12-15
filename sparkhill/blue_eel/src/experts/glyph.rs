//! One letter drawn as SVG from its strokes in `sparkhill_tracing`: the
//! guide lines, each stroke in writing order and, when asked, the stroke
//! numbers, a dot where each starts and an arrow where it ends, as the
//! contact sheets show them. With `animate`, the stylesheet draws the
//! strokes one after another, the order and direction Blue Eel's
//! demonstration plays (`.glyph-play` in `assets/manage.css`).

use dioxus::prelude::*;
use sparkhill_tracing::letters::{Letter, Letters, letter};
use std::fmt::Write as _;

/// The guide lines in line units: cap, mean (dashed), base and beard
/// (dotted), as Blue Eel and the contact sheets draw them.
const GUIDES: [(f64, &str); 4] = [
    (0.0, "glyph-guide"),
    (50.0, "glyph-guide glyph-guide-mean"),
    (100.0, "glyph-guide"),
    (150.0, "glyph-guide glyph-guide-beard"),
];

/// Room around the ink, in line units.
const MARGIN: f64 = 14.0;

/// The strokes the stylesheet staggers; later ones start with the last.
pub const STAGGERED: usize = 6;

/// One stroke, ready to draw.
#[derive(Debug, Clone, PartialEq)]
pub struct Stroke {
    /// The SVG path data, in line units.
    pub d: String,
    /// Where it starts.
    pub start: (f64, f64),
}

/// `v` to one decimal place, without a trailing `.0`.
fn number(v: f64) -> String {
    let rounded = (v * 10.0).round() / 10.0;
    let text = format!("{rounded:.1}");
    let text = text.strip_suffix(".0").unwrap_or(&text).to_string();
    if text == "-0" { "0".into() } else { text }
}

/// Each stroke of `letter` as path data, in writing order.
#[must_use]
pub fn strokes(letter: &Letter) -> Vec<Stroke> {
    letter
        .strokes
        .iter()
        .filter_map(|segments| {
            let start = segments.first()?[0];
            let mut d = format!("M {} {}", number(start.0), number(start.1));
            for seg in segments {
                d.push_str(" C");
                for p in &seg[1..] {
                    let _ = write!(d, " {} {}", number(p.0), number(p.1));
                }
            }
            Some(Stroke { d, start })
        })
        .collect()
}

/// The area that holds `letter` and its guide lines, in line units: from
/// the cap line to the beard line, as wide as its ink.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Frame {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

impl Frame {
    /// The frame around `letter`.
    #[must_use]
    pub fn of(letter: &Letter) -> Frame {
        let xs = letter
            .strokes
            .iter()
            .flatten()
            .flat_map(|seg| seg.iter().map(|p| p.0));
        let (min, max) = xs.fold((0.0_f64, 40.0_f64), |(lo, hi), x| (lo.min(x), hi.max(x)));
        Frame {
            x: min - MARGIN,
            y: -MARGIN,
            width: max - min + 2.0 * MARGIN,
            height: 150.0 + 2.0 * MARGIN,
        }
    }

    /// As an SVG `viewBox`.
    #[must_use]
    pub fn view_box(self) -> String {
        format!(
            "{} {} {} {}",
            number(self.x),
            number(self.y),
            number(self.width),
            number(self.height)
        )
    }
}

/// The class that times stroke `n` (from 0) in the animation.
#[must_use]
pub fn stroke_class(n: usize) -> String {
    format!("glyph-stroke glyph-stroke-{}", n.min(STAGGERED - 1) + 1)
}

/// The letter `c` of `letters`, or a note when the set has no file for it.
#[component]
pub fn Glyph(
    letters: Letters,
    c: char,
    /// Numbers, start dots and end arrows, as on the contact sheets.
    #[props(default)]
    marked: bool,
    /// Draw the strokes one after another.
    #[props(default)]
    animate: bool,
    /// What a screen reader says.
    label: String,
) -> Element {
    let Some(shape) = letter(letters, c) else {
        return rsx! { span { class: "glyph-missing", "No {c} in {letters.version()}" } };
    };
    let strokes = strokes(shape);
    let class = if animate { "glyph glyph-play" } else { "glyph" };
    let frame = Frame::of(shape);
    let (left, right) = (number(frame.x), number(frame.x + frame.width));
    let end = if marked { "url(#glyph-end)" } else { "none" };
    rsx! {
        svg {
            class,
            view_box: frame.view_box(),
            role: "img",
            "aria-label": "{label}",
            if marked {
                defs {
                    marker {
                        id: "glyph-end",
                        view_box: "0 0 10 10",
                        "refX": "5",
                        "refY": "5",
                        "markerWidth": "3",
                        "markerHeight": "3",
                        orient: "auto-start-reverse",
                        path { class: "glyph-arrow", d: "M 0 0 L 10 5 L 0 10 z" }
                    }
                }
            }
            for (y, guide) in GUIDES {
                line { class: guide, x1: "{left}", x2: "{right}", y1: "{y}", y2: "{y}" }
            }
            for (n, stroke) in strokes.iter().enumerate() {
                path {
                    class: stroke_class(n),
                    d: "{stroke.d}",
                    "pathLength": "1",
                    "marker-end": end,
                }
            }
            if marked {
                for (n, stroke) in strokes.iter().enumerate() {
                    circle { class: "glyph-start", cx: "{number(stroke.start.0)}", cy: "{number(stroke.start.1)}", r: "4" }
                    text {
                        class: "glyph-number",
                        x: "{number(stroke.start.0 + 6.0)}",
                        y: "{number(stroke.start.1 - 6.0)}",
                        "{n + 1}"
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sparkhill_tracing::letters::LetterSet;

    fn a(set: LetterSet) -> &'static Letter {
        letter(set, 'a').unwrap_or_else(|| panic!("no a in {set:?}"))
    }

    #[test]
    fn every_letter_of_every_version_draws() {
        for set in LetterSet::ALL {
            for c in ('a'..='z').chain('A'..='Z') {
                for letters in [Letters::of(set), Letters::aligned(set)] {
                    let shape = letter(letters, c).unwrap_or_else(|| panic!("{c} {set:?}"));
                    let drawn = strokes(shape);
                    assert_eq!(drawn.len(), shape.strokes.len(), "{c} {set:?}");
                    assert!(drawn.iter().all(|s| s.d.starts_with("M ")), "{c}");
                }
            }
        }
    }

    #[test]
    fn a_stroke_starts_where_its_first_segment_does() {
        let shape = a(LetterSet::Traced);
        let first = &strokes(shape)[0];
        let start = shape.strokes[0][0][0];
        assert_eq!(first.start, start);
        assert!(
            first
                .d
                .starts_with(&format!("M {} {}", number(start.0), number(start.1)))
        );
        assert_eq!(
            first.d.matches(" C").count(),
            shape.strokes[0].len(),
            "one C per segment"
        );
    }

    #[test]
    fn the_view_box_holds_the_ink_and_the_guide_lines() {
        let shape = a(LetterSet::Ideal);
        let Frame {
            x,
            y,
            width: w,
            height: h,
        } = Frame::of(shape);
        assert!(y < 0.0 && y + h > 150.0, "cap to beard line");
        for p in shape.strokes.iter().flatten().flatten() {
            assert!(p.0 >= x && p.0 <= x + w, "{p:?} inside {x} {w}");
        }
    }

    #[test]
    fn later_strokes_share_the_last_timing_class() {
        assert_eq!(stroke_class(0), "glyph-stroke glyph-stroke-1");
        assert_eq!(stroke_class(STAGGERED - 1), "glyph-stroke glyph-stroke-6");
        assert_eq!(stroke_class(20), "glyph-stroke glyph-stroke-6");
    }

    #[test]
    fn numbers_are_short() {
        assert_eq!(number(12.0), "12");
        assert_eq!(number(12.34), "12.3");
        assert_eq!(number(-0.01), "0");
    }
}
