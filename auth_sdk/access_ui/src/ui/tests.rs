//! The page drawn on the server: what a non-engineer admin reads, and
//! what it never shows.

mod wired;

use dioxus::prelude::*;

use super::client::{read, read_request};
use super::{
    NoAccessView, Notice, PeopleAndAccessView, RequestState, WaitingNotice, WaitingNoticeProps,
    done_text,
};
use crate::wire::{AccessPage, Action, HistoryLine, LevelView, MyRequest, PersonView, RequestView};

pub(super) const DEC_12_2026: u64 = 1_797_033_600;

pub(super) fn sample() -> AccessPage {
    AccessPage {
        levels: vec![
            LevelView {
                relation: "domain_expert".into(),
                name: "Domain expert".into(),
                description: "Reviews the lettering.".into(),
            },
            LevelView {
                relation: "reviewer".into(),
                name: "Reviewer".into(),
                description: "Reads the feedback.".into(),
            },
        ],
        requests: vec![RequestView {
            sub: "auth0|bob".into(),
            name: Some("Bob".into()),
            email: "bob@example.com".into(),
            requested_at: DEC_12_2026,
            note: "I teach phonics <b>daily</b>.".into(),
        }],
        people: vec![PersonView {
            sub: "auth0|ann".into(),
            label: Some("Ann, therapist".into()),
            email: None,
            relation: "domain_expert".into(),
            appointed_at: DEC_12_2026,
        }],
        history: vec![HistoryLine {
            id: 1,
            at: DEC_12_2026,
            text: "The admin gave Ann, therapist the Domain expert level.".into(),
        }],
        admins_in_app: false,
        labels: true,
        admin_changes: vec![],
        no_longer_admin: false,
    }
}

#[component]
fn Harness(page: AccessPage, notice: Option<Notice>) -> Element {
    rsx! { PeopleAndAccessView { page, busy: false, notice, on_action: |_| {} } }
}

pub(super) fn render(page: AccessPage, notice: Option<Notice>) -> String {
    let mut dom = VirtualDom::new_with_props(Harness, HarnessProps { page, notice });
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom).replace("&#39;", "'")
}

/// The text a person reads: the HTML without its tags and attributes.
pub(super) fn text(html: &str) -> String {
    let mut out = String::new();
    let mut in_tag = false;
    for c in html.chars() {
        match c {
            '<' => in_tag = true,
            '>' => {
                in_tag = false;
                out.push(' ');
            }
            c if !in_tag => out.push(c),
            _ => {}
        }
    }
    out
}

#[test]
fn auth_001_the_page_shows_requests_people_levels_and_history() {
    let html = render(sample(), None);
    let words = text(&html);
    for expected in [
        "People and access",
        "Asking for access",
        "bob@example.com",
        "Says they are Bob",
        "Asked on Dec 12, 2026",
        "What to call bob@example.com",
        "erases their email and name once you answer",
        "Approve",
        "Decline",
        "People with access",
        "The admin",
        "Set in the repo, so it can't be changed here.",
        "Ann, therapist",
        "Rename",
        "Since Dec 12, 2026",
        "Remove",
        "What each level can do",
        "Reviews the lettering.",
        "History",
        "The admin gave Ann, therapist the Domain expert level.",
    ] {
        assert!(words.contains(expected), "missing {expected:?} in {words}");
    }
}

#[test]
fn a_requests_note_shows_as_text_beside_it() {
    let html = render(sample(), None);
    assert!(
        html.contains("I teach phonics &#60;b&#62;daily&#60;/b&#62;."),
        "{html}"
    );
    assert!(!html.contains("<b>daily"));
    let mut without = sample();
    without.requests[0].note.clear();
    assert!(!render(without, None).contains("access-request-note"));
    // An app that keeps no note sends none, and an old answer still reads.
    let old = r#"{"sub":"auth0|bob","email":"bob@example.com","requested_at":1}"#;
    let view: RequestView = serde_json::from_str(old).unwrap();
    assert_eq!(view.note, "");
    assert!(!serde_json::to_string(&view).unwrap().contains("note"));
}

#[test]
fn auth_001_account_ids_and_relation_names_are_never_shown() {
    let words = text(&render(sample(), None));
    assert!(!words.contains("auth0|"), "{words}");
    assert!(!words.contains("domain_expert"), "{words}");
}

#[test]
fn auth_001_each_level_choice_is_labeled_for_screen_readers() {
    let html = render(sample(), None);
    assert!(
        html.contains(r#"aria-label="Level for bob@example.com""#),
        "{html}"
    );
    assert!(
        html.contains(r#"aria-label="Level for Ann, therapist""#),
        "{html}"
    );
}

#[test]
fn auth_003_nothing_links_to_a_forge_or_off_the_app() {
    let html = render(sample(), Some(Notice::Done("Done.".into())));
    let none = no_access(Some("bob@example.com"), RequestState::NotAsked);
    for page in [&html, &none] {
        assert!(!page.to_lowercase().contains("github"), "{page}");
        assert!(!page.to_lowercase().contains("gitlab"), "{page}");
        assert!(!page.contains("href=\"http"), "{page}");
    }
}

#[test]
fn empty_lists_say_so() {
    let page = AccessPage {
        requests: vec![],
        people: vec![],
        history: vec![],
        ..sample()
    };
    let words = text(&render(page, None));
    assert!(words.contains("Nobody is waiting."));
    assert!(words.contains("Nobody else has access yet."));
    assert!(words.contains("No changes yet."));
}

#[test]
fn notices_are_announced() {
    let done = render(sample(), Some(Notice::Done("Bob now has access.".into())));
    assert!(done.contains(r#"role="status""#) && done.contains("Bob now has access."));
    let failed = render(sample(), Some(Notice::Failed("Try again.".into())));
    assert!(failed.contains(r#"role="alert""#) && failed.contains("Try again."));
}

#[test]
fn a_level_the_file_dropped_still_shows() {
    let mut page = sample();
    page.people[0].relation = "old_level".into();
    let words = text(&render(page, None));
    assert!(words.contains("old_level (no longer a level)"), "{words}");
}

#[test]
fn auth_001_notices_name_the_person_and_the_level() {
    let page = sample();
    let approve = Action::Approve {
        sub: "auth0|bob".into(),
        relation: "reviewer".into(),
        label: "Bob, teacher".into(),
    };
    assert_eq!(
        done_text(&page, &approve),
        "Bob, teacher now has access as Reviewer."
    );
    let name = |label: &str| Action::SetLabel {
        sub: "auth0|ann".into(),
        label: label.into(),
    };
    assert_eq!(
        done_text(&page, &name("Ann")),
        "Saved. They're called Ann now."
    );
    assert_eq!(
        done_text(&page, &name("")),
        "Saved. They go by their level now."
    );
    let change = Action::ChangeLevel {
        sub: "auth0|ann".into(),
        relation: "reviewer".into(),
    };
    assert_eq!(done_text(&page, &change), "Ann, therapist is now Reviewer.");
    let remove = Action::Remove {
        sub: "auth0|ann".into(),
    };
    assert!(done_text(&page, &remove).starts_with("Removed Ann, therapist's access."));
    let decline = Action::Decline {
        sub: "auth0|bob".into(),
    };
    assert!(done_text(&page, &decline).starts_with("Declined bob@example.com's request."));
}

#[component]
fn NoAccessHarness(
    email: Option<String>,
    account_id: Option<String>,
    state: RequestState,
) -> Element {
    rsx! { NoAccessView { app: "Blue Eel", email, account_id, state, on_ask: |_| {} } }
}

fn no_access(email: Option<&str>, state: RequestState) -> String {
    no_access_for(email, None, state)
}

fn no_access_for(email: Option<&str>, account_id: Option<&str>, state: RequestState) -> String {
    let mut dom = VirtualDom::new_with_props(
        NoAccessHarness,
        NoAccessHarnessProps {
            email: email.map(str::to_owned),
            account_id: account_id.map(str::to_owned),
            state,
        },
    );
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom).replace("&#39;", "'")
}

#[test]
fn auth_004_no_access_says_so_generically_and_offers_a_button() {
    let html = no_access(Some("bob@example.com"), RequestState::NotAsked);
    let words = text(&html);
    assert!(
        words.contains("You don't have access to these pages"),
        "{words}"
    );
    assert!(
        words.contains("hasn't been given access to Blue Eel's admin pages"),
        "{words}"
    );
    assert!(words.contains("bob@example.com"), "{words}");
    assert!(words.contains("What should they call you?"), "{words}");
    assert!(
        words.contains("Both are erased once they answer"),
        "{words}"
    );
    assert!(html.contains(">Request access</button>"), "{html}");
    assert!(
        !words.contains("account ID"),
        "not until the Worker says it"
    );
    let without = text(&no_access(None, RequestState::NotAsked));
    assert!(
        without.contains("your name and the email you signed in with."),
        "{without}"
    );
}

#[test]
fn auth_010_no_access_shows_them_their_own_account_id() {
    for state in [RequestState::NotAsked, RequestState::Asked(DEC_12_2026)] {
        let html = no_access_for(None, Some("auth0|<b>"), state);
        assert!(html.contains("auth0|&#60;b&#62;</code>"), "{html}");
        assert!(text(&html).contains("Your account ID is"), "{html}");
    }
}

#[test]
fn auth_004_after_asking_they_learn_the_admin_will_see_it() {
    let words = text(&no_access(None, RequestState::Asked(DEC_12_2026)));
    assert!(words.contains("Request sent on Dec 12, 2026."), "{words}");
    assert!(
        words.contains("Blue Eel's admin will see it in the app."),
        "{words}"
    );
    assert!(words.contains("reload this page"), "{words}");
    assert!(words.contains("deleted after 30 days"), "{words}");
    assert!(!words.contains("Request access"), "{words}");
}

#[test]
fn auth_004_the_button_waits_while_checking_or_sending_and_retries_after_a_failure() {
    for state in [RequestState::Checking, RequestState::Sending] {
        let html = no_access(None, state.clone());
        assert!(html.contains("disabled"), "{state:?}: {html}");
        assert!(html.contains("Sending…") || html.contains(r#"aria-busy="true""#));
    }
    let failed = no_access(None, RequestState::Failed("Try again.".into()));
    assert!(failed.contains(r#"role="alert""#) && failed.contains("Try again."));
    assert!(failed.contains(">Request access</button>"), "{failed}");
}

#[test]
fn auth_004_the_request_routes_answers_become_plain_sentences() {
    assert_eq!(
        read_request(200, r#"{"requested_at":5}"#),
        Ok(MyRequest {
            requested_at: Some(5),
            account_id: String::new(),
        })
    );
    assert_eq!(
        read_request(409, r#"{"error":"you already have access"}"#),
        Err("You already have access. Reload the page.".into())
    );
    assert_eq!(
        read_request(400, r#"{"error":"ask the admin directly"}"#),
        Err("Ask the admin directly.".into())
    );
    assert!(read_request(401, "").unwrap_err().contains("sign in again"));
    assert!(read_request(500, "").unwrap_err().contains("Try again"));
}

#[test]
fn auth_005_the_admin_sees_a_notice_only_while_people_are_waiting() {
    let render_notice = |waiting| {
        let mut dom = VirtualDom::new_with_props(WaitingNotice, WaitingNoticeProps { waiting });
        dom.rebuild_in_place();
        dioxus_ssr::render(&dom)
    };
    assert!(!render_notice(0).contains("asking"));
    let two = render_notice(2);
    assert!(two.contains("2 people are asking for access."), "{two}");
    assert!(two.contains(r#"role="status""#), "{two}");
}

#[test]
fn auth_002_the_servers_answers_become_plain_sentences() {
    let page = serde_json::to_string(&sample()).unwrap();
    assert_eq!(read(200, &page), Ok(sample()));
    assert!(read(200, "not json").is_err());
    assert_eq!(
        read(
            403,
            r#"{"error":"only the admin can change who has access"}"#
        ),
        Err("Only the admin can see who has access.".into())
    );
    assert_eq!(
        read(400, r#"{"error":"they have no level here"}"#),
        Err("They have no level here.".into())
    );
    assert!(read(401, "").unwrap_err().contains("sign in again"));
    assert!(read(503, "oops").unwrap_err().contains("Try again"));
    assert!(read(500, "").unwrap_err().contains("Try again"));
}
