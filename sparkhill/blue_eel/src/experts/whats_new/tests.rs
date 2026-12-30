//! The counts and the admin's line, and the JSON both sides use. The marks
//! in the lists are tested with their lists.

use dioxus::prelude::*;

use super::wire::{News, Opened, PATH};
use super::{AdminNewsLine, counts_for};
use crate::account::Role;
use crate::account::tests::holding;
use crate::actor::View;

/// The Worker's file of the JSON both sides use.
const WIRE: &str = include_str!("../../../../blue_eel_manage_worker/tests/whats-new-wire.json");

const NEWS: News = News {
    questions: 2,
    feedback: 1,
    answers: 3,
    notes: 1,
};

#[test]
fn the_wire_types_match_the_workers_file() {
    #[derive(serde::Deserialize)]
    struct Wire {
        opened: Opened,
        news: News,
    }
    let file: serde_json::Value = match serde_json::from_str(WIRE) {
        Ok(file) => file,
        Err(error) => panic!("tests/whats-new-wire.json: {error}"),
    };
    let wire: Wire = match serde_json::from_value(file.clone()) {
        Ok(wire) => wire,
        Err(error) => panic!("tests/whats-new-wire.json: {error}"),
    };
    assert_eq!(wire.news, NEWS);
    assert_eq!(serde_json::json!(wire.news), file["news"]);
    assert_eq!(serde_json::json!(wire.opened), file["opened"]);
    assert_eq!(PATH, "/api/whats-new");
}

#[test]
fn the_apps_wire_types_are_the_workers() {
    let body = |file: &'static str| file.split_once("use serde").map(|(_, b)| b);
    assert_eq!(
        body(include_str!("wire.rs")),
        body(include_str!(
            "../../../../blue_eel_manage_worker/src/whats_new/wire.rs"
        )),
        "copy ../blue_eel_manage_worker/src/whats_new/wire.rs below its doc comment"
    );
}

#[test]
fn only_questions_and_feedback_say_what_is_new() {
    for &view in View::ALL {
        let expected = match view {
            View::Questions => Some("2 new".to_owned()),
            View::Feedback => Some("1 new".to_owned()),
            _ => None,
        };
        assert_eq!(NEWS.beside(view), expected, "{view:?}");
        assert_eq!(News::default().beside(view), None, "{view:?}");
    }
}

#[test]
fn the_admins_line_names_only_what_waits() {
    let line = |answers, notes| {
        News {
            answers,
            notes,
            ..NEWS
        }
        .for_admin()
    };
    assert_eq!(
        line(3, 1).as_deref(),
        Some("3 new answers and 1 new note since you last looked.")
    );
    assert_eq!(
        line(0, 2).as_deref(),
        Some("2 new notes since you last looked.")
    );
    assert_eq!(
        line(1, 0).as_deref(),
        Some("1 new answer since you last looked.")
    );
    assert_eq!(line(0, 0), None);
}

#[test]
fn the_admins_line_shows_only_when_something_waits() {
    let html = |news| {
        let mut dom = VirtualDom::new_with_props(AdminNewsLine, super::AdminNewsLineProps { news });
        dom.rebuild_in_place();
        dioxus_ssr::render(&dom)
    };
    assert!(html(NEWS).contains("3 new answers and 1 new note"));
    assert!(!html(News::default()).contains("since you last looked"));
}

#[test]
fn an_answer_that_comes_after_a_sign_out_marks_nobody_else() {
    let mut account = Some(holding(&[Role::Expert]));
    let token = account
        .as_ref()
        .map(|a| a.token.0.clone())
        .unwrap_or_default();
    assert!(super::still(&mut account, &token).is_some());
    assert!(super::still(&mut account, "someone else's").is_none());
    assert!(super::still(&mut None, &token).is_none());
}

#[test]
fn news_is_read_for_an_expert_past_the_agreement_and_the_admin() {
    assert!(counts_for(&holding(&[Role::Admin])));
    assert!(counts_for(&holding(&[Role::Expert, Role::Guardian])));
    assert!(!counts_for(&holding(&[Role::Guardian])));
    let mut new = holding(&[Role::Expert]);
    new.waiting.expert_agreement = true;
    assert!(!counts_for(&new));
}
