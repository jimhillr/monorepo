//! Tests of today's `points` check through the shared interface (SPRK-003).

use super::geometry::{LETTER_GAP, LINE_HEIGHT};
use super::points::{MIN_POINTS, Points};
use super::*;
use crate::letters::LetterSet;
use crate::patterns::patterns_json;

fn traced_well(patterns: &[Path], recording: &Path) -> bool {
    Points::check(patterns, recording).passed()
}

fn recording_matches(expression: &str, json: &str) -> bool {
    judge(CheckMode::Points, LetterSet::Traced, expression, json).passed
}

fn patterns(expression: &str) -> Vec<Path> {
    let json = patterns_json(expression).expect("patterns exist");
    serde_json::from_str(&json).expect("patterns parse")
}

/// The patterns drawn on a canvas whose cap line is at `cap`, base line
/// at `base`, shifted right by `dx`, as the canvas would record them.
fn drawn(expression: &str, cap: f64, base: f64, dx: f64) -> Path {
    let mut path = Vec::new();
    let mut offset = 0.0;
    for p in patterns(expression) {
        let scale = (base - cap) / (p.boundary.base_line - p.boundary.cap_line);
        let min_x = p.path.iter().map(|q| q.x).fold(f64::INFINITY, f64::min);
        let mut max_x = f64::NEG_INFINITY;
        for q in &p.path {
            let x = (q.x - min_x) * scale + offset + dx;
            max_x = max_x.max(x);
            path.push(Point {
                x,
                y: cap + (q.y - p.boundary.cap_line) * scale,
                kind: q.kind.clone(),
            });
        }
        offset = max_x - dx + LETTER_GAP * (base - cap) / LINE_HEIGHT;
    }
    Path {
        boundary: Boundary {
            cap_line: cap,
            base_line: base,
        },
        path,
    }
}

fn map_points(path: &Path, f: impl Fn(&Point) -> Point) -> Path {
    Path {
        boundary: path.boundary.clone(),
        path: path.path.iter().map(f).collect(),
    }
}

#[test]
fn the_pattern_itself_passes_at_any_canvas_size_and_place() {
    for letter in ["a", "b", "i", "k", "w", "z"] {
        let p = patterns(letter);
        assert!(
            traced_well(&p, &drawn(letter, 20.0, 220.0, 0.0)),
            "{letter}"
        );
        assert!(
            traced_well(&p, &drawn(letter, 5.0, 55.0, 300.0)),
            "{letter}"
        );
    }
}

#[test]
fn a_word_passes_when_its_letters_are_traced() {
    for word in ["hi", "have", "fun"] {
        assert!(
            traced_well(&patterns(word), &drawn(word, 30.0, 330.0, 40.0)),
            "{word}"
        );
    }
}

#[test]
fn a_shaky_tracing_still_passes() {
    // A 200 px line height: the hand wobbles 4 px and sits 6 px high.
    let rec = drawn("d", 20.0, 220.0, 50.0);
    let shaky = Path {
        boundary: rec.boundary.clone(),
        path: rec
            .path
            .iter()
            .enumerate()
            .map(|(i, p)| Point {
                x: p.x + if i % 2 == 0 { 4.0 } else { -4.0 },
                y: p.y - 6.0,
                kind: p.kind.clone(),
            })
            .collect(),
    };
    assert!(traced_well(&patterns("d"), &shaky));
}

#[test]
fn no_letter_passes_as_another() {
    let letters: Vec<String> = ('a'..='z')
        .chain('A'..='Z')
        .map(|c| c.to_string())
        .collect();
    for want in &letters {
        for got in &letters {
            let passed = traced_well(&patterns(want), &drawn(got, 20.0, 220.0, 0.0));
            assert_eq!(passed, want == got, "{got} traced for {want}");
        }
    }
}

#[test]
fn touch_strokes_without_end_marks_pass() {
    let no_ends = map_points(&drawn("t", 20.0, 220.0, 0.0), |p| Point {
        kind: p.kind.clone().filter(|k| k == "start"),
        ..p.clone()
    });
    assert!(traced_well(&patterns("t"), &no_ends));
}

#[test]
fn a_different_letter_fails() {
    assert!(!traced_well(&patterns("b"), &drawn("o", 20.0, 220.0, 0.0)));
    assert!(!traced_well(&patterns("l"), &drawn("m", 20.0, 220.0, 0.0)));
}

#[test]
fn a_stroke_drawn_backwards_fails() {
    let mut backwards = drawn("l", 20.0, 220.0, 0.0);
    backwards.path.reverse();
    for p in &mut backwards.path {
        p.kind = match p.kind.as_deref() {
            Some("start") => Some("end".into()),
            Some("end") => Some("start".into()),
            _ => None,
        };
    }
    assert!(!traced_well(&patterns("l"), &backwards));
}

#[test]
fn a_letter_too_small_or_on_the_wrong_lines_fails() {
    let tiny = map_points(&drawn("c", 20.0, 220.0, 0.0), |p| Point {
        x: p.x / 3.0,
        y: 20.0 + (p.y - 20.0) / 3.0,
        kind: p.kind.clone(),
    });
    assert!(!traced_well(&patterns("c"), &tiny));
    let low = map_points(&drawn("c", 20.0, 220.0, 0.0), |p| Point {
        y: p.y + 100.0,
        ..p.clone()
    });
    assert!(!traced_well(&patterns("c"), &low));
}

#[test]
fn too_little_or_unusable_input_fails() {
    let p = patterns("a");
    let mut short = drawn("a", 20.0, 220.0, 0.0);
    short.path.truncate(MIN_POINTS - 1);
    assert!(!traced_well(&p, &short));
    assert!(!traced_well(&[], &drawn("a", 20.0, 220.0, 0.0)));
    let mut flat = drawn("a", 20.0, 220.0, 0.0);
    flat.boundary.base_line = flat.boundary.cap_line;
    assert!(!traced_well(&p, &flat));
    let mut nan = drawn("a", 20.0, 220.0, 0.0);
    nan.path[3].x = f64::NAN;
    assert!(!traced_well(&p, &nan));
}

#[test]
fn a_recording_from_the_canvas_is_checked() {
    let rec = drawn("e", 20.0, 220.0, 10.0);
    let points: Vec<String> = rec
        .path
        .iter()
        .map(|p| match &p.kind {
            Some(k) => format!(r#"{{"x":{},"y":{},"type":"{k}"}}"#, p.x, p.y),
            None => format!(r#"{{"x":{},"y":{}}}"#, p.x, p.y),
        })
        .collect();
    let json = format!(
        r#"{{"boundary":{{"top":0,"capLine":20,"meanLine":120,"baseLine":220,"beardLine":320,"bottom":340}},"path":[{}]}}"#,
        points.join(",")
    );
    assert!(recording_matches("e", &json));
    assert!(!recording_matches("o", &json));
    assert!(!recording_matches("E", &json));
    assert!(!recording_matches("e", "not json"));
    assert!(!recording_matches("e", r#"{"boundary":{},"path":[]}"#));
}

#[test]
fn a_canvas_recording_parses() {
    let json = r#"{"boundary":{"top":0,"capLine":10,"meanLine":60,"baseLine":110,"beardLine":160,"bottom":170},
        "path":[{"x":1,"y":2,"type":"start"},{"x":3,"y":4},{"x":5,"y":6,"type":"end"}]}"#;
    let rec: Path = serde_json::from_str(json).expect("parses");
    assert_eq!(rec.boundary.base_line, 110.0);
    assert_eq!(rec.path[1].kind, None);
    assert_eq!(rec.path[2].kind.as_deref(), Some("end"));
}

#[test]
fn a_pass_has_no_reasons_and_keeps_its_measures() {
    let v = Points::check(&patterns("a"), &drawn("a", 20.0, 220.0, 0.0));
    assert!(v.passed());
    let names: Vec<&str> = v.measures.iter().map(|m| m.name).collect();
    assert_eq!(
        names,
        ["size difference", "height difference", "off-shape share"]
    );
}

#[test]
fn a_miss_says_why() {
    let check = |want: &str, rec: &Path| Points::check(&patterns(want), rec).reasons;
    let low = map_points(&drawn("c", 20.0, 220.0, 0.0), |p| Point {
        y: p.y + 100.0,
        ..p.clone()
    });
    assert!(check("c", &low).contains(&Reason::OffTheLines));
    let tiny = map_points(&drawn("c", 20.0, 220.0, 0.0), |p| Point {
        x: p.x / 3.0,
        y: 120.0 + (p.y - 20.0) / 3.0,
        kind: p.kind.clone(),
    });
    assert!(check("c", &tiny).contains(&Reason::Size));
    assert!(check("l", &drawn("m", 20.0, 220.0, 0.0)).contains(&Reason::StrokeEnds));
    assert!(check("o", &drawn("c", 20.0, 220.0, 0.0)).contains(&Reason::Shape { stroke: None }));
    let mut short = drawn("a", 20.0, 220.0, 0.0);
    short.path.truncate(MIN_POINTS - 1);
    assert_eq!(check("a", &short), [Reason::TooLittleInk]);
    assert_eq!(
        Points::check(&[], &drawn("a", 20.0, 220.0, 0.0)).reasons,
        [Reason::Unreadable]
    );
}

#[test]
fn the_check_names_its_mode() {
    assert_eq!(Points.name(), "points");
}

/// The strokes of `path`, split at each `start`.
fn strokes(path: &Path) -> Vec<Vec<Point>> {
    let mut out: Vec<Vec<Point>> = Vec::new();
    for p in &path.path {
        if p.kind.as_deref() == Some("start") || out.is_empty() {
            out.push(Vec::new());
        }
        if let Some(last) = out.last_mut() {
            last.push(p.clone());
        }
    }
    out
}

fn joined(boundary: &Boundary, strokes: &[Vec<Point>]) -> Path {
    Path {
        boundary: boundary.clone(),
        path: strokes.concat(),
    }
}

#[test]
fn a_missing_stroke_fails() {
    // t without its cross.
    let t = drawn("t", 20.0, 220.0, 0.0);
    let parts = strokes(&t);
    assert_eq!(parts.len(), 2);
    assert!(traced_well(&patterns("t"), &t));
    for keep in 0..parts.len() {
        let one = joined(&t.boundary, &parts[keep..=keep]);
        assert!(
            !traced_well(&patterns("t"), &one),
            "t with only stroke {keep}"
        );
    }
}

#[test]
fn an_extra_stroke_fails() {
    // l with t's cross drawn over it.
    let l = drawn("l", 20.0, 220.0, 0.0);
    let t = drawn("t", 20.0, 220.0, 0.0);
    let Some(cross) = strokes(&t).pop() else {
        panic!("t has no cross");
    };
    let mut with_cross = strokes(&l);
    with_cross.push(cross);
    assert!(traced_well(&patterns("l"), &l));
    assert!(!traced_well(
        &patterns("l"),
        &joined(&l.boundary, &with_cross)
    ));
}

#[test]
fn the_mode_chooses_the_check_and_compare_shows_both() {
    // An o drawn backwards: today's check passes it, the curves check
    // names the stroke.
    let o = drawn("o", 20.0, 220.0, 0.0);
    let mut backwards = o.clone();
    backwards.path.reverse();
    let json = serde_json::json!({
        "boundary": {"capLine": 20, "baseLine": 220},
        "path": backwards.path.iter().map(|p| serde_json::json!({"x": p.x, "y": p.y})).collect::<Vec<_>>(),
    })
    .to_string();
    assert!(judge(CheckMode::Points, LetterSet::Traced, "o", &json).passed);
    assert!(!judge(CheckMode::Curves, LetterSet::Traced, "o", &json).passed);
    let compare = judge(CheckMode::Compare, LetterSet::Traced, "o", &json);
    assert!(compare.passed, "today's check decides in compare");
    let names: Vec<&str> = compare.compared.iter().map(|(n, _)| *n).collect();
    assert_eq!(names, ["points", "curves"]);
    assert_eq!(
        compare.compared[1].1.reasons,
        [Reason::Direction { stroke: 1 }]
    );
    assert!(
        judge(CheckMode::Points, LetterSet::Traced, "o", "")
            .compared
            .is_empty()
    );
    assert!(!judge(CheckMode::Compare, LetterSet::Traced, "o", "not json").passed);
}

#[test]
fn reasons_read_as_words() {
    assert_eq!(
        Reason::Direction { stroke: 2 }.to_string(),
        "stroke 2 is drawn backwards"
    );
    assert_eq!(
        Reason::StrokeCount { drawn: 1, want: 2 }.to_string(),
        "1 stroke drawn, the letter has 2"
    );
    assert_eq!(
        Reason::Shape { stroke: None }.to_string(),
        "the shape is off"
    );
}

#[test]
fn the_parsed_patterns_are_the_json_ones() {
    for expression in ["b", "have", "wings", "Lamb"] {
        assert_eq!(
            crate::patterns::patterns(expression),
            Some(patterns(expression))
        );
    }
    assert_eq!(crate::patterns::patterns(""), None);
    assert_eq!(crate::patterns::patterns("b!"), None);
}

#[test]
fn a_dense_five_letter_word_is_checked_quickly() {
    // "wings" recorded densely: ten points between every two of the
    // pattern's, as a fast-sampling tablet records a slow finger.
    let word = drawn("wings", 100.0, 300.0, 20.0);
    let mut dense = Vec::new();
    for w in word.path.windows(2) {
        let starts = w[1].kind.as_deref() == Some("start");
        dense.push(w[0].clone());
        if starts {
            continue;
        }
        for k in 1..10 {
            let t = f64::from(k) / 10.0;
            dense.push(Point {
                x: w[0].x + (w[1].x - w[0].x) * t,
                y: w[0].y + (w[1].y - w[0].y) * t,
                kind: None,
            });
        }
    }
    dense.extend(word.path.last().cloned());
    assert!(dense.len() > 3_000, "{}", dense.len());
    let recording = Path {
        boundary: word.boundary.clone(),
        path: dense,
    };
    let started = std::time::Instant::now();
    let passed = Points.verdict("wings", &recording).passed();
    let took = started.elapsed();
    assert!(passed);
    // Generous for an unoptimised test build on a busy runner; a release
    // build takes about a millisecond.
    assert!(took < std::time::Duration::from_millis(250), "{took:?}");
}
