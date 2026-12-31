//! Ask to join and the agreement, drawn on the server.

use dioxus::prelude::*;

use super::status;
use super::view::{AgreementView, AskView};
use super::wire::{Action, MyRequest};
use crate::components::age::Age;

const DEC_12_2026: u64 = 1_797_033_600;

#[component]
fn AskHarness(
    request: Option<Result<MyRequest, String>>,
    error: Option<String>,
    #[props(default = true)] answered: bool,
) -> Element {
    // They said what year they were born on the way here, or didn't.
    use_context_provider(|| {
        if answered {
            Age::born_in(1980)
        } else {
            Age::default()
        }
    });
    rsx! {
        AskView {
            request,
            email: Some("pat@example.com".to_owned()),
            error,
            sending: false,
            on_ask: |_: Action| {},
        }
    }
}

#[component]
fn AgreeHarness(changed: bool) -> Element {
    rsx! { AgreementView { changed, error: None, sending: false, on_agree: |()| {} } }
}

fn ask(request: Option<Result<MyRequest, String>>, error: Option<&str>) -> String {
    let mut dom = VirtualDom::new_with_props(
        AskHarness,
        AskHarnessProps {
            request,
            error: error.map(str::to_owned),
            answered: true,
        },
    );
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom).replace("&#39;", "'")
}

/// Someone whose account was made in another app is asked their age before
/// they can write about themselves.
#[test]
fn the_age_question_comes_before_the_note() {
    let mut dom = VirtualDom::new_with_props(
        AskHarness,
        AskHarnessProps {
            request: Some(Ok(MyRequest::None)),
            error: None,
            answered: false,
        },
    );
    dom.rebuild_in_place();
    let html = dioxus_ssr::render(&dom);
    assert!(html.contains("What year were you born?"), "{html}");
    assert!(!html.contains("<textarea"), "{html}");
}

#[test]
fn a_first_visit_says_blue_eel_appoints_its_experts_and_takes_a_note() {
    let html = ask(Some(Ok(MyRequest::None)), None);
    assert!(html.contains(">Ask to join</h1>"));
    assert!(html.contains("Blue Eel appoints its experts"));
    assert!(html.contains("About you"));
    assert!(html.contains("maxlength=\"500\""));
    assert!(html.contains("What should they call you?"));
    assert!(
        html.contains(
            "Blue Eel's admin sees it, and pat@example.com, the email you signed in with."
        )
    );
    assert!(html.contains(">Ask to join</button>"));
    assert!(!html.contains("Waiting"));
}

#[test]
fn a_waiting_request_shows_its_state_and_note_and_no_form() {
    let html = ask(
        Some(Ok(MyRequest::Waiting {
            asked_at: DEC_12_2026,
            note: "Reading specialist <i>K-2</i>".into(),
        })),
        None,
    );
    assert!(
        html.contains("<strong>Waiting</strong> since Dec 12, 2026"),
        "{html}"
    );
    assert!(
        html.contains("Reading specialist &#60;i&#62;K-2&#60;/i&#62;"),
        "{html}"
    );
    assert!(!html.contains("<textarea"));
}

#[test]
fn a_declined_request_says_not_this_time_and_may_ask_again() {
    let html = ask(
        Some(Ok(MyRequest::Declined {
            declined_at: DEC_12_2026,
        })),
        None,
    );
    assert!(
        html.contains("<strong>Not this time</strong> on Dec 12, 2026"),
        "{html}"
    );
    assert!(html.contains("ask again"));
    assert!(html.contains("<textarea"));
}

#[test]
fn every_state_has_a_word_but_none() {
    assert_eq!(status(&MyRequest::None), None);
    assert_eq!(
        status(&MyRequest::Approved { agreed: false }),
        Some("Approved")
    );
    let html = ask(Some(Ok(MyRequest::Approved { agreed: true })), None);
    assert!(html.contains("<strong>Approved</strong>"));
}

#[test]
fn loading_and_failures_are_said_once_with_one_h1() {
    for (request, error, words) in [
        (None, None, "Loading your request"),
        (
            Some(Err("The server is down.".to_owned())),
            None,
            "The server is down.",
        ),
        (
            Some(Ok(MyRequest::None)),
            Some("Keep the note under 500 characters."),
            "Keep the note",
        ),
    ] {
        let html = ask(request, error);
        assert!(html.contains(words), "{html}");
        assert_eq!(html.matches("<h1").count(), 1);
    }
}

fn agreement(changed: bool) -> String {
    let mut dom = VirtualDom::new_with_props(AgreeHarness, AgreeHarnessProps { changed });
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom).replace("&#39;", "'")
}

#[test]
fn an_expert_who_agreed_before_reads_what_changed_and_agrees_again() {
    let html = agreement(true);
    assert!(
        html.contains(">The expert agreement changed</h1>"),
        "{html}"
    );
    assert!(html.contains(crate::experts::agreement::CHANGED), "{html}");
    assert!(html.contains("As one of Blue Eel's domain experts, you agree that:"));
    assert!(html.contains(">I agree</button>"));
    assert!(!html.contains("Welcome, expert") && !html.contains("Start here"));
    assert_eq!(html.matches("<h1").count(), 1);
}

#[test]
fn the_agreement_comes_with_one_button() {
    let html = agreement(false);
    assert!(html.contains("<strong>Approved</strong>"));
    assert!(html.contains("As one of Blue Eel's domain experts, you agree that:"));
    assert!(html.contains(">I agree</button>"));
    assert!(html.contains("Then Start here opens: the three things that help Blue Eel most."));
    assert_eq!(html.matches("<h1").count(), 1);
}

#[test]
fn actions_read_as_the_worker_takes_them() {
    assert_eq!(
        serde_json::to_string(&Action::Ask {
            note: "Hi".into(),
            name: String::new()
        })
        .unwrap(),
        r#"{"action":"ask","note":"Hi"}"#
    );
    assert_eq!(
        serde_json::to_string(&Action::Ask {
            note: "Hi".into(),
            name: "Pat".into()
        })
        .unwrap(),
        r#"{"action":"ask","note":"Hi","name":"Pat"}"#
    );
    assert_eq!(
        serde_json::to_string(&Action::Agree { version: 2 }).unwrap(),
        r#"{"action":"agree","version":2}"#
    );
    let waiting: MyRequest =
        serde_json::from_str(r#"{"state":"waiting","asked_at":5,"note":"x"}"#).unwrap();
    assert_eq!(
        waiting,
        MyRequest::Waiting {
            asked_at: 5,
            note: "x".into()
        }
    );
}
