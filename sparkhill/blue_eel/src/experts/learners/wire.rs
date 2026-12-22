//! A shared learner's practice as the Worker sends it when the expert or
//! educator opens a grant ([`crate::grants::wire::GrantsPage::practice`]):
//! this app's own copy of `../blue_eel_manage_worker/src/progress.rs`, so
//! neither crate builds the other. Both crates' tests read the Worker's
//! `tests/progress-wire.json`, so the copies can't drift apart.

use serde::{Deserialize, Serialize};

/// What one grant keeps: the counts with `progress`, the drawings with
/// `drawings`, each empty otherwise.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Practice {
    /// Newest practiced first.
    pub letters: Vec<LetterProgress>,
    /// Newest first.
    pub drawings: Vec<SharedTracing>,
}

/// How a learner did on one letter or word.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LetterProgress {
    pub expression: String,
    pub level: String,
    pub tries: u64,
    /// Tries Blue Eel's check passed.
    pub passes: u64,
    pub last_at: u64,
}

/// One kept drawing.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SharedTracing {
    pub expression: String,
    pub at: u64,
    pub passed: bool,
    pub technique: String,
    pub lettering: String,
    pub recording: Recording,
}

/// The canvas's guide lines and the learner's points.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Recording {
    pub boundary: Boundary,
    pub path: Vec<Point>,
}

/// The guide lines, in the canvas's CSS pixels.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Boundary {
    pub cap_line: f64,
    pub mean_line: f64,
    pub base_line: f64,
    pub beard_line: f64,
    pub bottom: f64,
}

/// One point of the learner's drawing.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Point {
    pub x: f64,
    pub y: f64,
    /// `start` or `end` of a stroke; none in between.
    #[serde(default, rename = "type", skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// Milliseconds since the learner started.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub t: Option<u64>,
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The Worker's examples read as these types and write back the same.
    #[test]
    fn the_workers_examples_round_trip() {
        #[derive(Deserialize)]
        struct Wire {
            letters: Vec<LetterProgress>,
            drawings: Vec<SharedTracing>,
        }
        let text = include_str!("../../../../blue_eel_manage_worker/tests/progress-wire.json");
        let wire: Wire = serde_json::from_str(text).unwrap_or_else(|e| panic!("{e}"));
        let raw: serde_json::Value = serde_json::from_str(text).unwrap_or_default();
        assert_eq!(
            serde_json::to_value(&wire.letters).ok(),
            Some(raw["letters"].clone())
        );
        assert_eq!(
            serde_json::to_value(&wire.drawings).ok(),
            Some(raw["drawings"].clone())
        );
    }
}
