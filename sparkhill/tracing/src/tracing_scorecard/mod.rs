//! The tracing scorecard: how each tracing check does on made-up tracings
//! (`cases.rs`), written to `docs/tracing-scorecard.md`.
//!
//! A test fails when the committed scorecard is out of date. To rewrite it:
//! `UPDATE_TRACING_SCORECARD=1 cargo test tracing_scorecard` in `tracing`.
//! Later phases of the tracing accuracy plan add a column per check, so
//! every change to a check shows up as a change to this file.

pub mod cases;
mod labelled;

use crate::letters::{LetterSet, Letters};
use crate::tracing_check::{Curves, Points, TracingCheck};
use cases::{Rng, Strokes, letters, recording, strokes};
use std::fmt::Write as _;

/// The checks scored, in column order, each with its column's name: the
/// `curves` check once per letter set, then once per set aligned to the
/// guide lines (the `aligned` mode), so the experts see whether snapping
/// the letters to the lines changes how tracings score.
const CHECKS: [(&str, &dyn TracingCheck); 7] = [
    ("`points`", &Points),
    (
        "`curves` on v0 (traced)",
        &Curves(Letters::of(LetterSet::Traced)),
    ),
    (
        "`curves` on v1 (rigid)",
        &Curves(Letters::of(LetterSet::Rigid)),
    ),
    (
        "`curves` on v2 (ideal)",
        &Curves(Letters::of(LetterSet::Ideal)),
    ),
    (
        "`curves` on v0 (traced) aligned",
        &Curves(Letters::aligned(LetterSet::Traced)),
    ),
    (
        "`curves` on v1 (rigid) aligned",
        &Curves(Letters::aligned(LetterSet::Rigid)),
    ),
    (
        "`curves` on v2 (ideal) aligned",
        &Curves(Letters::aligned(LetterSet::Ideal)),
    ),
];

/// Whether a case's tracings should pass.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Expect {
    Pass,
    Fail,
    /// For the domain experts to say; no check is wrong either way yet.
    ExpertsDecide,
}

/// One made-up tracing: what should be drawn, what was, and its name.
struct Tracing {
    want: String,
    drawn: Strokes,
    label: String,
}

struct Case {
    name: String,
    expect: Expect,
    tracings: Vec<Tracing>,
}

/// One case per letter, each tracing made by `change` from that letter.
fn per_letter(name: &str, expect: Expect, change: impl Fn(&Strokes) -> Strokes) -> Case {
    per_letter_where(name, expect, |_| true, change)
}

/// As `per_letter`, for only the letters whose strokes meet `keep`.
fn per_letter_where(
    name: &str,
    expect: Expect,
    keep: impl Fn(&Strokes) -> bool,
    change: impl Fn(&Strokes) -> Strokes,
) -> Case {
    let tracings = letters()
        .into_iter()
        .filter_map(|letter| {
            let s = strokes(&letter);
            keep(&s).then(|| Tracing {
                drawn: change(&s),
                label: letter.clone(),
                want: letter,
            })
        })
        .collect();
    Case {
        name: name.to_owned(),
        expect,
        tracings,
    }
}

fn wobble_case(name: &str, expect: Expect, amplitude: f64, seed: u64) -> Case {
    let rng = std::cell::RefCell::new(Rng::new(seed));
    per_letter(name, expect, |s| {
        cases::wobbled(s, amplitude, &mut rng.borrow_mut())
    })
}

fn another_letter() -> Case {
    let all = letters();
    let tracings = all
        .iter()
        .flat_map(|want| {
            all.iter()
                .filter(move |got| *got != want)
                .map(move |got| Tracing {
                    want: want.clone(),
                    drawn: strokes(got),
                    label: format!("{got} for {want}"),
                })
        })
        .collect();
    Case {
        name: "as another letter".to_owned(),
        expect: Expect::Fail,
        tracings,
    }
}

fn words(name: &str, extra: f64) -> Case {
    let tracings = ["hi", "have", "fun"]
        .into_iter()
        .map(|w| Tracing {
            want: w.to_owned(),
            drawn: cases::word(w, extra),
            label: w.to_owned(),
        })
        .collect();
    Case {
        name: name.to_owned(),
        expect: Expect::Pass,
        tracings,
    }
}

/// Every case, in the plan's order.
fn all_cases() -> Vec<Case> {
    use Expect::{ExpertsDecide, Fail, Pass};
    let multi = |s: &Strokes| s.len() > 1;
    vec![
        per_letter("exactly", Pass, Clone::clone),
        per_letter("60 units to the right", Pass, |s| {
            cases::moved(s, 60.0, 0.0)
        }),
        per_letter("10 units low", Pass, |s| cases::moved(s, 0.0, 10.0)),
        per_letter("15 units low", ExpertsDecide, |s| {
            cases::moved(s, 0.0, 15.0)
        }),
        per_letter("25 units low (a quarter of the line height)", Fail, |s| {
            cases::moved(s, 0.0, 25.0)
        }),
        per_letter("at 80% size", Pass, |s| cases::resized(s, 0.8)),
        per_letter("at 120% size", Pass, |s| cases::resized(s, 1.2)),
        per_letter("at 70% size", Fail, |s| cases::resized(s, 0.7)),
        per_letter("at 135% size", Fail, |s| cases::resized(s, 1.35)),
        per_letter("with a stray tap beside it", Pass, cases::with_stray_tap),
        wobble_case("with a slow 3-unit wobble", Pass, 3.0, 3),
        wobble_case("with a slow 5-unit wobble", Pass, 5.0, 5),
        wobble_case("with a slow 8-unit wobble", ExpertsDecide, 8.0, 8),
        per_letter("with every stroke backwards", Fail, cases::backwards),
        per_letter_where(
            "with its strokes in reverse order",
            Fail,
            multi,
            cases::reordered,
        ),
        per_letter(
            "scrubbing each stroke there, back and there again",
            Fail,
            cases::scrubbed,
        ),
        per_letter(
            "lifting the pen half way through a stroke",
            ExpertsDecide,
            cases::lifted,
        ),
        another_letter(),
        words("as a word, at the app's letter spacing", 0.0),
        words("as a word with letters 10 units further apart", 10.0),
    ]
}

/// The labels of the tracings of `case` that `check` passes.
fn passes<'a>(case: &'a Case, check: &dyn TracingCheck) -> Vec<&'a str> {
    case.tracings
        .iter()
        .filter(|t| check.verdict(&t.want, &recording(&t.drawn)).passed())
        .map(|t| t.label.as_str())
        .collect()
}

/// The tracings that went the wrong way, for the table: at most a dozen.
fn surprises(case: &Case, passed: &[&str]) -> String {
    let wrong: Vec<&str> = match case.expect {
        Expect::ExpertsDecide => return String::new(),
        Expect::Fail => passed.to_vec(),
        Expect::Pass => case
            .tracings
            .iter()
            .map(|t| t.label.as_str())
            .filter(|l| !passed.contains(l))
            .collect(),
    };
    let mut out = wrong.iter().take(12).copied().collect::<Vec<_>>().join(" ");
    if wrong.len() > 12 {
        let _ = write!(out, " and {} more", wrong.len() - 12);
    }
    out
}

/// The scorecard as Markdown.
fn render() -> String {
    let mut out = String::from(
        "# Tracing scorecard\n\n\
         How each tracing check does on made-up tracings: changed copies of\n\
         every letter's own pattern, from the table in the\n\
         [tracing accuracy plan](plans/2026-12-tracing-accuracy.md#what-was-checked).\n\
         A unit is a hundredth of the line height. \"Wrong for\" lists the\n\
         tracings a check got wrong (failed when they should pass, or passed\n\
         when they should fail), at most a dozen.\n\n\
         Generated by the tests in `tracing/src/tracing_scorecard/`; don't edit\n\
         it by hand. Rewrite it with\n\
         `UPDATE_TRACING_SCORECARD=1 cargo test tracing_scorecard` in `tracing`.\n\n",
    );
    let _ = write!(
        out,
        "| A learner draws the letter... | Should it pass? | Tracings |"
    );
    for (name, _) in CHECKS {
        let _ = write!(out, " {name} passes | {name} wrong for |");
    }
    out.push_str("\n| --- | --- | --- |");
    out.push_str(&" --- | --- |".repeat(CHECKS.len()));
    out.push('\n');
    for case in all_cases() {
        let expect = match case.expect {
            Expect::Pass => "yes",
            Expect::Fail => "no",
            Expect::ExpertsDecide => "experts decide",
        };
        let _ = write!(
            out,
            "| {} | {expect} | {} |",
            case.name,
            case.tracings.len()
        );
        for (_, check) in CHECKS {
            let passed = passes(&case, check);
            let _ = write!(out, " {} | {} |", passed.len(), surprises(&case, &passed));
        }
        out.push('\n');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn case(name: &str) -> Case {
        all_cases()
            .into_iter()
            .find(|c| c.name == name)
            .unwrap_or_else(|| panic!("no case named {name}"))
    }

    #[test]
    fn tracing_scorecard_is_current() {
        let file = concat!(env!("CARGO_MANIFEST_DIR"), "/../docs/tracing-scorecard.md");
        let tracings = labelled::read(concat!(env!("CARGO_MANIFEST_DIR"), "/tracings"))
            .unwrap_or_else(|e| panic!("a labelled tracing doesn't read: {e}"));
        let fresh = format!("{}\n{}", render(), labelled::render(&tracings));
        if std::env::var_os("UPDATE_TRACING_SCORECARD").is_some()
            && let Err(e) = std::fs::write(file, &fresh)
        {
            panic!("can't write {file}: {e}");
        }
        let committed = std::fs::read_to_string(file).unwrap_or_default();
        assert!(
            committed == fresh,
            "docs/tracing-scorecard.md is out of date: run \
             UPDATE_TRACING_SCORECARD=1 cargo test tracing_scorecard"
        );
    }

    #[test]
    fn made_up_tracings_are_the_same_every_run() {
        let a = case("with a slow 5-unit wobble");
        let b = case("with a slow 5-unit wobble");
        let drawn = |c: &Case| {
            c.tracings
                .iter()
                .map(|t| t.drawn.clone())
                .collect::<Vec<_>>()
        };
        assert_eq!(drawn(&a), drawn(&b));
    }

    #[test]
    fn every_letter_and_every_multi_stroke_letter_is_a_case() {
        assert_eq!(case("exactly").tracings.len(), 52);
        assert_eq!(case("with its strokes in reverse order").tracings.len(), 24);
        assert_eq!(case("as another letter").tracings.len(), 52 * 51);
    }

    // Today's known weak spots, pinned as they are so a later check shows
    // the change (the plan's findings 1 to 3).

    #[test]
    fn todays_check_passes_o_and_capital_o_drawn_backwards() {
        assert_eq!(
            passes(&case("with every stroke backwards"), &Points),
            ["o", "O"]
        );
    }

    #[test]
    fn todays_check_passes_every_letter_with_its_strokes_reordered() {
        let c = case("with its strokes in reverse order");
        assert_eq!(passes(&c, &Points).len(), c.tracings.len());
    }

    #[test]
    fn todays_check_passes_every_letter_scrubbed() {
        let c = case("scrubbing each stroke there, back and there again");
        assert_eq!(passes(&c, &Points).len(), 52);
    }

    #[test]
    fn the_curves_check_gets_every_settled_case_right() {
        for case in all_cases() {
            let passed = passes(&case, &Curves(Letters::of(LetterSet::Traced)));
            assert_eq!(surprises(&case, &passed), "", "{}", case.name);
        }
    }
}
