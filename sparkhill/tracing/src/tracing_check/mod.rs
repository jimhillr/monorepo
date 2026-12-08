//! Checks a learner's tracing against the letter patterns it should match.
//!
//! The canvas records the learner's strokes in canvas pixels, together with
//! where its guide lines are. The patterns (`patterns.json`) use their own
//! units. Every check first puts both in the same space (`geometry.rs`).
//!
//! A check returns a [`Verdict`]: not one yes or no, but the reasons a
//! tracing missed and the measures behind them, so a later phase of the
//! tracing accuracy plan (`docs/plans/2026-12-tracing-accuracy.md`) can tell
//! the learner what to change. Each check is its own module behind
//! [`TracingCheck`]; today's is [`points::Points`].

mod curves;
mod geometry;
mod hints;
mod paths;
mod points;
#[cfg(test)]
mod tests;

pub use curves::{Curves, LEASH};
pub use hints::TRY_AGAIN;
pub use points::Points;

use crate::check_mode::CheckMode;
use crate::letters::Letters;
use serde::Deserialize;

/// Where the guide lines are, in the units of the points that go with them.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Boundary {
    pub cap_line: f64,
    pub base_line: f64,
}

/// One point of a path; `kind` is `start` or `end` at a stroke's ends.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
    #[serde(rename = "type", default)]
    pub kind: Option<String>,
}

/// A path with its guide lines: one letter's pattern, or the canvas recording.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Path {
    pub boundary: Boundary,
    pub path: Vec<Point>,
}

/// Why a tracing missed. Strokes count from 1, in the order drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reason {
    /// Too few points to be a tracing.
    TooLittleInk,
    /// No pattern, or guide lines or points that can't be used.
    Unreadable,
    /// More or fewer strokes than the letter has.
    StrokeCount { drawn: usize, want: usize },
    /// A stroke starts or ends where none of the letter's do.
    StrokeEnds,
    /// A stroke is drawn where another of the letter's strokes belongs.
    Order { stroke: usize },
    /// A stroke is drawn from its end to its start.
    Direction { stroke: usize },
    /// The ink is off the letter's shape; `stroke` when one stroke is to blame.
    Shape { stroke: Option<usize> },
    /// Too small or too large for the guide lines.
    Size,
    /// Too high or too low on the guide lines.
    OffTheLines,
}

impl std::fmt::Display for Reason {
    /// The reason in plain words, for the experts' `compare` panel.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let plural = |n: usize| if n == 1 { "" } else { "s" };
        match self {
            Reason::TooLittleInk => write!(f, "too little ink to judge"),
            Reason::Unreadable => write!(f, "the tracing or the letter can't be read"),
            Reason::StrokeCount { drawn, want } => write!(
                f,
                "{drawn} stroke{} drawn, the letter has {want}",
                plural(*drawn)
            ),
            Reason::StrokeEnds => write!(f, "a stroke starts or ends in the wrong place"),
            Reason::Order { stroke } => write!(f, "stroke {stroke} is out of order"),
            Reason::Direction { stroke } => write!(f, "stroke {stroke} is drawn backwards"),
            Reason::Shape { stroke: Some(n) } => write!(f, "stroke {n} is off the shape"),
            Reason::Shape { stroke: None } => write!(f, "the shape is off"),
            Reason::Size => write!(f, "too small or too large"),
            Reason::OffTheLines => write!(f, "too high or too low on the lines"),
        }
    }
}

/// One number a check measured, by name, for the scorecard and for the
/// experts' `compare` panel.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Measure {
    pub name: &'static str,
    pub value: f64,
}

impl Measure {
    #[must_use]
    pub fn new(name: &'static str, value: f64) -> Self {
        Self { name, value }
    }
}

/// What a check found: the reasons a tracing missed (none when it passed)
/// and the measures behind them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Verdict {
    pub reasons: Vec<Reason>,
    pub measures: Vec<Measure>,
}

impl Verdict {
    /// A verdict that missed for `reason` before anything was measured.
    #[must_use]
    pub fn failed(reason: Reason) -> Self {
        Self {
            reasons: vec![reason],
            measures: Vec::new(),
        }
    }

    #[must_use]
    pub fn passed(&self) -> bool {
        self.reasons.is_empty()
    }
}

/// A way of judging a tracing of `expression` (a letter or a word) from the
/// canvas recording. Each check reads the letters from its own source:
/// `points` from `patterns.json`, `curves` from the letter files.
pub trait TracingCheck {
    /// The check's name, as the `tracing-check` mode spells it.
    fn name(&self) -> &'static str;
    fn verdict(&self, expression: &str, recording: &Path) -> Verdict;
}

/// What the practice screen needs from the checks for one tracing.
#[derive(Clone, Debug, PartialEq)]
pub struct Judgement {
    /// Whether the tracing passes, by the check the mode chose.
    pub passed: bool,
    /// Both checks' verdicts, by name, when the mode is `compare`.
    pub compared: Vec<(&'static str, Verdict)>,
    /// What to say after a miss: [`TRY_AGAIN`] with `points`, and with
    /// `curves` and `compare` the line for the `curves` check's reasons
    /// (SPRK-012).
    pub hint: &'static str,
}

/// Judges the canvas recording `recording_json` (from
/// `eelCanvas.stopRecording()`) as a tracing of `expression`, by the check
/// `mode` chooses; the `curves` check judges by the letters of `set`. A
/// recording that doesn't parse fails every check.
#[must_use]
pub fn judge(
    mode: CheckMode,
    set: impl Into<Letters>,
    expression: &str,
    recording_json: &str,
) -> Judgement {
    let set: Letters = set.into();
    let verdict = |check: &dyn TracingCheck| match serde_json::from_str::<Path>(recording_json) {
        Ok(recording) => check.verdict(expression, &recording),
        Err(_) => Verdict::failed(Reason::Unreadable),
    };
    match mode {
        CheckMode::Points => Judgement {
            passed: verdict(&Points).passed(),
            compared: Vec::new(),
            hint: TRY_AGAIN,
        },
        CheckMode::Curves => {
            let curves = verdict(&Curves(set));
            Judgement {
                passed: curves.passed(),
                compared: Vec::new(),
                hint: hints::hint(&curves.reasons),
            }
        }
        CheckMode::Compare => {
            let compared = vec![
                (Points.name(), verdict(&Points)),
                (Curves(set).name(), verdict(&Curves(set))),
            ];
            Judgement {
                passed: compared[0].1.passed(),
                hint: hints::hint(&compared[1].1.reasons),
                compared,
            }
        }
    }
}
