//! A letter's strokes from `sparkhill_tracing` as SVG path data, in line
//! units (cap line at 0, base line at 100). The home page's letter
//! (`pages/home.rs`) and the experts' glyphs (`experts/glyph.rs`) draw
//! with it, so both show the shapes the demonstration teaches.

use sparkhill_tracing::letters::Letter;
use std::fmt::Write as _;

/// One stroke, ready to draw.
#[derive(Debug, Clone, PartialEq)]
pub struct Stroke {
    /// The SVG path data, in line units.
    pub d: String,
    /// Where it starts.
    pub start: (f64, f64),
}

/// `v` to one decimal place, without a trailing `.0`.
pub fn number(v: f64) -> String {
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

#[cfg(test)]
mod tests {
    use super::*;
    use sparkhill_tracing::letters::{LetterSet, letter};

    #[test]
    fn a_stroke_starts_where_its_first_segment_does() {
        let shape = letter(LetterSet::Traced, 'a').unwrap_or_else(|| panic!("no a"));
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
    fn numbers_are_short() {
        assert_eq!(number(12.0), "12");
        assert_eq!(number(12.34), "12.3");
        assert_eq!(number(-0.01), "0");
    }
}
