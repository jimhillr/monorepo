//! The shape of a learner's practice as an expert or educator sees it:
//! one finished tracing, its drawing, and the tries and passes on each
//! letter or word. Blue Eel sends each finished tracing during a
//! guardian's learner session, and `grants::practice` keeps it for the
//! live grants that carry it (sparkhill decision 0006 item 5).
//! `tests/progress-wire.json` holds an example of each.

use serde::{Deserialize, Serialize};

pub mod svg;

/// How many drawings of each letter or word are kept: the newest.
pub const KEEP_PER_EXPRESSION: usize = 3;

/// The most points one drawing may have.
pub const MAX_POINTS: usize = 4000;

/// One finished tracing, as Blue Eel sends it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Tracing {
    /// `letter`, `word` or `capital`.
    pub level: String,
    /// The letter or word traced.
    pub expression: String,
    /// Whether Blue Eel's check passed it.
    pub passed: bool,
    pub technique: String,
    /// The lettering version the letters were shown at, `v2`.
    pub lettering: String,
    /// The drawing. Blue Eel leaves it out when no live share carries
    /// drawings (`crate::sessions::wire::LiveSession::drawings`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recording: Option<Recording>,
}

/// The canvas's guide lines and the learner's points, and nothing else:
/// any other field is dropped when it is read.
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

/// What one grant keeps of a learner's practice, as its grantee sees it
/// when they open the learner: the counts with `progress`, the drawings
/// with `drawings`, each empty otherwise.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Practice {
    /// Newest practiced first.
    pub letters: Vec<LetterProgress>,
    /// Newest first.
    pub drawings: Vec<SharedTracing>,
}

/// What one grant keeps, on the guardian's Data page and in the export.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DataPractice {
    /// The grant, as the Data page's grants name it.
    pub grant: String,
    pub letters: Vec<LetterProgress>,
    pub drawings: Vec<SharedTracing>,
}

/// A tracing Blue Eel may send: a known level, a letter or word of up to
/// twelve letters, a short technique and lettering version, and, if it
/// has one, a drawing of at most [`MAX_POINTS`] finite points. Anything a
/// person could type freely is refused.
///
/// # Errors
///
/// The sentence Blue Eel shows for the first thing that is wrong.
pub fn tracing(tracing: &Tracing) -> Result<(), &'static str> {
    practiced(&tracing.level, &tracing.expression)?;
    for short in [&tracing.technique, &tracing.lettering] {
        if short.is_empty()
            || short.len() > 32
            || !short
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, ' ' | '.' | '-' | '(' | ')'))
        {
            return Err("that tracing's technique or lettering isn't one Blue Eel uses");
        }
    }
    tracing.recording.as_ref().map_or(Ok(()), recording)
}

/// A `level` Blue Eel has and an `expression` it could show: a letter or
/// word of up to twelve letters.
///
/// # Errors
///
/// The sentence Blue Eel shows for the first thing that is wrong.
pub fn practiced(level: &str, expression: &str) -> Result<(), &'static str> {
    if !matches!(level, "letter" | "word" | "capital") {
        return Err("that isn't one of Blue Eel's levels");
    }
    if expression.is_empty()
        || expression.len() > 12
        || !expression.chars().all(|c| c.is_ascii_alphabetic())
    {
        return Err("a tracing is of one letter or word, up to twelve letters");
    }
    Ok(())
}

fn recording(recording: &Recording) -> Result<(), &'static str> {
    let b = recording.boundary;
    let lines = [b.cap_line, b.mean_line, b.base_line, b.beard_line, b.bottom];
    let points = &recording.path;
    if points.is_empty() || points.len() > MAX_POINTS {
        return Err("a drawing has between 1 and 4,000 points");
    }
    let finite = lines.iter().all(|v| v.is_finite() && v.abs() < 100_000.0)
        && points.iter().all(|p| {
            p.x.is_finite() && p.y.is_finite() && p.x.abs() < 100_000.0 && p.y.abs() < 100_000.0
        });
    let kinds = points
        .iter()
        .all(|p| matches!(p.kind.as_deref(), None | Some("start" | "end")));
    if finite && kinds {
        Ok(())
    } else {
        Err("that drawing isn't one Blue Eel made")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(expression: &str) -> Tracing {
        Tracing {
            level: "letter".into(),
            expression: expression.into(),
            passed: true,
            technique: "Tracing".into(),
            lettering: "v2".into(),
            recording: Some(Recording {
                boundary: Boundary {
                    cap_line: 10.0,
                    mean_line: 40.0,
                    base_line: 70.0,
                    beard_line: 100.0,
                    bottom: 120.0,
                },
                path: vec![
                    Point {
                        x: 1.0,
                        y: 2.0,
                        kind: Some("start".into()),
                        t: Some(0),
                    },
                    Point {
                        x: 3.0,
                        y: 4.0,
                        kind: None,
                        t: Some(16),
                    },
                    Point {
                        x: 3.0,
                        y: 4.0,
                        kind: Some("end".into()),
                        t: Some(20),
                    },
                ],
            }),
        }
    }

    /// The sample's drawing, to change.
    fn path(tracing: &mut Tracing) -> &mut Vec<Point> {
        &mut tracing.recording.as_mut().unwrap().path
    }

    #[test]
    fn tracings_are_of_known_things_only() {
        assert!(tracing(&sample("a")).is_ok());
        assert!(tracing(&sample("cat")).is_ok());
        for bad in ["", "my name is", "a1", "abcdefghijklm", "é"] {
            assert!(tracing(&sample(bad)).is_err(), "{bad}");
        }
        let mut odd = sample("a");
        odd.level = "secret".into();
        assert!(tracing(&odd).is_err());
        let mut odd = sample("a");
        odd.technique = "x".repeat(40);
        assert!(tracing(&odd).is_err());
        let mut odd = sample("a");
        path(&mut odd).clear();
        assert!(tracing(&odd).is_err());
        let mut odd = sample("a");
        path(&mut odd)[0].x = f64::NAN;
        assert!(tracing(&odd).is_err());
        let mut odd = sample("a");
        path(&mut odd)[0].kind = Some("hello".into());
        assert!(tracing(&odd).is_err());
        let mut odd = sample("a");
        let point = path(&mut odd)[1].clone();
        *path(&mut odd) = vec![point; MAX_POINTS + 1];
        assert!(tracing(&odd).is_err());
        // With no drawing the rest is still checked.
        let mut plain = sample("a");
        plain.recording = None;
        assert!(tracing(&plain).is_ok());
        assert!(!serde_json::to_string(&plain).unwrap().contains("recording"));
        plain.expression = "my name is".into();
        assert!(tracing(&plain).is_err());
    }

    #[test]
    fn extra_fields_in_a_recording_are_dropped() {
        let sent = r#"{"boundary":{"top":0,"capLine":1,"meanLine":2,"baseLine":3,"beardLine":4,"bottom":5,"name":"Ada"},
            "path":[{"x":1,"y":2,"type":"start","t":0,"note":"hi"}],"secret":"x"}"#;
        let recording: Recording = serde_json::from_str(sent).unwrap();
        let kept = serde_json::to_string(&recording).unwrap();
        assert!(!kept.contains("Ada") && !kept.contains("hi") && !kept.contains("secret"));
    }

    /// Every example in `tests/progress-wire.json` reads as these types
    /// and writes back the same.
    #[test]
    fn the_examples_round_trip() {
        #[derive(Deserialize)]
        struct Wire {
            tracing: Tracing,
            letters: Vec<LetterProgress>,
            drawings: Vec<SharedTracing>,
        }
        let text = include_str!("../tests/progress-wire.json");
        let wire: Wire = serde_json::from_str(text).unwrap();
        assert!(tracing(&wire.tracing).is_ok());
        assert_eq!(wire.letters[0].expression, "cat");
        assert_eq!(wire.drawings[0].recording.path.len(), 3);
        let raw: serde_json::Value = serde_json::from_str(text).unwrap();
        assert_eq!(serde_json::to_value(&wire.tracing).unwrap(), raw["tracing"]);
        assert_eq!(serde_json::to_value(&wire.letters).unwrap(), raw["letters"]);
        assert_eq!(
            serde_json::to_value(&wire.drawings).unwrap(),
            raw["drawings"]
        );
    }
}
