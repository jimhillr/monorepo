//! The live app's hand-recorded letter patterns, bundled with the app.
//!
//! `patterns.json` holds one pattern per letter, lowercase and capital: the
//! letter, its guide-line `boundary` and a `path` of points where `type`
//! marks each stroke's `start` and `end`. They are the live app's letters
//! (its `master.json` patterns), copied once so the app fetches nothing at
//! runtime (`../blue_eel/README.md`). Today's `points` check still reads them;
//! the demonstration draws the letter files (`letters/`), which were fitted
//! from them.

use crate::tracing_check::Path;
use serde_json::{Map, Value};
use std::collections::HashMap;
use std::sync::LazyLock;

const PATTERNS_JSON: &str = include_str!("patterns.json");

static PATTERNS: LazyLock<Map<String, Value>> =
    LazyLock::new(|| serde_json::from_str(PATTERNS_JSON).unwrap_or_default());

/// Each letter's pattern, parsed once for the `points` check, which used to
/// turn the patterns into JSON and parse them back on every check.
static PARSED: LazyLock<HashMap<String, Path>> = LazyLock::new(|| {
    PATTERNS
        .iter()
        .filter_map(|(letter, value)| {
            Some((letter.clone(), serde_json::from_value(value.clone()).ok()?))
        })
        .collect()
});

/// The pattern of each letter of `expression`, parsed, or `None` when a
/// letter has none or `expression` is empty.
#[must_use]
pub fn patterns(expression: &str) -> Option<Vec<Path>> {
    let patterns = expression
        .chars()
        .map(|c| PARSED.get(&c.to_string()).cloned())
        .collect::<Option<Vec<Path>>>()?;
    (!patterns.is_empty()).then_some(patterns)
}

/// The patterns for each letter of `expression` (a letter or a word) as a
/// JSON array, or `None` when a letter has no pattern.
#[must_use]
pub fn patterns_json(expression: &str) -> Option<String> {
    let patterns = expression
        .chars()
        .map(|c| PATTERNS.get(&c.to_string()).cloned())
        .collect::<Option<Vec<Value>>>()?;
    if patterns.is_empty() {
        return None;
    }
    serde_json::to_string(&patterns).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_letter_has_a_pattern() {
        for c in ('a'..='z').chain('A'..='Z') {
            assert!(
                patterns_json(&c.to_string()).is_some(),
                "no pattern for {c}"
            );
        }
    }

    #[test]
    fn each_stroke_starts_and_ends() {
        for (letter, pattern) in PATTERNS.iter() {
            let path = pattern["path"].as_array().expect("path is an array");
            let kinds: Vec<&str> = path
                .iter()
                .filter_map(|p| p.get("type").and_then(Value::as_str))
                .collect();
            assert!(!kinds.is_empty(), "{letter} has no strokes");
            for pair in kinds.chunks(2) {
                assert_eq!(pair, ["start", "end"], "{letter} strokes don't pair up");
            }
            assert_eq!(pattern["letter"], Value::String(letter.clone()));
            assert!(pattern["boundary"]["capLine"].is_number());
            assert!(pattern["boundary"]["baseLine"].is_number());
        }
    }

    #[test]
    fn a_word_combines_its_letters() {
        let json = patterns_json("hi").expect("patterns for hi");
        let parsed: Vec<Value> = serde_json::from_str(&json).expect("valid JSON");
        assert_eq!(parsed.len(), 2);
        assert_eq!(parsed[1]["letter"], "i");
    }

    #[test]
    fn unknown_characters_have_no_pattern() {
        assert_eq!(patterns_json("é"), None);
        assert_eq!(patterns_json("1"), None);
        assert_eq!(patterns_json(""), None);
    }
}
