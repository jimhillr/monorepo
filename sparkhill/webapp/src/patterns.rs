//! The live app's hand-recorded letter patterns, bundled with the app, and
//! the JavaScript that starts a demonstration.
//!
//! `patterns.json` holds one pattern per letter, lowercase and capital: the
//! letter, its guide-line `boundary` and a `path` of points where `type`
//! marks each stroke's `start` and `end`. They are the live app's letters
//! (its `master.json` patterns), copied once so the app fetches nothing at
//! runtime (README.md). Today's `points` check still reads them; the
//! demonstration draws the letter files (`letters/`), which were fitted
//! from them.

use crate::technique::Technique;
use serde_json::{Map, Value};
use std::sync::LazyLock;

const PATTERNS_JSON: &str = include_str!("patterns.json");

static PATTERNS: LazyLock<Map<String, Value>> =
    LazyLock::new(|| serde_json::from_str(PATTERNS_JSON).unwrap_or_default());

/// The patterns for each letter of `expression` (a letter or a word) as a
/// JSON array, or `None` when a letter has no pattern.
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

/// JavaScript that demonstrates `expression` on the canvas the way
/// `technique` shows it (`technique.rs`), drawn from the letter files, or
/// marks the demonstration done at once when a letter has none.
pub fn demonstration_js(expression: &str, technique: Technique) -> String {
    match crate::letters::demonstration_json(expression) {
        // A JSON object is a valid JavaScript literal.
        Some(json) => format!(
            "window.eelCanvas.drawLetter(JSON.stringify({json}), '{}');",
            technique.as_str()
        ),
        None => "window._eelAnimDone = true;".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::{
        DEFAULT_CAPITAL_SEQUENCES, DEFAULT_LETTER_SEQUENCES, DEFAULT_WORD_SEQUENCES,
    };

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
    fn every_practice_expression_has_patterns() {
        for expr in DEFAULT_LETTER_SEQUENCES
            .iter()
            .chain(DEFAULT_WORD_SEQUENCES)
            .chain(DEFAULT_CAPITAL_SEQUENCES)
            .flat_map(|s| s.iter())
        {
            assert!(patterns_json(expr).is_some(), "no pattern for {expr}");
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
    fn unknown_characters_fall_back() {
        assert_eq!(patterns_json("é"), None);
        assert_eq!(patterns_json("1"), None);
        assert_eq!(patterns_json(""), None);
        assert_eq!(
            demonstration_js("?", Technique::Tracing),
            "window._eelAnimDone = true;"
        );
        assert!(
            demonstration_js("a", Technique::Tracing).starts_with("window.eelCanvas.drawLetter(")
        );
    }

    #[test]
    fn the_demonstration_uses_the_technique() {
        for t in Technique::ALL {
            assert!(
                demonstration_js("a", t).ends_with(&format!(", '{}');", t.as_str())),
                "{t:?}"
            );
        }
    }

    #[test]
    fn no_runtime_fetch() {
        for t in Technique::ALL {
            assert!(!demonstration_js("a", t).contains("fetch"));
        }
    }
}
