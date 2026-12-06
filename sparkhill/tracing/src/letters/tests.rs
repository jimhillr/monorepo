//! Tests that hold the letter files to their format and to the recorded
//! patterns they were fitted from.

use super::fit::{TOLERANCE, file_stem};
use super::svg::{ParseError, number, parse, write};
use super::*;
use crate::tracing_scorecard::cases;

/// How far the files may be from the recordings: the fitter's tolerance
/// plus the rounding of the files' numbers.
const HELD_WITHIN: f64 = 1.0;
const _: () = assert!(TOLERANCE < HELD_WITHIN);

fn letters() -> impl Iterator<Item = char> {
    ('a'..='z').chain('A'..='Z')
}

fn file(c: char) -> &'static str {
    files::FILES
        .iter()
        .find(|(l, _)| *l == c)
        .map_or("", |(_, f)| f)
}

/// Points close together along every segment of a stroke.
fn dense(segments: &[Cubic]) -> Vec<Xy> {
    segments
        .iter()
        .flat_map(|s| (0..=200).map(move |k| point_at(s, f64::from(k) / 200.0)))
        .collect()
}

fn distance(a: Xy, b: Xy) -> f64 {
    (a.0 - b.0).hypot(a.1 - b.1)
}

#[test]
fn every_letter_has_a_file_that_parses() {
    for c in letters() {
        assert!(
            parse(file(c)).is_ok(),
            "{}: {:?}",
            file_stem(c),
            parse(file(c))
        );
        assert!(letter(c).is_some(), "{c}");
    }
}

#[test]
fn files_draw_only_with_paths() {
    for c in letters() {
        for element in [
            "<line", "<circle", "<rect", "<poly", "<ellipse", "<text", "<use",
        ] {
            assert!(!file(c).contains(element), "{} has {element}", file_stem(c));
        }
        assert!(file(c).contains(&format!("<title>{}", fit::title(c))));
    }
}

#[test]
fn each_letter_has_its_patterns_strokes_starting_and_ending_in_place() {
    for c in letters() {
        let mut want = cases::strokes(&c.to_string());
        if c == 'j' {
            // The recording has j's dot twice, in the same place; the file
            // has it once, so a learner taps it once.
            want.pop();
        }
        let got = letter(c).map_or_else(Vec::new, Letter::points);
        assert_eq!(got.len(), want.len(), "{c}: stroke count");
        for (g, w) in got.iter().zip(&want) {
            for (a, b) in [(g[0], w[0]), (g[g.len() - 1], w[w.len() - 1])] {
                assert!(distance(a, b) <= HELD_WITHIN, "{c}: {a:?} vs {b:?}");
            }
        }
    }
}

/// True of the fitted set. When the experts correct a letter on purpose
/// (issue letter-shapes-expert-review), it no longer holds for that letter:
/// delete this test then, and keep the others.
#[test]
fn every_recorded_point_is_held_within_a_unit() {
    let mut worst = (0.0, ' ');
    for c in letters() {
        let Some(l) = letter(c) else { continue };
        for (segments, recorded) in l.strokes.iter().zip(cases::strokes(&c.to_string())) {
            let curve = dense(segments);
            for p in recorded {
                let d = curve
                    .iter()
                    .map(|&q| distance(p, q))
                    .fold(f64::INFINITY, f64::min);
                if d > worst.0 {
                    worst = (d, c);
                }
            }
        }
    }
    assert!(worst.0 <= HELD_WITHIN, "{worst:?}");
}

#[test]
fn letters_stay_on_the_guide_lines() {
    // Leftmost ink at x = 0; nothing above the top line or below the
    // bottom line of the canvas (y = -10 and y = 160 in line units).
    for c in letters() {
        let Some(l) = letter(c) else { continue };
        let ink: Vec<Xy> = l.strokes.iter().flat_map(|s| dense(s)).collect();
        let min_x = ink.iter().map(|p| p.0).fold(f64::INFINITY, f64::min);
        assert!(min_x.abs() <= HELD_WITHIN, "{c}: leftmost ink at {min_x}");
        assert!(
            ink.iter().all(|p| (-10.0..=160.0).contains(&p.1)),
            "{c}: off the canvas"
        );
    }
}

#[test]
fn the_files_are_small() {
    let bytes: usize = files::FILES.iter().map(|(_, f)| f.len()).sum();
    // 174 KB of patterns.json became this.
    assert!(bytes < 25_000, "{bytes} bytes");
}

#[test]
fn a_written_letter_reads_back() {
    let l = Letter {
        strokes: vec![
            vec![[(0.0, 0.0), (1.25, 2.0), (3.0, 4.0), (5.0, 6.04)]],
            vec![[(7.0, 8.0); 4]],
        ],
    };
    let back = parse(&write(&l, "test")).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(back.strokes.len(), 2);
    assert_eq!(back.strokes[0][0][1], (1.3, 2.0));
    assert_eq!(back.strokes[0][0][3], (5.0, 6.0));
    assert_eq!(back.strokes[1][0], [(7.0, 8.0); 4]);
}

#[test]
fn numbers_are_short() {
    assert_eq!(number(3.0), "3");
    assert_eq!(number(-0.04), "0");
    assert_eq!(number(12.345), "12.3");
    assert_eq!(number(-7.25), "-7.3");
}

#[test]
fn only_moves_and_cubics_parse() {
    let svg = |d: &str| format!("<svg><path d=\"{d}\"/></svg>");
    assert!(parse(&svg("M 0 0 C 1 1 2 2 3 3 C 4 4 5 5 6 6")).is_ok());
    assert_eq!(parse("<svg/>"), Err(ParseError::NoStrokes));
    assert_eq!(
        parse(&svg("M 0 0 L 1 1")),
        Err(ParseError::Command("L".to_owned()))
    );
    assert_eq!(
        parse(&svg("M 0 0 c 1 1 2 2 3 3")),
        Err(ParseError::Command("c".to_owned()))
    );
    assert_eq!(
        parse(&svg("C 1 1 2 2 3 3")),
        Err(ParseError::Command("C".to_owned()))
    );
    assert_eq!(
        parse(&svg("M 0 0 C 1 1 2 2 3 3 M 4 4 C 5 5 6 6 7 7")),
        Err(ParseError::Command("M".to_owned()))
    );
    assert_eq!(parse(&svg("M 0 0 C 1 1 2")), Err(ParseError::Numbers));
    assert_eq!(parse(&svg("M 0 0")), Err(ParseError::NoSegments));
}

#[test]
fn a_word_is_its_letters_patterns() {
    assert_eq!(patterns("hi").map(|p| p.len()), Some(2));
    assert_eq!(patterns("h1"), None);
    assert_eq!(patterns(""), None);
}
