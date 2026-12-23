//! Tests of the `curves` check's reasons, its line-up and its speed. How it
//! does on every made-up tracing is pinned by the scorecard's tests.

use super::*;
use crate::letters::LetterSet;
use crate::tracing_scorecard::cases::{self, Strokes as Drawn};
use std::time::{Duration, Instant};

fn verdict(want: &str, drawn: &Drawn) -> Verdict {
    Curves(LetterSet::Traced.into()).verdict(want, &cases::recording(drawn))
}

fn reasons(want: &str, drawn: &Drawn) -> Vec<Reason> {
    verdict(want, drawn).reasons
}

fn measure(v: &Verdict, name: &str) -> f64 {
    v.measures
        .iter()
        .find(|m| m.name == name)
        .map_or(f64::NAN, |m| m.value)
}

#[test]
fn a_letter_moved_and_resized_passes_and_says_by_how_much() {
    let b = cases::strokes("b");
    let moved = verdict("b", &cases::moved(&b, 40.0, 8.0));
    assert!(moved.passed(), "{moved:?}");
    assert!((measure(&moved, "drop") - 8.0).abs() < 0.5);
    assert!((measure(&moved, "scale") - 1.0).abs() < 0.02);
    let resized = verdict("b", &cases::resized(&b, 1.15));
    assert!(resized.passed(), "{resized:?}");
    assert!((measure(&resized, "scale") - 1.15).abs() < 0.01);
}

#[test]
fn letters_told_apart_only_by_size_or_height_stay_apart() {
    for (a, b) in [("c", "C"), ("o", "O"), ("s", "S"), ("v", "V"), ("a", "q")] {
        assert!(!verdict(a, &cases::strokes(b)).passed(), "{b} for {a}");
        assert!(!verdict(b, &cases::strokes(a)).passed(), "{a} for {b}");
    }
}

#[test]
fn a_backwards_stroke_is_named() {
    let t = cases::strokes("t");
    let mut drawn = t.clone();
    drawn[1].reverse();
    assert_eq!(reasons("t", &drawn), [Reason::Direction { stroke: 2 }]);
    assert_eq!(
        reasons("o", &cases::backwards(&cases::strokes("o"))),
        [Reason::Direction { stroke: 1 }]
    );
}

#[test]
fn strokes_in_the_wrong_order_are_named() {
    let drawn = cases::reordered(&cases::strokes("t"));
    assert_eq!(
        reasons("t", &drawn),
        [Reason::Order { stroke: 1 }, Reason::Order { stroke: 2 }]
    );
}

#[test]
fn a_missing_stroke_is_counted() {
    let mut drawn = cases::strokes("E");
    let want = drawn.len();
    drawn.pop();
    assert_eq!(
        reasons("E", &drawn),
        [Reason::StrokeCount {
            drawn: want - 1,
            want
        }]
    );
}

#[test]
fn size_and_place_have_their_own_reasons() {
    let s = cases::strokes("n");
    assert_eq!(reasons("n", &cases::resized(&s, 0.6)), [Reason::Size]);
    assert_eq!(
        reasons("n", &cases::moved(&s, 0.0, -30.0)),
        [Reason::OffTheLines]
    );
}

#[test]
fn scrubbing_is_off_shape() {
    assert_eq!(
        reasons("l", &cases::scrubbed(&cases::strokes("l"))),
        [Reason::Shape { stroke: Some(1) }]
    );
}

#[test]
fn a_stray_tap_is_dropped_but_a_dot_is_kept() {
    for letter in ["i", "j", "a"] {
        let drawn = cases::with_stray_tap(&cases::strokes(letter));
        assert!(verdict(letter, &drawn).passed(), "{letter}");
    }
    // i's dot is its shorter stroke; a tracing without it misses.
    let mut no_dot = cases::strokes("i");
    let dot = usize::from(super::length(&no_dot[0]) > super::length(&no_dot[1]));
    no_dot.remove(dot);
    assert!(!verdict("i", &no_dot).passed());
}

#[test]
fn a_word_is_lined_up_letter_by_letter() {
    let v = verdict("have", &cases::word("have", 25.0));
    assert!(v.passed(), "{v:?}");
}

#[test]
fn too_little_or_unusable_input_fails() {
    assert_eq!(
        reasons("a", &vec![vec![(1.0, 1.0); 3]]),
        [Reason::TooLittleInk]
    );
    let none = Curves::check(&[], &cases::recording(&cases::strokes("a")));
    assert_eq!(none.reasons, [Reason::Unreadable]);
    let all_taps = vec![vec![(5.0, 5.0); 12]];
    assert_eq!(reasons("l", &all_taps), [Reason::TooLittleInk]);
}

/// The answer to blue-eel-tracing-check-scales: the cost grows with the
/// number of strokes, not the square of the ink, because every stroke is
/// resampled to the same number of points first.
#[test]
fn a_dense_five_letter_word_is_checked_quickly() {
    let dense: Drawn = cases::word("wings", 0.0)
        .iter()
        .map(|s| {
            s.windows(2)
                .flat_map(|w| {
                    (0..10).map(move |k| {
                        let t = f64::from(k) / 10.0;
                        (
                            w[0].0 + (w[1].0 - w[0].0) * t,
                            w[0].1 + (w[1].1 - w[0].1) * t,
                        )
                    })
                })
                .collect()
        })
        .collect();
    let points: usize = dense.iter().map(Vec::len).sum();
    assert!(points > 5_000, "{points}");
    let started = Instant::now();
    let v = verdict("wings", &dense);
    let took = started.elapsed();
    assert!(v.passed(), "{v:?}");
    // Generous for an unoptimised test build on a busy runner; a release
    // build takes about 1.5 ms for these 6,720 points.
    assert!(took < Duration::from_millis(250), "{took:?}");
}

#[test]
fn the_check_names_its_mode() {
    assert_eq!(Curves(LetterSet::Traced.into()).name(), "curves");
}

#[test]
fn j_needs_its_dot_tapped_once() {
    let mut once = cases::strokes("j");
    once.pop();
    assert_eq!(once.len(), 2);
    assert!(verdict("j", &once).passed());
    // The old recording's doubled dot still passes: the extra tap is dropped.
    assert!(verdict("j", &cases::strokes("j")).passed());
}

/// `letter` (i or j) with its dot a dash `dash` long, `dx` units right of
/// where the recording has it.
fn with_dot(letter: &str, dx: f64, dash: f64) -> Drawn {
    let mut drawn = cases::strokes(letter);
    drawn.truncate(2);
    let (x, y) = drawn[1][0];
    drawn[1] = (0..=10)
        .map(|k| (x + dx + dash * (f64::from(k) / 10.0 - 0.5), y))
        .collect();
    drawn
}

#[test]
fn a_dot_s_own_size_doesn_t_count_as_the_letter_s() {
    for set in LetterSet::ALL {
        for letter in ["i", "j"] {
            for dash in [0.0, 2.0, 6.0, 10.0] {
                let drawn = cases::recording(&with_dot(letter, 0.0, dash));
                let v = Curves(set.into()).verdict(letter, &drawn);
                assert!(!v.reasons.contains(&Reason::Size), "{set:?} {dash}: {v:?}");
            }
        }
    }
}

#[test]
fn a_dot_may_sit_as_far_off_as_any_point_of_a_stroke() {
    for dx in [0.0, 8.0, -8.0, 14.0] {
        let v = verdict("i", &with_dot("i", dx, 0.0));
        assert!(v.passed(), "{dx}: {v:?}");
    }
    let far = verdict("i", &with_dot("i", 24.0, 0.0));
    assert_eq!(far.reasons, [Reason::Shape { stroke: Some(2) }]);
}

#[test]
fn a_long_dash_is_not_a_dot() {
    assert!(verdict("i", &with_dot("i", 0.0, 6.0)).passed());
    assert!(!verdict("i", &with_dot("i", 0.0, 44.0)).passed());
}

#[test]
fn a_dot_drawn_first_is_the_wrong_order() {
    for dash in [0.0, 4.0] {
        let drawn = cases::reordered(&with_dot("i", 0.0, dash));
        assert_eq!(
            reasons("i", &drawn),
            [Reason::Order { stroke: 1 }, Reason::Order { stroke: 2 }]
        );
    }
}
