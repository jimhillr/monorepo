//! The Learners page on given learners, rendered with SSR.

use dioxus::prelude::*;

use super::view::LearnersList;
use super::wire::{LearnersAction, LearnersPage, TracingsPage};

/// The Worker's file of the JSON both sides use.
const WIRE: &str = include_str!("../../../../blue_eel_manage_worker/tests/learners-wire.json");

#[derive(serde::Deserialize)]
struct Wire {
    page: LearnersPage,
    action: LearnersAction,
    tracings: TracingsPage,
}

fn wire() -> Wire {
    match serde_json::from_str(WIRE) {
        Ok(wire) => wire,
        Err(error) => panic!("tests/learners-wire.json: {error}"),
    }
}

#[component]
fn Harness(page: LearnersPage, drawings: Option<Result<TracingsPage, String>>) -> Element {
    rsx! { LearnersList { page, drawings, on_show: |_| {} } }
}

fn render(page: LearnersPage, drawings: Option<Result<TracingsPage, String>>) -> String {
    let mut dom = VirtualDom::new_with_props(Harness, HarnessProps { page, drawings });
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom).replace("&#39;", "'")
}

#[test]
fn the_wire_file_reads_as_the_apps_types() {
    let wire = wire();
    assert_eq!(wire.page.learners.len(), 1);
    assert!(matches!(wire.action, LearnersAction::Tracings { .. }));
    assert_eq!(wire.tracings.tracings.len(), 1);
}

#[test]
fn a_learner_shows_by_code_with_their_progress() {
    let html = render(wire().page, None);
    assert!(html.contains("Learner 9f86-d081"));
    assert!(html.contains(">cat</th>") && html.contains(">a</th>"));
    assert!(html.contains("<td>5</td><td>3</td>"));
    assert!(html.contains(">Show drawings</button>"));
    assert!(!html.contains("<svg"), "drawings only when asked");
}

#[test]
fn drawings_are_lines_and_strokes_only() {
    let wire = wire();
    let html = render(wire.page, Some(Ok(wire.tracings)));
    assert!(html.contains("<svg"));
    assert!(html.contains("polyline"));
    assert!(html.contains("a, passed"));
    assert!(!html.contains("<script") && !html.contains("onload"));
}

#[test]
fn nobody_shares_yet_says_how_to_ask() {
    let html = render(LearnersPage { learners: vec![] }, None);
    assert!(html.contains("No learner shares with you yet"));
    assert!(html.contains("Share with an expert"));
}
