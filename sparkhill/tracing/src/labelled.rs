//! Labelled tracings: a domain expert's own tracing, saved with whether it
//! is right and, if not, why (design section 5 of the tracing accuracy
//! plan, `docs/plans/2026-12-tracing-accuracy.md`).
//!
//! In the `compare` mode the experts' panel offers "Save this tracing",
//! which downloads one small JSON file to the device. Nothing is uploaded:
//! the expert hands the files to Jim, and they are committed, one batch a
//! file, as JSON Lines in `tracing/tracings/` (its README has the format and
//! whose tracings may be added). The tracing scorecard reads them.
//!
//! A file holds the expression, the technique, the label, the canvas
//! recording (guide lines and points, each with its time in ms), the app's
//! commit and the lettering version of the letters it showed. It never holds a name, the Student or anything about the
//! device.

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The format of a saved tracing; a change that old files can't be read
/// with raises it.
pub const FORMAT: u32 = 1;

/// Why an expert says a tracing is wrong.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Wrong {
    Order,
    Direction,
    Shape,
    Size,
    Lines,
    Other,
}

impl Wrong {
    pub const ALL: [Wrong; 6] = [
        Wrong::Order,
        Wrong::Direction,
        Wrong::Shape,
        Wrong::Size,
        Wrong::Lines,
        Wrong::Other,
    ];

    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Wrong::Order => "order",
            Wrong::Direction => "direction",
            Wrong::Shape => "shape",
            Wrong::Size => "size",
            Wrong::Lines => "lines",
            Wrong::Other => "other",
        }
    }

    /// What the expert picks, in words.
    #[must_use]
    pub fn words(self) -> &'static str {
        match self {
            Wrong::Order => "Wrong: stroke order",
            Wrong::Direction => "Wrong: a stroke drawn backwards",
            Wrong::Shape => "Wrong: shape",
            Wrong::Size => "Wrong: too big or too small",
            Wrong::Lines => "Wrong: off the lines",
            Wrong::Other => "Wrong: something else",
        }
    }
}

/// An expert's label: right, or wrong and why.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Label {
    Right,
    Wrong(Wrong),
}

impl Label {
    /// Every label, in the order the picker lists them.
    pub fn all() -> Vec<Label> {
        std::iter::once(Label::Right)
            .chain(Wrong::ALL.into_iter().map(Label::Wrong))
            .collect()
    }

    /// The picker's value: `right` or `wrong-<reason>`.
    #[must_use]
    pub fn key(self) -> String {
        match self {
            Label::Right => "right".to_string(),
            Label::Wrong(why) => format!("wrong-{}", why.as_str()),
        }
    }

    #[must_use]
    pub fn words(self) -> &'static str {
        match self {
            Label::Right => "Right",
            Label::Wrong(why) => why.words(),
        }
    }

    /// The label a picker value names.
    #[must_use]
    pub fn parse(key: &str) -> Option<Label> {
        Label::all().into_iter().find(|l| l.key() == key)
    }
}

/// One saved tracing, as a file or a line of a batch.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LabelledTracing {
    pub format: u32,
    /// The letter or word that was traced.
    pub expression: String,
    pub technique: String,
    /// `right` or `wrong`.
    pub label: String,
    /// Why it is wrong; only on a wrong one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<Wrong>,
    /// The canvas recording: its `boundary` and `path`.
    pub recording: Value,
    /// The commit the app was built from, or `dev`.
    pub app: String,
    /// The lettering version of the letters the app showed and judged by,
    /// such as `traced 1.0` (`letters/set.rs`); missing from files saved
    /// before lettering versions.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lettering: Option<String>,
}

impl LabelledTracing {
    /// A tracing of `expression` labelled `label`, from the canvas's
    /// recording JSON, keeping only its guide lines and points. `None` when
    /// the recording doesn't parse.
    #[must_use]
    pub fn new(
        expression: &str,
        technique: &str,
        label: Label,
        recording_json: &str,
    ) -> Option<LabelledTracing> {
        let recording: Value = serde_json::from_str(recording_json).ok()?;
        let recording = serde_json::json!({
            "boundary": recording.get("boundary")?,
            "path": recording.get("path")?,
        });
        let (label, reason) = match label {
            Label::Right => ("right", None),
            Label::Wrong(why) => ("wrong", Some(why)),
        };
        Some(LabelledTracing {
            format: FORMAT,
            expression: expression.to_string(),
            technique: technique.to_string(),
            label: label.to_string(),
            reason,
            recording,
            app: option_env!("GITHUB_SHA").unwrap_or("dev").to_string(),
            lettering: None,
        })
    }

    /// The tracing, saved with the lettering version `version`.
    #[must_use]
    pub fn with_lettering(self, version: String) -> LabelledTracing {
        LabelledTracing {
            lettering: Some(version),
            ..self
        }
    }

    /// Whether the expert says it is right.
    #[cfg(test)]
    #[must_use]
    pub fn is_right(&self) -> bool {
        self.label == "right"
    }
}

/// JavaScript that downloads `tracing` to the device as a file. Nothing is
/// sent anywhere: the file is made in the browser.
pub fn download_js(tracing: &LabelledTracing) -> Option<String> {
    let json = serde_json::to_string(tracing).ok()?;
    let name: String = tracing
        .expression
        .chars()
        .filter(char::is_ascii_alphabetic)
        .collect();
    let stem = serde_json::to_string(&format!("blue-eel-{name}-{}", tracing.label)).ok()?;
    let body = serde_json::to_string(&json).ok()?;
    Some(format!(
        "const blob = new Blob([{body}], {{ type: 'application/json' }});
const a = document.createElement('a');
a.href = URL.createObjectURL(blob);
a.download = {stem} + '-' + Date.now() + '.json';
document.body.appendChild(a); a.click(); a.remove();
setTimeout(() => URL.revokeObjectURL(a.href), 1000);"
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    const RECORDING: &str = r#"{"boundary":{"top":0,"capLine":20,"meanLine":120,"baseLine":220,"beardLine":320,"bottom":340},
        "path":[{"x":1,"y":2,"type":"start","t":0},{"x":3,"y":4,"t":16},{"x":5,"y":6,"type":"end","t":33}],
        "student":"Ada"}"#;

    #[test]
    fn labels_round_trip_through_the_picker() {
        for l in Label::all() {
            assert_eq!(Label::parse(&l.key()), Some(l));
            assert_ne!(l.words(), "");
        }
        assert_eq!(Label::all().len(), 7);
        assert_eq!(Label::parse("wrong-nope"), None);
    }

    #[test]
    fn a_saved_tracing_keeps_the_points_and_times_and_nothing_else() {
        let t = LabelledTracing::new("o", "Tracing", Label::Wrong(Wrong::Direction), RECORDING)
            .unwrap_or_else(|| panic!("parses"));
        let json = serde_json::to_string(&t).unwrap_or_default();
        assert!(json.contains(r#""label":"wrong","reason":"direction""#));
        assert!(json.contains(r#""t":33"#));
        assert!(!json.contains("Ada"), "{json}");
        assert!(!json.contains("student"));
        let back: LabelledTracing = serde_json::from_str(&json).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(back, t);
        assert!(!back.is_right());
    }

    #[test]
    fn a_right_tracing_has_no_reason() {
        let t = LabelledTracing::new("b", "Pattern", Label::Right, RECORDING)
            .unwrap_or_else(|| panic!("parses"));
        let json = serde_json::to_string(&t).unwrap_or_default();
        assert!(!json.contains("reason"));
        assert!(t.is_right());
        assert!(LabelledTracing::new("b", "Pattern", Label::Right, "nope").is_none());
    }

    #[test]
    fn a_saved_tracing_names_its_lettering_version() {
        let t = LabelledTracing::new("o", "Tracing", Label::Right, RECORDING)
            .unwrap_or_else(|| panic!("parses"));
        assert!(
            !serde_json::to_string(&t)
                .unwrap_or_default()
                .contains("lettering")
        );
        let t = t.with_lettering("ideal 1.0".to_string());
        let json = serde_json::to_string(&t).unwrap_or_default();
        assert!(json.contains(r#""lettering":"ideal 1.0""#), "{json}");
        let back: LabelledTracing = serde_json::from_str(&json).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(back.lettering.as_deref(), Some("ideal 1.0"));
    }

    #[test]
    fn the_download_is_made_on_the_device() {
        let t = LabelledTracing::new("hi", "Tracing", Label::Right, RECORDING)
            .unwrap_or_else(|| panic!("parses"));
        let js = download_js(&t).unwrap_or_default();
        assert!(js.contains("new Blob("));
        assert!(js.contains(r#""blue-eel-hi-right""#));
        assert!(!js.contains("fetch") && !js.contains("XMLHttpRequest"));
    }
}
