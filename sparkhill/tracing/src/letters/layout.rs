//! The demonstration's path: the letters of a letter or word laid out side
//! by side in line units, with points evenly spaced along every stroke so
//! the pen moves at an even speed. This is the one copy of the word layout;
//! the canvas (`canvas_js.rs`) only fits it to its guide lines.

use super::{Letters, Xy, letter};
use serde_json::{Value, json};

/// Space between the letters of a word, in line units. The `points` check
/// lays a word out with the same gap (`tracing_check/geometry.rs`).
pub const LETTER_GAP: f64 = 15.0;
/// Distance between the demonstration's points, in line units.
const STEP: f64 = 2.0;

/// The demonstration of `expression`, in the letters of `set`, as the JSON
/// `eelCanvas.drawLetter` takes: the guide lines in line units and every
/// point, with each stroke's `start` and `end`. `None` when a letter has no
/// file.
#[must_use]
pub fn demonstration_json(set: impl Into<Letters>, expression: &str) -> Option<String> {
    let strokes = laid_out(set, expression)?;
    let mut path: Vec<Value> = Vec::new();
    for stroke in strokes {
        let last = stroke.len().saturating_sub(1);
        for (i, (x, y)) in stroke.into_iter().enumerate() {
            let (x, y) = (tenths(x), tenths(y));
            path.push(match i {
                0 => json!({"x": x, "y": y, "type": "start"}),
                i if i == last => json!({"x": x, "y": y, "type": "end"}),
                _ => json!({"x": x, "y": y}),
            });
        }
    }
    let boundary = json!({
        "top": -10, "capLine": 0, "meanLine": 50, "baseLine": 100,
        "beardLine": 150, "bottom": 160,
    });
    Some(json!({"boundary": boundary, "path": path}).to_string())
}

/// The strokes of `expression`'s letters in `set`, each letter's leftmost
/// ink `LETTER_GAP` right of the last letter's rightmost, the first at
/// x = 0.
pub fn laid_out(set: impl Into<Letters>, expression: &str) -> Option<Vec<Vec<Xy>>> {
    let set: Letters = set.into();
    let mut out: Vec<Vec<Xy>> = Vec::new();
    for c in expression.chars() {
        let strokes: Vec<Vec<Xy>> = letter(set, c)?.points().iter().map(|s| even(s)).collect();
        let min_x = min_x(&strokes);
        let offset = if out.is_empty() {
            0.0
        } else {
            max_x(&out) + LETTER_GAP
        };
        out.extend(strokes.into_iter().map(|s| {
            s.into_iter()
                .map(|(x, y)| (x - min_x + offset, y))
                .collect()
        }));
    }
    (!out.is_empty()).then_some(out)
}

/// Points along `stroke` about `STEP` apart, first and last kept. A stroke
/// with no length (a dot) keeps its two ends.
fn even(stroke: &[Xy]) -> Vec<Xy> {
    let (Some(&first), Some(&last)) = (stroke.first(), stroke.last()) else {
        return Vec::new();
    };
    let mut out = vec![first];
    // How far along the stroke the last point kept is behind `from`.
    let mut since = 0.0;
    for w in stroke.windows(2) {
        let (from, to) = (w[0], w[1]);
        let seg = (to.0 - from.0).hypot(to.1 - from.1);
        // A point that falls on the end of a segment is kept there, so a
        // stroke that turns back on itself (b's stem) loses no step.
        let mut at = STEP - since;
        while at <= seg {
            let t = at / seg;
            out.push((from.0 + (to.0 - from.0) * t, from.1 + (to.1 - from.1) * t));
            at += STEP;
        }
        since = seg - (at - STEP);
    }
    out.push(last);
    out
}

fn min_x(strokes: &[Vec<Xy>]) -> f64 {
    strokes
        .iter()
        .flatten()
        .map(|p| p.0)
        .fold(f64::INFINITY, f64::min)
}

fn max_x(strokes: &[Vec<Xy>]) -> f64 {
    strokes
        .iter()
        .flatten()
        .map(|p| p.0)
        .fold(f64::NEG_INFINITY, f64::max)
}

/// `v` rounded to a tenth of a unit, to keep the JSON short.
fn tenths(v: f64) -> f64 {
    (v * 10.0).round() / 10.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::letters::LetterSet;

    fn distance(a: Xy, b: Xy) -> f64 {
        (a.0 - b.0).hypot(a.1 - b.1)
    }

    #[test]
    fn points_are_evenly_spaced_so_the_pen_moves_evenly() {
        for (set, c) in LetterSet::ALL
            .into_iter()
            .flat_map(|s| ['b', 'm', 'G', 'Q'].map(|c| (s, c)))
        {
            for stroke in laid_out(set, &c.to_string()).unwrap_or_default() {
                let gaps: Vec<f64> = stroke.windows(2).map(|w| distance(w[0], w[1])).collect();
                // Each point is one step along the stroke from the last, so
                // no gap is longer; a gap across a corner is shorter, as a
                // chord, but they average close to a step.
                assert!(gaps.iter().all(|g| *g <= STEP + 1e-9), "{c}: {gaps:?}");
                let inner = &gaps[..gaps.len().saturating_sub(1)];
                let count = f64::from(u32::try_from(inner.len().max(1)).unwrap_or(u32::MAX));
                let mean = inner.iter().sum::<f64>() / count;
                assert!(inner.is_empty() || mean > 1.9, "{c}: mean gap {mean}");
            }
        }
    }

    #[test]
    fn a_word_puts_its_letters_side_by_side_with_the_gap() {
        let h = laid_out(LetterSet::Traced, "h").unwrap_or_default();
        let hi = laid_out(LetterSet::Traced, "hi").unwrap_or_default();
        let i_left = min_x(&hi[h.len()..]);
        assert!((i_left - (max_x(&h) + LETTER_GAP)).abs() < 1e-9);
        assert!(min_x(&hi).abs() < 1e-9);
    }

    #[test]
    fn a_dot_keeps_its_start_and_end() {
        let i = laid_out(LetterSet::Traced, "i").unwrap_or_default();
        assert!(i.iter().all(|s| s.len() >= 2));
    }

    #[test]
    fn the_json_marks_every_stroke_and_has_the_guide_lines() {
        let json = demonstration_json(LetterSet::Traced, "t").unwrap_or_default();
        let v: Value = serde_json::from_str(&json).unwrap_or_default();
        assert_eq!(v["boundary"]["capLine"], 0);
        assert_eq!(v["boundary"]["baseLine"], 100);
        let kinds: Vec<&str> = v["path"].as_array().map_or_else(Vec::new, |p| {
            p.iter().filter_map(|q| q["type"].as_str()).collect()
        });
        assert_eq!(kinds, ["start", "end", "start", "end"]);
        assert_eq!(demonstration_json(LetterSet::Traced, "é"), None);
        assert_eq!(demonstration_json(LetterSet::Traced, ""), None);
    }

    #[test]
    fn the_set_picks_the_shapes() {
        assert_ne!(
            demonstration_json(LetterSet::Traced, "o"),
            demonstration_json(LetterSet::Rigid, "o")
        );
    }
}
