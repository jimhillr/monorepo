//! One letter or word to practise: its demonstration from
//! `sparkhill_tracing` (the same layout the web app's canvas draws), the
//! pen that draws it stroke by stroke at an even speed, and the learner's
//! recording in the form the checks read.

use bevy::math::Vec2;
use serde_json::{Value, json};
use sparkhill_tracing::letters::{Letters, demonstration_json};

/// The strokes of a letter or word, in line units, in the order written.
pub type Strokes = Vec<Vec<Vec2>>;

/// The demonstration of `expression` in `letters`, as strokes in line
/// units. `None` when a letter has no file or the expression is empty.
#[must_use]
pub fn demonstration(letters: Letters, expression: &str) -> Option<Strokes> {
    if expression.is_empty() {
        return None;
    }
    strokes_from_json(&demonstration_json(letters, expression)?)
}

/// The strokes of a demonstration laid out by `sparkhill_tracing`'s
/// `demonstration_json` (the JSON the web page hands the canvas's
/// `drawLetter`), in line units. `None` when it isn't one.
#[must_use]
pub fn strokes_from_json(json: &str) -> Option<Strokes> {
    let json: Value = serde_json::from_str(json).ok()?;
    let mut strokes: Strokes = Vec::new();
    for point in json.get("path")?.as_array()? {
        let p = Vec2::new(
            crate::num::f32_from(point.get("x")?.as_f64()?),
            crate::num::f32_from(point.get("y")?.as_f64()?),
        );
        if point.get("type").and_then(Value::as_str) == Some("start") || strokes.is_empty() {
            strokes.push(Vec::new());
        }
        strokes.last_mut()?.push(p);
    }
    (!strokes.is_empty()).then_some(strokes)
}

/// The rightmost point of any stroke, in line units: the word's width,
/// since the layout starts it at x = 0.
#[must_use]
pub fn width(strokes: &Strokes) -> f32 {
    strokes.iter().flatten().map(|p| p.x).fold(0.0, f32::max)
}

/// The learner's strokes as the canvas records them (`eelCanvas.stopRecording()`):
/// the guide lines and every point, each stroke's first marked `start`
/// and its last `end`. The checks read this.
#[must_use]
pub fn recording_json(strokes: &Strokes) -> String {
    use crate::stage::{BASE_LINE, BEARD_LINE, BOTTOM, CAP_LINE, MEAN_LINE, TOP};
    let mut path: Vec<Value> = Vec::new();
    for stroke in strokes.iter().filter(|s| !s.is_empty()) {
        let last = stroke.len() - 1;
        for (i, p) in stroke.iter().enumerate() {
            let mut point = json!({"x": p.x, "y": p.y});
            if i == 0 {
                point["type"] = json!("start");
            } else if i == last {
                point["type"] = json!("end");
            }
            path.push(point);
        }
    }
    json!({
        "boundary": {
            "top": TOP, "capLine": CAP_LINE, "meanLine": MEAN_LINE,
            "baseLine": BASE_LINE, "beardLine": BEARD_LINE, "bottom": BOTTOM,
        },
        "path": path,
    })
    .to_string()
}

/// The pen that draws the demonstration: how far it has gone, in line
/// units along every stroke in turn.
#[derive(Clone, Debug, PartialEq)]
pub struct Pen {
    travelled: f32,
    length: f32,
}

/// The pen's speed, in line units a second: a letter takes about two
/// seconds, as on the canvas.
pub const PEN_SPEED: f32 = 220.0;

impl Pen {
    /// A pen at the start of `strokes`.
    #[must_use]
    pub fn new(strokes: &Strokes) -> Pen {
        Pen {
            travelled: 0.0,
            length: strokes.iter().map(|s| length(s)).sum(),
        }
    }

    /// Moves the pen on by `seconds` of drawing.
    pub fn advance(&mut self, seconds: f32) {
        self.travelled = (self.travelled + seconds * PEN_SPEED).min(self.length);
    }

    /// Whether the whole demonstration has been drawn.
    #[must_use]
    pub fn finished(&self) -> bool {
        self.travelled >= self.length
    }

    /// The parts of `strokes` the pen has drawn so far, and where its tip is.
    #[must_use]
    pub fn drawn(&self, strokes: &Strokes) -> (Strokes, Option<Vec2>) {
        let mut left = self.travelled;
        let mut out = Strokes::new();
        for stroke in strokes {
            if left <= 0.0 {
                break;
            }
            let (part, rest) = first_part(stroke, left);
            left = rest;
            out.push(part);
        }
        let tip = out.last().and_then(|part| part.last()).copied();
        (out, tip)
    }
}

/// The first `distance` line units of `stroke`, and how much of `distance`
/// is left past its end.
fn first_part(stroke: &[Vec2], distance: f32) -> (Vec<Vec2>, f32) {
    let mut left = distance;
    let mut part = vec![stroke[0]];
    for pair in stroke.windows(2) {
        let step = pair[0].distance(pair[1]);
        if left < step {
            part.push(pair[0].lerp(pair[1], left / step));
            return (part, 0.0);
        }
        left -= step;
        part.push(pair[1]);
    }
    (part, left)
}

fn length(stroke: &[Vec2]) -> f32 {
    stroke.windows(2).map(|p| p[0].distance(p[1])).sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    use sparkhill_tracing::check_mode::CheckMode;
    use sparkhill_tracing::tracing_check::judge;

    #[test]
    fn every_letter_has_a_demonstration_of_its_strokes() {
        for c in ('a'..='z').chain('A'..='Z') {
            let strokes = demonstration(Letters::default(), &c.to_string())
                .unwrap_or_else(|| panic!("{c} has no demonstration"));
            assert!(
                !strokes.is_empty() && strokes.iter().all(|s| s.len() > 1),
                "{c}"
            );
        }
        // Two strokes: i's stem and its dot.
        assert_eq!(
            demonstration(Letters::default(), "i").map(|s| s.len()),
            Some(2)
        );
    }

    #[test]
    fn nothing_and_unknown_letters_have_no_demonstration() {
        assert_eq!(demonstration(Letters::default(), ""), None);
        assert_eq!(demonstration(Letters::default(), "a1"), None);
    }

    #[test]
    fn a_word_is_wider_than_its_first_letter() {
        let a = demonstration(Letters::default(), "a").unwrap_or_default();
        let have = demonstration(Letters::default(), "have").unwrap_or_default();
        assert!(width(&have) > 3.0 * width(&a));
    }

    #[test]
    fn the_demonstration_traced_exactly_passes_the_curves_check() {
        for word in ["b", "o", "fun", "L"] {
            let strokes = demonstration(Letters::default(), word).unwrap_or_default();
            let verdict = judge(
                CheckMode::Curves,
                Letters::default(),
                word,
                &recording_json(&strokes),
            );
            assert!(verdict.passed, "{word}: {:?}", verdict.hint);
        }
    }

    #[test]
    fn the_demonstration_traced_backwards_misses_and_says_why() {
        let mut strokes = demonstration(Letters::default(), "o").unwrap_or_default();
        for s in &mut strokes {
            s.reverse();
        }
        let verdict = judge(
            CheckMode::Curves,
            Letters::default(),
            "o",
            &recording_json(&strokes),
        );
        assert!(!verdict.passed);
        assert_eq!(verdict.hint, "Start at the other end!");
    }

    #[test]
    fn a_recording_marks_each_strokes_ends_and_skips_empty_ones() {
        let json = recording_json(&vec![
            vec![Vec2::ZERO, Vec2::ONE, Vec2::X],
            vec![],
            vec![Vec2::Y, Vec2::ONE],
        ]);
        let value: Value = serde_json::from_str(&json).unwrap_or_default();
        let kinds: Vec<Option<&str>> = value["path"]
            .as_array()
            .map_or_else(Vec::new, |a| a.iter().map(|p| p["type"].as_str()).collect());
        assert_eq!(
            kinds,
            [Some("start"), None, Some("end"), Some("start"), Some("end")]
        );
        assert_eq!(value["boundary"]["baseLine"], 100.0);
    }

    #[test]
    fn the_pen_draws_each_stroke_in_turn_at_an_even_speed() {
        let strokes = vec![
            vec![Vec2::ZERO, Vec2::new(100.0, 0.0)],
            vec![Vec2::new(0.0, 50.0), Vec2::new(100.0, 50.0)],
        ];
        let mut pen = Pen::new(&strokes);
        assert_eq!(pen.drawn(&strokes), (vec![], None));
        pen.advance(150.0 / PEN_SPEED);
        let (drawn, tip) = pen.drawn(&strokes);
        assert_eq!(drawn.len(), 2);
        assert_eq!(drawn[0], strokes[0]);
        assert_eq!(tip, Some(Vec2::new(50.0, 50.0)));
        assert!(!pen.finished());
        pen.advance(10.0);
        assert!(pen.finished());
        assert_eq!(pen.drawn(&strokes).0, strokes);
    }
}
