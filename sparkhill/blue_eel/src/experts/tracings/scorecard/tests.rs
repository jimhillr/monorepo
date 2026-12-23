//! The scorecard on given counts, rendered with SSR, and the wire copy
//! read against the Worker's file.

use dioxus::prelude::*;

use super::wire::{Agreement, PATH, Row, Scorecard};
use super::{ScorecardView, ScorecardViewProps, enough_words, versions};

/// The Worker's file of the JSON both sides use.
const WIRE: &str = include_str!("../../../../../blue_eel_manage_worker/tests/scorecard-wire.json");

fn wire() -> Scorecard {
    serde_json::from_str(WIRE).unwrap_or_else(|e| panic!("tests/scorecard-wire.json: {e}"))
}

fn html(scorecard: Option<Result<Scorecard, String>>) -> String {
    let mut dom = VirtualDom::new_with_props(ScorecardView, ScorecardViewProps { scorecard });
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom).replace("&#39;", "'")
}

fn row(expression: &str, right: u32, wrong: u32) -> Row {
    Row {
        version: "v2".to_owned(),
        aligned: false,
        expression: expression.to_owned(),
        right,
        wrong,
        points: Agreement::default(),
        curves: Agreement::default(),
    }
}

#[test]
fn the_app_reads_the_workers_wire_file() {
    assert_eq!(PATH, "/api/tracings/scorecard");
    let wire = wire();
    assert_eq!((wire.rows.len(), wire.waiting), (3, 0));
    assert_eq!(wire.rows[1].curves.agreed, 10);
}

#[test]
fn each_version_has_its_table_the_newest_first() {
    let html = html(Some(Ok(wire())));
    let v2 = html.find("Traced over v2 (ideal)");
    let v1 = html.find("Traced over v1 (rigid) aligned");
    assert!(v2.is_some() && v2 < v1, "{html}");
    assert!(html.contains("11 (7 right, 4 wrong)"), "{html}");
    // v2's a and b together: 13 tracings, points agrees with 7.
    let all = r#"<th scope="row">All</th><td>13</td><td>7</td><td>4</td><td>2</td><td>12</td><td>1</td><td>0</td>"#;
    assert!(html.contains(all), "{html}");
    assert!(html.contains("1 of 52 letters has enough tracings: a."));
    assert!(html.contains("Needs 8 more"));
    assert!(!html.contains("waiting to be scored"));
}

#[test]
fn a_letter_has_enough_with_ten_some_right_and_some_wrong() {
    assert_eq!(row("a", 9, 1).needs(), "Enough");
    assert_eq!(row("a", 8, 1).needs(), "Needs 1 more");
    assert_eq!(row("a", 12, 0).needs(), "Needs some drawn wrong");
    assert_eq!(row("a", 0, 12).needs(), "Needs some drawn right");
    // A word is scored, but isn't one of the 52 letters.
    let rows = [row("a", 5, 5), row("b", 5, 5), row("cat", 5, 5)];
    assert_eq!(
        enough_words(&rows),
        "2 of 52 letters have enough tracings: a b."
    );
    assert_eq!(
        enough_words(&[row("a", 1, 0)]),
        "0 of 52 letters have enough tracings."
    );
}

#[test]
fn aligned_letters_are_their_own_version() {
    let aligned = Row {
        aligned: true,
        ..row("a", 1, 0)
    };
    let names: Vec<String> = versions(vec![row("a", 1, 0), aligned])
        .into_iter()
        .map(|v| v.name)
        .collect();
    assert_eq!(names, ["v2 (ideal) aligned", "v2 (ideal)"]);
}

#[test]
fn it_says_when_it_loads_fails_waits_or_has_nothing() {
    assert!(html(None).contains("Scoring the tracings…"));
    let failed = html(Some(Err("Try again in a minute.".to_owned())));
    assert!(failed.contains(r#"role="alert""#) && failed.contains("Try again in a minute."));
    let empty = Scorecard {
        rows: vec![],
        waiting: 0,
    };
    assert!(html(Some(Ok(empty))).contains("Nothing to score yet."));
    let waiting = Scorecard {
        waiting: 4,
        ..wire()
    };
    assert!(html(Some(Ok(waiting))).contains("4 more tracings are waiting to be scored."));
}
