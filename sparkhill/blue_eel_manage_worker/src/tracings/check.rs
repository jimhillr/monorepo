//! What an uploaded tracing file must be before it is kept: exactly
//! `sparkhill_tracing`'s labelled format (`../tracing/src/labelled.rs`,
//! described in `../tracing/tracings/README.md`), no bigger than
//! [`MAX_FILE_BYTES`], and nothing else. The tracings are adults' own,
//! with no names (Jim, 2026-12-06: "Adults only, no names"), so a file with
//! any field the format doesn't have is refused rather than trimmed: the
//! only text a kept file holds is the letters traced, the technique, the
//! label, the app's commit and the lettering version.

use serde_json::{Map, Value};
use sha2::{Digest, Sha256};
use sparkhill_tracing::labelled::{FORMAT, LabelledTracing, Wrong};
use sparkhill_tracing::letters::LetterSet;

use super::wire::MAX_FILE_BYTES;

/// The fields of format 1, every one the format has.
const FIELDS: [&str; 8] = [
    "format",
    "expression",
    "technique",
    "label",
    "reason",
    "recording",
    "app",
    "lettering",
];

/// The guide lines a recording's `boundary` may name, in pixels.
const BOUNDARY: [&str; 6] = [
    "top",
    "capLine",
    "meanLine",
    "baseLine",
    "beardLine",
    "bottom",
];

/// What one point of a recording's `path` may hold.
const POINT: [&str; 4] = ["x", "y", "t", "type"];

/// The techniques Blue Eel saves (`blue_eel/src/technique.rs`).
const TECHNIQUES: [&str; 3] = ["Tracing", "Pattern", "Freeform"];

/// The longest letters or word traced, in characters.
const MAX_EXPRESSION: usize = 24;

/// The most points a recording keeps.
const MAX_POINTS: usize = 4000;

/// A file that passed, as it is kept.
#[derive(Debug, Clone, PartialEq)]
pub struct Checked {
    /// The SHA-256 of [`Checked::file`], so the same tracing uploaded twice
    /// is one row.
    pub id: String,
    /// The lettering version's key, `v2`.
    pub version: String,
    pub aligned: bool,
    pub expression: String,
    pub technique: String,
    pub label: String,
    pub reason: Option<String>,
    /// The tracing written out again from the checked fields, one line of
    /// the repo's `tracing/tracings/*.jsonl` as the daily sync copies it.
    pub file: String,
}

/// `text`, one picked file, if it is a tracing we keep; otherwise the
/// sentence that says why not.
pub fn file(text: &str) -> Result<Checked, &'static str> {
    if text.len() > MAX_FILE_BYTES {
        return Err("it is bigger than a tracing file can be (64 KB)");
    }
    let Ok(Value::Object(fields)) = serde_json::from_str::<Value>(text) else {
        return Err("it isn't a tracing file saved from Blue Eel");
    };
    only(
        &fields,
        &FIELDS,
        "it holds something a tracing file doesn't",
    )?;
    let Ok(tracing) = serde_json::from_value::<LabelledTracing>(Value::Object(fields)) else {
        return Err("it isn't a tracing file saved from Blue Eel");
    };
    if tracing.format != FORMAT {
        return Err("it was saved in a format this app doesn't read");
    }
    expression(&tracing.expression)?;
    if !TECHNIQUES.contains(&tracing.technique.as_str()) {
        return Err("its technique isn't Tracing, Pattern or Freeform");
    }
    let reason = label(&tracing.label, tracing.reason)?;
    recording(&tracing.recording)?;
    app(&tracing.app)?;
    let (version, aligned) = lettering(tracing.lettering.as_deref())?;
    let file = serde_json::to_string(&tracing)
        .map_err(|_| "it isn't a tracing file saved from Blue Eel")?;
    Ok(Checked {
        id: hex(&Sha256::digest(file.as_bytes())),
        version,
        aligned,
        expression: tracing.expression,
        technique: tracing.technique,
        label: tracing.label,
        reason: reason.map(|r| r.as_str().to_owned()),
        file,
    })
}

/// A refusal unless every key of `object` is one of `allowed`.
fn only(
    object: &Map<String, Value>,
    allowed: &[&str],
    refusal: &'static str,
) -> Result<(), &'static str> {
    if object.keys().all(|k| allowed.contains(&k.as_str())) {
        Ok(())
    } else {
        Err(refusal)
    }
}

/// The letters or word traced: ASCII letters only, so no name or sentence
/// fits in it beyond a practice word.
fn expression(expression: &str) -> Result<(), &'static str> {
    let length = expression.chars().count();
    if (1..=MAX_EXPRESSION).contains(&length) && expression.chars().all(|c| c.is_ascii_alphabetic())
    {
        Ok(())
    } else {
        Err("what was traced must be letters, a to z, at most 24")
    }
}

/// `right` with no reason, or `wrong` with one.
fn label(label: &str, reason: Option<Wrong>) -> Result<Option<Wrong>, &'static str> {
    match (label, reason) {
        ("right", None) => Ok(None),
        ("wrong", Some(why)) => Ok(Some(why)),
        ("right", Some(_)) => Err("it is labelled right but gives a reason"),
        ("wrong", None) => Err("it is labelled wrong without saying why"),
        _ => Err("its label isn't right or wrong"),
    }
}

/// The canvas recording: a `boundary` of guide lines and a `path` of
/// points, all numbers but each stroke's `start` or `end`.
fn recording(recording: &Value) -> Result<(), &'static str> {
    const BAD: &str = "its recording isn't one Blue Eel saves";
    let Some(fields) = recording.as_object() else {
        return Err(BAD);
    };
    only(fields, &["boundary", "path"], BAD)?;
    let (Some(Value::Object(boundary)), Some(Value::Array(path))) =
        (fields.get("boundary"), fields.get("path"))
    else {
        return Err(BAD);
    };
    only(boundary, &BOUNDARY, BAD)?;
    if !boundary.values().all(Value::is_number) {
        return Err(BAD);
    }
    if path.is_empty() || path.len() > MAX_POINTS {
        return Err("its recording has no points or far too many");
    }
    for point in path {
        let Some(point) = point.as_object() else {
            return Err(BAD);
        };
        only(point, &POINT, BAD)?;
        let fine = point.iter().all(|(key, value)| match key.as_str() {
            "type" => matches!(value.as_str(), Some("start" | "end")),
            _ => value.is_number(),
        });
        if !fine || !point.contains_key("x") || !point.contains_key("y") {
            return Err(BAD);
        }
    }
    Ok(())
}

/// The commit the app was built from: `dev` or a git hash.
fn app(app: &str) -> Result<(), &'static str> {
    let hash = (7..=64).contains(&app.len()) && app.chars().all(|c| c.is_ascii_hexdigit());
    if app == "dev" || hash {
        Ok(())
    } else {
        Err("it doesn't say which build of Blue Eel saved it")
    }
}

/// The lettering version a file names (`v2 (ideal)`, with ` aligned` when
/// the letters were aligned, or a name from before 2026-12-08), as its key
/// and whether aligned. Files from before lettering versions are refused:
/// nobody could tell which letters they were judged by.
fn lettering(lettering: Option<&str>) -> Result<(String, bool), &'static str> {
    let Some(lettering) = lettering else {
        return Err("it was saved before Blue Eel named the letters' version; save it again");
    };
    let (named, aligned) = match lettering.strip_suffix(" aligned") {
        Some(named) => (named, true),
        None => (lettering, false),
    };
    let set = match named {
        // The names before numbered versions (the tracings README).
        "traced 1.0" => Some(LetterSet::Traced),
        "ideal 1.0" => Some(LetterSet::Rigid),
        _ => LetterSet::ALL.into_iter().find(|s| s.version() == named),
    };
    set.map(|s| (s.as_str().to_owned(), aligned))
        .ok_or("it names a lettering version this app doesn't know")
}

/// `bytes` as lower-case hex.
fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write as _;
    bytes.iter().fold(String::new(), |mut out, b| {
        let _ = write!(out, "{b:02x}");
        out
    })
}
