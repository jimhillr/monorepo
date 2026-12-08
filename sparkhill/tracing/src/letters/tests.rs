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
/// How far apart, walked together, an rigid stroke and its traced stroke
/// may be: the curves check's leash.
const RIGID_APART: f64 = crate::tracing_check::LEASH;

fn letters() -> impl Iterator<Item = char> {
    ('a'..='z').chain('A'..='Z')
}

fn file(set: LetterSet, c: char) -> &'static str {
    files::files(set)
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

fn every(mut test: impl FnMut(LetterSet, char)) {
    for set in LetterSet::ALL {
        for c in letters() {
            test(set, c);
        }
    }
}

#[test]
fn every_letter_has_a_file_that_parses() {
    every(|set, c| {
        assert!(
            parse(file(set, c)).is_ok(),
            "{set:?} {}: {:?}",
            file_stem(c),
            parse(file(set, c))
        );
        assert!(letter(set, c).is_some(), "{set:?} {c}");
    });
}

#[test]
fn files_draw_only_with_paths() {
    every(|set, c| {
        for element in [
            "<line", "<circle", "<rect", "<poly", "<ellipse", "<text", "<use",
        ] {
            assert!(
                !file(set, c).contains(element),
                "{set:?} {} has {element}",
                file_stem(c)
            );
        }
        assert!(file(set, c).contains(&format!("<title>{}", fit::title(c))));
    });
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
        let got = letter(LetterSet::Traced, c).map_or_else(Vec::new, Letter::points);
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
        let Some(l) = letter(LetterSet::Traced, c) else {
            continue;
        };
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
    every(|set, c| {
        let Some(l) = letter(set, c) else { return };
        let ink: Vec<Xy> = l.strokes.iter().flat_map(|s| dense(s)).collect();
        let min_x = ink.iter().map(|p| p.0).fold(f64::INFINITY, f64::min);
        assert!(
            min_x.abs() <= HELD_WITHIN,
            "{set:?} {c}: leftmost ink at {min_x}"
        );
        assert!(
            ink.iter().all(|p| (-10.0..=160.0).contains(&p.1)),
            "{set:?} {c}: off the canvas"
        );
    });
}

#[test]
fn the_files_are_small() {
    for set in LetterSet::ALL {
        let bytes: usize = files::files(set).iter().map(|(_, f)| f.len()).sum();
        // 174 KB of patterns.json became this.
        assert!(bytes < 25_000, "{set:?}: {bytes} bytes");
    }
}

/// Points `n` evenly spaced by length along a run of segments.
fn even(segments: &[Cubic], n: u32) -> Vec<Xy> {
    let pts = dense(segments);
    let mut along = vec![0.0];
    for w in pts.windows(2) {
        along.push(along.last().copied().unwrap_or(0.0) + distance(w[0], w[1]));
    }
    let total = along.last().copied().unwrap_or(0.0);
    (0..=n)
        .map(|k| {
            let at = total * f64::from(k) / f64::from(n);
            let i = along.partition_point(|&l| l < at).min(pts.len() - 1);
            pts[i]
        })
        .collect()
}

/// Each stroke of `c` in `set` as dense points, moved so the letter's
/// leftmost ink is at x = 0 to within a sample.
fn strokes_of(set: LetterSet, c: char) -> Vec<Vec<Xy>> {
    let strokes: Vec<Vec<Xy>> =
        letter(set, c).map_or_else(Vec::new, |l| l.strokes.iter().map(|s| dense(s)).collect());
    let left = strokes
        .iter()
        .flatten()
        .map(|p| p.0)
        .fold(f64::INFINITY, f64::min);
    strokes
        .into_iter()
        .map(|s| s.into_iter().map(|p| (p.0 - left, p.1)).collect())
        .collect()
}

/// How far the rigid letter's ink was moved sideways to sit at x = 0.
fn rigid_shift(c: char) -> f64 {
    let first = |set| strokes_of(set, c).first().and_then(|s| s.first().copied());
    match (first(LetterSet::Traced), first(LetterSet::Rigid)) {
        (Some(t), Some(i)) => i.0 - t.0,
        _ => 0.0,
    }
}

#[test]
fn rigid_strokes_start_and_end_where_the_traced_ones_do() {
    // The same places relative to each other: the whole letter may move
    // sideways, when a circle bulges past the traced ink.
    for c in letters() {
        let (t, i) = (
            strokes_of(LetterSet::Traced, c),
            strokes_of(LetterSet::Rigid, c),
        );
        assert_eq!(t.len(), i.len(), "{c}: stroke count");
        let shift = rigid_shift(c);
        for (ts, is) in t.iter().zip(&i) {
            for (a, b) in [(ts[0], is[0]), (ts[ts.len() - 1], is[is.len() - 1])] {
                let b = (b.0 - shift, b.1);
                assert!(distance(a, b) <= 0.15, "{c}: {a:?} vs {b:?}");
            }
        }
    }
}

#[test]
fn rigid_strokes_run_the_same_way_close_to_the_traced_ones() {
    // Walked together from start to end, the two never part by more than
    // the curves check's leash, so a tracing of one is a tracing of the
    // other.
    let mut worst = (0.0, ' ');
    for c in letters() {
        let (Some(t), Some(i)) = (letter(LetterSet::Traced, c), letter(LetterSet::Rigid, c)) else {
            continue;
        };
        let shift = rigid_shift(c);
        let apart = t
            .strokes
            .iter()
            .zip(&i.strokes)
            .flat_map(|(ts, is)| even(ts, 60).into_iter().zip(even(is, 60)))
            .map(|(a, b)| distance(a, (b.0 - shift, b.1)))
            .fold(0.0, f64::max);
        if apart > worst.0 {
            worst = (apart, c);
        }
    }
    assert!(worst.0 <= RIGID_APART, "{worst:?}");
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
    assert_eq!(patterns(LetterSet::Rigid, "hi").map(|p| p.len()), Some(2));
    assert_eq!(patterns(LetterSet::Rigid, "h1"), None);
    assert_eq!(patterns(LetterSet::Rigid, ""), None);
}
