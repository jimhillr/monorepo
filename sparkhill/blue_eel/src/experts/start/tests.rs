//! The Start here page on given progress, rendered with SSR.

use dioxus::prelude::*;

use super::view::StartView;
use super::wire::{Letters, Progress, Questions, Tracings};
use super::{HIDDEN_KEY, Standing, letters, load_js, questions, show_js, shown, tracings};

/// The Worker's file of the JSON both sides use.
const WIRE: &str = include_str!("../../../../blue_eel_manage_worker/tests/start-wire.json");

fn progress(answered: u32, notes: u32, uploaded: u32, letters_done: u32) -> Progress {
    Progress {
        questions: Questions { open: 3, answered },
        letters: Letters {
            version: "v2".into(),
            notes,
        },
        tracings: Tracings {
            uploaded,
            letters_done,
            letters: 52,
        },
    }
}

#[component]
fn Harness(progress: Option<Result<Progress, String>>, in_left_bar: Option<bool>) -> Element {
    rsx! { StartView { progress, in_left_bar, on_open: |_| {}, on_show: |_| {} } }
}

fn render(progress: Option<Result<Progress, String>>, in_left_bar: Option<bool>) -> String {
    let props = HarnessProps {
        progress,
        in_left_bar,
    };
    let mut dom = VirtualDom::new_with_props(Harness, props);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom).replace("&#39;", "'")
}

#[test]
fn the_wire_file_reads_with_the_apps_copy_of_the_types() {
    let wire: Progress = match serde_json::from_str(WIRE) {
        Ok(wire) => wire,
        Err(error) => panic!("tests/start-wire.json: {error}"),
    };
    assert_eq!(wire, progress(1, 2, 42, 3));
}

#[test]
fn the_apps_wire_types_are_the_workers() {
    let body = |file: &'static str| file.split_once("use serde").map(|(_, b)| b);
    assert_eq!(
        body(include_str!("wire.rs")),
        body(include_str!(
            "../../../../blue_eel_manage_worker/src/start/wire.rs"
        )),
        "copy ../blue_eel_manage_worker/src/start/wire.rs below its doc comment"
    );
}

#[test]
fn a_new_expert_sees_three_steps_to_do() {
    let html = render(Some(Ok(progress(0, 0, 0, 0))), Some(true));
    assert_eq!(html.matches("<h1").count(), 1);
    assert_eq!(html.matches("<h2").count(), 3);
    assert_eq!(html.matches(">To do</span>").count(), 3, "{html}");
    for words in [
        "3 questions are open.",
        "You haven't left a note on v2 (ideal) yet.",
        "You haven't uploaded a tracing yet.",
        "about 10 times",
        ">Open the questions</button>",
        ">Open the letters</button>",
        ">Open the Practice lab</button>",
        ">Upload tracings</button>",
        ">Hide Start here</button>",
    ] {
        assert!(html.contains(words), "{words}: {html}");
    }
}

#[test]
fn each_step_says_how_far_they_got() {
    let part = progress(1, 2, 42, 3);
    assert_eq!(questions(&part).standing, Standing::Started);
    assert_eq!(
        questions(&part).words,
        "You've answered 1 of 3 open questions."
    );
    assert_eq!(letters(&part).standing, Standing::Done);
    assert_eq!(letters(&part).words, "You've left 2 notes on v2 (ideal).");
    assert_eq!(tracings(&part).standing, Standing::Started);
    assert_eq!(
        tracings(&part).words,
        "You've uploaded 42 tracings. 3 of 52 letters have 10 or more."
    );

    let all = progress(3, 1, 520, 52);
    for got in [questions(&all), letters(&all), tracings(&all)] {
        assert_eq!(got.standing, Standing::Done, "{}", got.words);
    }

    // Every question closed leaves nothing to answer.
    let mut none = progress(0, 0, 0, 0);
    none.questions.open = 0;
    assert_eq!(questions(&none).standing, Standing::Done);
    assert_eq!(questions(&none).words, "No question is open right now.");
}

#[test]
fn the_steps_are_there_while_loading_and_when_the_server_fails() {
    let loading = render(None, Some(true));
    assert!(loading.contains(r#"role="status""#));
    let failed = render(Some(Err("The server is down.".into())), Some(true));
    assert!(failed.contains(r#"role="alert""#) && failed.contains("The server is down."));
    for html in [loading, failed] {
        assert!(html.contains(">Open the questions</button>"), "{html}");
        // Nothing is said to be done or not until it is known.
        assert!(!html.contains(">To do</span>") && !html.contains(">Done</span>"));
    }
}

#[test]
fn a_hidden_page_can_be_kept_again_and_the_admin_has_nothing_to_hide() {
    let hidden = render(None, Some(false));
    assert!(hidden.contains(">Keep Start here in the left bar</button>"));
    assert!(!hidden.contains(">Hide Start here</button>"));
    let admin = render(None, None);
    assert!(!admin.contains("Hide Start here") && !admin.contains("Keep Start here"));
}

#[test]
fn hiding_is_one_word_on_this_device() {
    assert!(load_js().contains(HIDDEN_KEY));
    assert!(show_js(false).contains(r#""hidden""#));
    assert!(show_js(true).contains(HIDDEN_KEY) && !show_js(true).contains(r#""hidden""#));
    assert!(shown("") && !shown("hidden"));
}
