//! Packs the hand-recorded letters (`src/patterns.json`) into a small
//! binary file that `src/patterns.rs` compiles in and reads back. The JSON
//! was about 31 KB of a first visit's download, compressed, and packed it
//! is about 10 KB (SPRK-013's limit is 600 KB for everything). The JSON
//! stays what people read and change, and a test in `src/patterns.rs`
//! checks the app reads exactly the same letters back.
//!
//! The file, every number of it a [`number`]:
//!
//! 1. how many letters there are, then each as its character, its cap line
//!    and base line in tenths of a pixel, how many strokes, and each
//!    stroke's count of points;
//! 2. every point's x, then every point's y, in tenths of a pixel, each as
//!    its [`signed`] step from the point before in the same letter.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use serde_json::Value;
use std::path::Path;
use std::{env, fs};

const PATTERNS: &str = "src/patterns.json";

fn main() {
    println!("cargo::rerun-if-changed={PATTERNS}");
    println!("cargo::rerun-if-changed=build.rs");
    let text = fs::read_to_string(PATTERNS).expect(PATTERNS);
    let letters: serde_json::Map<String, Value> = serde_json::from_str(&text).expect(PATTERNS);
    let out = Path::new(&env::var_os("OUT_DIR").expect("OUT_DIR")).join("patterns.bin");
    fs::write(out, pack(&letters)).expect("patterns.bin");
}

fn pack(letters: &serde_json::Map<String, Value>) -> Vec<u8> {
    let (mut heads, mut xs, mut ys) = (Vec::new(), Vec::new(), Vec::new());
    for (letter, pattern) in letters {
        let mut chars = letter.chars();
        let (Some(char), None) = (chars.next(), chars.next()) else {
            panic!("{letter} is not one letter");
        };
        let points = pattern["path"].as_array().expect("a path is a list");
        let strokes = strokes(letter, points);
        number(&mut heads, char as usize);
        for line in ["capLine", "baseLine"] {
            let at = tenths(&pattern["boundary"][line]);
            number(
                &mut heads,
                usize::try_from(at).expect("a line is on the canvas"),
            );
        }
        number(&mut heads, strokes.len());
        strokes.iter().for_each(|n| number(&mut heads, *n));
        for (axis, steps) in [("x", &mut xs), ("y", &mut ys)] {
            let mut before = 0;
            for point in points {
                let at = tenths(&point[axis]);
                number(steps, signed(at - before));
                before = at;
            }
        }
    }
    let mut packed = Vec::new();
    number(&mut packed, letters.len());
    packed.extend(heads);
    packed.extend(xs);
    packed.extend(ys);
    packed
}

/// How many points each stroke of `letter` has. Only its first is marked
/// `start` and only its last `end`.
fn strokes(letter: &str, points: &[Value]) -> Vec<usize> {
    let (mut strokes, mut open) = (Vec::new(), 0);
    for point in points {
        let fields = point.as_object().expect("a point is an object").len();
        match (point.get("type").and_then(Value::as_str), open) {
            (Some("start"), 0) if fields == 3 => open = 1,
            (None, 1..) if fields == 2 => open += 1,
            (Some("end"), 1..) if fields == 3 => {
                strokes.push(open + 1);
                open = 0;
            }
            _ => panic!("{letter} has a point that can't be packed: {point}"),
        }
    }
    assert_eq!(open, 0, "{letter}'s last stroke doesn't end");
    strokes
}

/// `value` in tenths, which every point is recorded in.
#[allow(clippy::cast_possible_truncation, clippy::float_cmp)]
fn tenths(value: &Value) -> i64 {
    let value = value.as_f64().expect("a point's x and y are numbers");
    let tenths = (value * 10.0).round();
    assert_eq!(tenths / 10.0, value, "{value} is not in tenths");
    tenths as i64
}

/// A step either way as a small number: 0, -1, 1, -2, 2 are 0, 1, 2, 3, 4.
fn signed(step: i64) -> usize {
    let far = usize::try_from(step.unsigned_abs()).expect("a step fits");
    if step < 0 { far * 2 - 1 } else { far * 2 }
}

/// Adds `n`, seven bits to a byte, the lowest first. Every byte but the
/// last has its top bit set.
fn number(bytes: &mut Vec<u8>, mut n: usize) {
    while n >= 0x80 {
        bytes.push(u8::try_from(n & 0x7f).expect("seven bits") | 0x80);
        n >>= 7;
    }
    bytes.push(u8::try_from(n).expect("seven bits"));
}
