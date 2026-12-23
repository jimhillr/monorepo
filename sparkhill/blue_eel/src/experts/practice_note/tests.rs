//! The note box on given questions, rendered with SSR, and what it sends.

use super::*;
use crate::experts::access::tests::token;

fn expert(agreement: bool) -> Option<Access> {
    Some(Access::Expert {
        name: "Ana".into(),
        admin: false,
        waiting: 0,
        agreement,
        token: token(),
    })
}

#[test]
fn only_an_expert_trying_the_lab_with_no_learner_session_may_leave_a_note() {
    assert!(offered(expert(false), true, false).is_some());
    assert!(offered(expert(false), true, true).is_none(), "a session");
    assert!(offered(expert(false), false, false).is_none(), "no lab");
    assert!(offered(expert(true), true, false).is_none(), "agreement");
    let stranger = Access::NotAppointed {
        email: None,
        token: token(),
    };
    for access in [None, Some(Access::SignedOut), Some(stranger)] {
        assert!(offered(access, true, false).is_none());
    }
}

#[test]
fn a_typed_word_is_never_named() {
    for course in ["a", "Q", "hi", "have", "fun"] {
        assert_eq!(shown(Some(course)).as_deref(), Some(course));
    }
    for typed in ["Zoe", "zoe", "Have", "", "é"] {
        assert_eq!(shown(Some(typed)), None, "{typed}");
    }
    assert_eq!(shown(None), None);
}

#[test]
fn the_courses_words_are_the_words_a_note_may_name() {
    let course: Vec<&str> = crate::state::DEFAULT_WORD_SEQUENCES
        .iter()
        .flat_map(|s| s.iter().copied())
        .collect();
    assert_eq!(course, COURSE_WORDS);
}

#[test]
fn the_device_is_a_band_and_what_drew() {
    assert_eq!(
        device(r#"{"width":390,"input":"touch"}"#),
        (Width::Narrow, Input::Touch)
    );
    assert_eq!(
        device(r#"{"width":600,"input":"pen"}"#),
        (Width::Medium, Input::Pen)
    );
    assert_eq!(
        device(r#"{"width":1024,"input":""}"#),
        (Width::Wide, Input::Mouse)
    );
    assert_eq!(device(""), (Width::Wide, Input::Mouse));
}

#[test]
fn a_note_carries_the_setup_and_nothing_else() {
    let setup = Setup::default()
        .with("letters", "v1")
        .with("live-feedback", "on");
    let sent = practice(&setup, shown(Some("b")), (Width::Narrow, Input::Touch));
    assert_eq!(
        serde_json::to_string(&sent).unwrap_or_default(),
        r#"{"modes":{"letters":"v1","live-feedback":"on"},"on_screen":"b","width":"narrow","input":"touch"}"#
    );
    let words = crate::experts::feedback::setup_words(&sent);
    assert_eq!(
        words,
        [
            "On screen: b",
            "Lettering version v1 (rigid)",
            "While drawing: on",
            "Narrow screen (under 600 px), touch",
        ]
    );
}

#[test]
fn only_open_questions_a_practice_can_answer_are_offered() {
    #[derive(serde::Deserialize)]
    struct Wire {
        page: questions::QuestionsPage,
    }
    let wire: Result<Wire, _> = serde_json::from_str(include_str!(
        "../../../../blue_eel_manage_worker/tests/questions-wire.json"
    ));
    let ids: Vec<String> = wire
        .map(|w| answerable(w.page))
        .unwrap_or_default()
        .into_iter()
        .map(|q| q.id)
        .collect();
    // Not the one on the letters, nor the closed one.
    assert_eq!(ids, ["live-feedback-and-hints"]);
}

#[test]
fn a_long_question_is_cut_at_a_word() {
    assert_eq!(short("Why?"), "Why?");
    let long = "Try the new check with marking while drawing on, and miss a letter on purpose.";
    assert_eq!(
        short(long),
        "Try the new check with marking while drawing on, and miss a letter on…"
    );
}

#[component]
fn Harness(on_screen: Option<String>, typed: bool) -> Element {
    let draft = use_signal(String::new);
    rsx! {
        PracticeNote { name: "Ana", token: token(), on_screen, on_screen_typed: typed, draft }
    }
}

#[test]
fn the_box_says_what_it_never_sends() {
    let render = |typed| {
        let mut dom = VirtualDom::new_with_props(
            Harness,
            HarnessProps {
                on_screen: None,
                typed,
            },
        );
        dom.rebuild_in_place();
        dioxus_ssr::render(&dom).replace("&#39;", "'")
    };
    let html = render(false);
    for tag in PRACTICE_TAGS {
        assert!(html.contains(tag), "{tag}");
    }
    assert!(html.contains("Your tracing is never sent. Never write about a learner here."));
    assert!(html.contains("Signed as Ana"));
    assert!(!html.contains("isn't sent"));
    assert!(render(true).contains("The word on screen isn't sent"));
}
