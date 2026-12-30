//! The live app's hand-recorded letter patterns, bundled with the app.
//!
//! `patterns.json` holds one pattern per letter, lowercase and capital: the
//! letter, its guide-line `boundary` and a `path` of points where `type`
//! marks each stroke's `start` and `end`. They are the live app's letters
//! (its `master.json` patterns), copied once so the app fetches nothing at
//! runtime (`../blue_eel/README.md`). `build.rs` packs them small for the
//! app's download, and this file reads them back. Today's `points` check
//! still reads them; the demonstration draws the letter files (`letters/`),
//! which were fitted from them.

use crate::tracing_check::{Boundary, Path, Point};
#[cfg(test)]
use serde_json::{Map, Value};
use std::collections::HashMap;
use std::sync::LazyLock;

/// `patterns.json`, packed by `build.rs`, which says how.
const PACKED: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/patterns.bin"));

/// Each letter's pattern, unpacked once for the `points` check.
static PARSED: LazyLock<HashMap<char, Path>> = LazyLock::new(|| unpack(PACKED));

/// The letters `build.rs` packed.
fn unpack(mut packed: &[u8]) -> HashMap<char, Path> {
    let mut next = || number(&mut packed);
    let mut letters = Vec::new();
    for _ in 0..next() {
        let letter = char::from_u32(next()).unwrap_or_default();
        let boundary = Boundary {
            cap_line: f64::from(next()) / 10.0,
            base_line: f64::from(next()) / 10.0,
        };
        let mut path = Vec::new();
        for _ in 0..next() {
            let last = next().saturating_sub(1);
            path.extend((0..=last).map(|n| Point {
                x: 0.0,
                y: 0.0,
                kind: match n {
                    0 => Some("start".to_owned()),
                    n if n == last => Some("end".to_owned()),
                    _ => None,
                },
            }));
        }
        letters.push((letter, Path { boundary, path }));
    }
    let axes: [fn(&mut Point) -> &mut f64; 2] = [|p| &mut p.x, |p| &mut p.y];
    for axis in axes {
        for (_, letter) in &mut letters {
            let mut tenths = 0.0;
            for point in &mut letter.path {
                tenths += step(next());
                *axis(point) = tenths / 10.0;
            }
        }
    }
    letters.into_iter().collect()
}

/// The next number of `bytes`: seven bits to a byte, the lowest first.
fn number(bytes: &mut &[u8]) -> u32 {
    let (mut n, mut shift) = (0, 0);
    while let Some((byte, rest)) = bytes.split_first() {
        *bytes = rest;
        n |= u32::from(byte & 0x7f) << shift;
        if byte & 0x80 == 0 {
            break;
        }
        shift += 7;
    }
    n
}

/// A step either way: 0, 1, 2, 3, 4 are 0, -1, 1, -2, 2.
fn step(n: u32) -> f64 {
    let far = f64::from(n.div_ceil(2));
    if n % 2 == 1 { -far } else { far }
}

/// The pattern of each letter of `expression`, or `None` when a letter has
/// none or `expression` is empty.
#[must_use]
pub fn patterns(expression: &str) -> Option<Vec<Path>> {
    let patterns = expression
        .chars()
        .map(|c| PARSED.get(&c).cloned())
        .collect::<Option<Vec<Path>>>()?;
    (!patterns.is_empty()).then_some(patterns)
}

/// The hand-recorded letters themselves, for the tests.
#[cfg(test)]
static PATTERNS: LazyLock<Map<String, Value>> =
    LazyLock::new(|| serde_json::from_str(include_str!("patterns.json")).unwrap_or_default());

/// The patterns for each letter of `expression` (a letter or a word) as a
/// JSON array, or `None` when a letter has no pattern.
#[cfg(test)]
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
    fn the_app_reads_back_exactly_the_recorded_letters() {
        assert_eq!(PATTERNS.len(), 52);
        assert_eq!(PARSED.len(), 52);
        for (letter, recorded) in PATTERNS.iter() {
            let recorded: Path = serde_json::from_value(recorded.clone()).expect("a pattern");
            let read = patterns(letter).expect("a pattern");
            assert!(read == [recorded], "{letter} differs");
        }
    }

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
