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

// The curves check is scored, not yet used by the app: the tracing-check
// mode (phase 6 of the plan) wires it in, so until then it adds nothing to
// the download.
#[cfg(test)]
mod curves;
mod geometry;
#[cfg(test)]
mod paths;
mod points;
#[cfg(test)]
mod tests;

#[cfg(test)]
pub use curves::Curves;
pub use points::Points;

use crate::patterns::patterns_json;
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
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "only the curves check reports these, and the app uses it from phase 6"
    )
)]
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

/// One number a check measured, by name, for the scorecard and for the
/// experts' `compare` panel.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Measure {
    pub name: &'static str,
    pub value: f64,
}

impl Measure {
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
    pub fn failed(reason: Reason) -> Self {
        Self {
            reasons: vec![reason],
            measures: Vec::new(),
        }
    }

    pub fn passed(&self) -> bool {
        self.reasons.is_empty()
    }
}

/// A way of judging a tracing of `expression` (a letter or a word) from the
/// canvas recording. Each check reads the letters from its own source:
/// `points` from `patterns.json`, `curves` from the letter files.
pub trait TracingCheck {
    /// The check's name, as the `tracing-check` mode will spell it.
    #[cfg_attr(
        not(test),
        expect(dead_code, reason = "read by the scorecard now and the mode later")
    )]
    fn name(&self) -> &'static str;
    #[cfg_attr(
        not(test),
        expect(dead_code, reason = "read by the scorecard now and the mode later")
    )]
    fn verdict(&self, expression: &str, recording: &Path) -> Verdict;
}

/// Whether the canvas recording `recording_json` (from
/// `eelCanvas.stopRecording()`) is a good enough tracing of `expression`,
/// by today's check. False when there is no pattern for it or the recording
/// doesn't parse.
pub fn recording_matches(expression: &str, recording_json: &str) -> bool {
    let Some(patterns) =
        patterns_json(expression).and_then(|json| serde_json::from_str::<Vec<Path>>(&json).ok())
    else {
        return false;
    };
    serde_json::from_str::<Path>(recording_json)
        .is_ok_and(|recording| Points::check(&patterns, &recording).passed())
}
