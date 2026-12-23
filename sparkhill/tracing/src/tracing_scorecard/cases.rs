//! Made-up tracings: changed copies of each letter, one kind of change per
//! case, from the table in the tracing accuracy plan
//! (`docs/plans/2026-12-tracing-accuracy.md`, "What was checked"). The
//! letter copied is the one the learner is shown (`Shown`).
//!
//! Every tracing is in line units (cap line at y = 0, base line at y = 100,
//! leftmost ink at x = 0), so a unit is a hundredth of the line height.
//! Random changes use fixed seeds, so every run makes the same tracings.

use crate::letters::{Letters, laid_out};
use crate::patterns::patterns_json;
use crate::tracing_check::{Boundary, Path, Point};

/// A tracing in line units: strokes of (x, y) points.
pub type Strokes = Vec<Vec<(f64, f64)>>;

/// Space the app puts between a word's letters, in line units.
const LETTER_GAP: f64 = 15.0;

/// The letters a made-up learner is shown, and so traces.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shown {
    /// The live app's hand-recorded patterns (`patterns.json`), which the
    /// traced letters were fitted from.
    Recorded,
    /// The letters of a set, as the demonstration draws them.
    Drawn(Letters),
}

impl Shown {
    /// `letter`'s strokes, in line units.
    pub fn strokes(self, letter: &str) -> Strokes {
        match self {
            Shown::Recorded => strokes(letter),
            Shown::Drawn(set) => laid_out(set, letter).unwrap_or_default(),
        }
    }
}

/// Every letter with a pattern: a to z, then A to Z.
pub fn letters() -> Vec<String> {
    ('a'..='z')
        .chain('A'..='Z')
        .map(|c| c.to_string())
        .collect()
}

/// The patterns for `expression`, as the check takes them.
pub fn patterns(expression: &str) -> Vec<Path> {
    patterns_json(expression)
        .and_then(|json| serde_json::from_str(&json).ok())
        .unwrap_or_default()
}

/// `letter`'s recorded pattern in line units, split into its strokes.
pub fn strokes(letter: &str) -> Strokes {
    let Some(pattern) = patterns(letter).into_iter().next() else {
        return Vec::new();
    };
    let scale = 100.0 / (pattern.boundary.base_line - pattern.boundary.cap_line);
    let mut out: Strokes = Vec::new();
    for p in &pattern.path {
        let point = (p.x * scale, (p.y - pattern.boundary.cap_line) * scale);
        match out.last_mut() {
            Some(stroke) if p.kind.as_deref() != Some("start") => stroke.push(point),
            _ => out.push(vec![point]),
        }
    }
    let min_x = out
        .iter()
        .flatten()
        .map(|p| p.0)
        .fold(f64::INFINITY, f64::min);
    map(&out, |(x, y)| (x - min_x, y))
}

/// `word`'s recorded letters side by side, `extra` units further apart than
/// the app lays them out.
pub fn word(word: &str, extra: f64) -> Strokes {
    word_of(Shown::Recorded, word, extra)
}

/// As `word`, in the letters `shown`.
pub fn word_of(shown: Shown, word: &str, extra: f64) -> Strokes {
    let mut out: Strokes = Vec::new();
    for c in word.chars() {
        let offset = if out.is_empty() {
            0.0
        } else {
            max_x(&out) + LETTER_GAP + extra
        };
        out.extend(map(&shown.strokes(&c.to_string()), |(x, y)| {
            (x + offset, y)
        }));
    }
    out
}

/// `strokes` as the canvas records them, on a canvas whose guide lines are
/// the line units themselves.
pub fn recording(strokes: &Strokes) -> Path {
    let mut path = Vec::new();
    for stroke in strokes {
        let last = stroke.len().saturating_sub(1);
        for (i, &(x, y)) in stroke.iter().enumerate() {
            let kind = match i {
                0 => Some("start".to_owned()),
                i if i == last => Some("end".to_owned()),
                _ => None,
            };
            path.push(Point { x, y, kind });
        }
    }
    Path {
        boundary: Boundary {
            cap_line: 0.0,
            base_line: 100.0,
        },
        path,
    }
}

/// Every point of `strokes` passed through `f`.
pub fn map(strokes: &Strokes, f: impl Fn((f64, f64)) -> (f64, f64)) -> Strokes {
    strokes
        .iter()
        .map(|s| s.iter().map(|&p| f(p)).collect())
        .collect()
}

/// Moved `dx` units right and `dy` units down.
pub fn moved(strokes: &Strokes, dx: f64, dy: f64) -> Strokes {
    map(strokes, |(x, y)| (x + dx, y + dy))
}

/// Resized by `factor` about the centre of its ink.
pub fn resized(strokes: &Strokes, factor: f64) -> Strokes {
    let points = || strokes.iter().flatten();
    let (min_x, max_x) = (
        points().map(|p| p.0).fold(f64::INFINITY, f64::min),
        points().map(|p| p.0).fold(f64::NEG_INFINITY, f64::max),
    );
    let (min_y, max_y) = (
        points().map(|p| p.1).fold(f64::INFINITY, f64::min),
        points().map(|p| p.1).fold(f64::NEG_INFINITY, f64::max),
    );
    let (cx, cy) = (f64::midpoint(min_x, max_x), f64::midpoint(min_y, max_y));
    map(strokes, |(x, y)| {
        (cx + (x - cx) * factor, cy + (y - cy) * factor)
    })
}

/// Every stroke drawn from its end to its start.
pub fn backwards(strokes: &Strokes) -> Strokes {
    strokes
        .iter()
        .map(|s| s.iter().rev().copied().collect())
        .collect()
}

/// The strokes drawn last first, each the right way round.
pub fn reordered(strokes: &Strokes) -> Strokes {
    strokes.iter().rev().cloned().collect()
}

/// Each stroke drawn there, back, and there again without lifting the pen.
pub fn scrubbed(strokes: &Strokes) -> Strokes {
    strokes
        .iter()
        .map(|s| {
            let mut out = s.clone();
            out.extend(s.iter().rev());
            out.extend(s);
            out
        })
        .collect()
}

/// A tiny extra stroke, a stray tap, 30 units left of the letter.
pub fn with_stray_tap(strokes: &Strokes) -> Strokes {
    let mut out = vec![vec![(-30.0, 50.0), (-29.0, 51.0), (-28.0, 50.0)]];
    out.extend(strokes.iter().cloned());
    out
}

/// The strokes with each dot (a stroke under 10 units long) drawn as a dash
/// `dash` units long, or tapped without moving the pen for 0. The recorded
/// j has its dot twice; it is drawn once.
pub fn with_dots(strokes: &Strokes, dash: f64) -> Strokes {
    let mut strokes = strokes.clone();
    strokes.dedup_by(|b, a| is_dot(a) && is_dot(b));
    strokes
        .iter()
        .map(|s| match s.first() {
            Some(&(x, y)) if is_dot(s) => (0..=4)
                .map(|k| (x + dash * f64::from(k) / 4.0, y))
                .collect(),
            _ => s.clone(),
        })
        .collect()
}

/// Whether `stroke` is a dot: less than 10 units long.
pub fn is_dot(stroke: &[(f64, f64)]) -> bool {
    let long: f64 = stroke
        .windows(2)
        .map(|w| (w[1].0 - w[0].0).hypot(w[1].1 - w[0].1))
        .sum();
    long < 10.0
}

/// The pen lifted half way through the first stroke and put down again
/// where it left off.
pub fn lifted(strokes: &Strokes) -> Strokes {
    let Some((first, rest)) = strokes.split_first() else {
        return Vec::new();
    };
    let half = first.len() / 2;
    let mut out = vec![first[..=half].to_vec(), first[half..].to_vec()];
    out.extend(rest.iter().cloned());
    out
}

/// A slow wobble of `amplitude` units plus about a unit of jitter on every
/// point, from `rng`.
pub fn wobbled(strokes: &Strokes, amplitude: f64, rng: &mut Rng) -> Strokes {
    strokes
        .iter()
        .map(|s| {
            let phase = rng.next() * 6.0;
            s.iter()
                .zip((0u32..).map(f64::from))
                .map(|(&(x, y), i)| {
                    (
                        x + amplitude * (i / 12.0 + phase).sin() + rng.gauss(),
                        y + amplitude * (i / 15.0 + phase).cos() + rng.gauss(),
                    )
                })
                .collect()
        })
        .collect()
}

fn max_x(strokes: &Strokes) -> f64 {
    strokes
        .iter()
        .flatten()
        .map(|p| p.0)
        .fold(f64::NEG_INFINITY, f64::max)
}

/// A small seeded random number generator (a linear congruential one), so
/// the made-up tracings are the same on every run and need no crate.
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Self(seed)
    }

    /// A number from 0 up to 1.
    pub fn next(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        // The top 52 bits as the fraction of a number from 1 up to 2.
        f64::from_bits(0x3FF0_0000_0000_0000 | (self.0 >> 12)) - 1.0
    }

    /// A number from the standard normal distribution (Box-Muller).
    pub fn gauss(&mut self) -> f64 {
        let (a, b) = (self.next(), self.next());
        (-2.0 * (a + 1e-12).ln()).sqrt() * (std::f64::consts::TAU * b).cos()
    }
}
