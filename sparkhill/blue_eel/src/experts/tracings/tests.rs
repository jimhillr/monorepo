//! The Tracings page's parts on given tracings, rendered with SSR, and the
//! wire copy read against the Worker's file.

use dioxus::prelude::*;

use super::view::{Results, ResultsProps, TracingsList, TracingsListProps, UploadForm};
use super::wire::{FileResult, Outcome, State, TracingsPage, Upload};

/// The Worker's file of the JSON both sides use.
const WIRE: &str = include_str!("../../../../blue_eel_manage_worker/tests/tracings-wire.json");

#[derive(serde::Deserialize)]
struct Wire {
    upload: Upload,
    page: TracingsPage,
}

fn wire() -> Wire {
    serde_json::from_str(WIRE).unwrap_or_else(|e| panic!("tests/tracings-wire.json: {e}"))
}

fn render<P: Clone + 'static>(component: fn(P) -> Element, props: P) -> String {
    let mut dom = VirtualDom::new_with_props(component, props);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom).replace("&#39;", "'")
}

#[test]
fn the_app_reads_the_workers_wire_file() {
    let wire = wire();
    assert_eq!(
        wire.upload.files[0].name,
        "blue-eel-a-right-1765780000000.json"
    );
    assert_eq!(wire.page.tracings.len(), 2);
    assert_eq!(wire.page.tracings[0].state, State::TakenUp);
    assert_eq!(wire.page.results[2].outcome, Outcome::AlreadyThere);
}

#[test]
fn the_list_shows_letters_label_version_and_where_each_stands() {
    let html = render(
        TracingsList,
        TracingsListProps {
            tracings: wire().page.tracings,
        },
    );
    assert!(html.contains("cat"));
    assert!(html.contains("Wrong: order"));
    assert!(html.contains("v2 (ideal)"), "{html}");
    assert!(html.contains("v1 (rigid) aligned"), "{html}");
    assert!(html.contains("(yours)"));
    assert!(html.contains("Not yet") && html.contains("Yes"));
    let empty = render(TracingsList, TracingsListProps { tracings: vec![] });
    assert!(empty.contains("No tracings uploaded yet."));
}

#[test]
fn the_form_says_adults_only_with_no_names() {
    #[component]
    fn Harness() -> Element {
        rsx! { UploadForm { busy: false, on_pick: |_| {} } }
    }
    let mut dom = VirtualDom::new(Harness);
    dom.rebuild_in_place();
    let html = dioxus_ssr::render(&dom).replace("&#39;", "'");
    assert!(html.contains("Adults' tracings only, with no names."));
    assert!(html.contains("never a child's"));
    assert!(html.contains(r#"type="file""#) && html.contains("multiple"));
    assert!(!html.contains("github"));
}

#[test]
fn each_file_says_what_became_of_it() {
    let html = render(
        Results,
        ResultsProps {
            results: wire().page.results,
        },
    );
    assert!(html.contains("1 tracing saved."));
    assert!(html.contains("named.json: not saved. It holds something a tracing file doesn't."));
    assert!(html.contains("copy.json: already uploaded"));
    let refused = vec![FileResult {
        name: "x.json".into(),
        outcome: Outcome::Refused,
        why: None,
    }];
    let html = render(Results, ResultsProps { results: refused });
    assert!(html.contains("Nothing was saved."));
    assert_eq!(render(Results, ResultsProps { results: vec![] }), "");
}
