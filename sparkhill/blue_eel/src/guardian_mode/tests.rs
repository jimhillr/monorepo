//! Guardian mode's My learners on given pages, rendered with SSR, and the
//! JSON it shares with the Worker.

use dioxus::prelude::*;
use sparkhill_tracing::avatars::AVATARS;

use super::read;
use super::wire::{GuardianAction, GuardianPage};
use crate::components::my_learners::GuardianPanel;

/// The Worker's file of the JSON both sides use.
const WIRE: &str = include_str!("../../../blue_eel_manage_worker/tests/guardians-wire.json");

#[derive(serde::Deserialize)]
struct Wire {
    page: GuardianPage,
    actions: Vec<GuardianAction>,
    avatars: Vec<String>,
}

fn wire() -> Wire {
    match serde_json::from_str(WIRE) {
        Ok(wire) => wire,
        Err(error) => panic!("tests/guardians-wire.json: {error}"),
    }
}

#[component]
fn Harness(page: GuardianPage, error: Option<String>) -> Element {
    rsx! { GuardianPanel { page, error, busy: false, on_action: |_| {} } }
}

fn render(page: GuardianPage, error: Option<String>) -> String {
    let mut dom = VirtualDom::new_with_props(Harness, HarnessProps { page, error });
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom).replace("&#39;", "'")
}

fn newcomer() -> GuardianPage {
    let mut page = wire().page;
    page.adult = None;
    page.learners.clear();
    page.code = None;
    page
}

#[test]
fn the_wire_file_reads_as_blue_eels_types() {
    let wire = wire();
    assert_eq!(wire.page.learners.len(), 1);
    assert_eq!(wire.actions.len(), 13);
    for action in &wire.actions {
        let json = serde_json::to_string(action).unwrap_or_default();
        assert_eq!(
            serde_json::from_str::<GuardianAction>(&json).ok().as_ref(),
            Some(action)
        );
    }
}

#[test]
fn the_pictures_are_the_ones_the_worker_takes() {
    let names: Vec<&str> = AVATARS.iter().map(|a| a.name).collect();
    assert_eq!(wire().avatars, names);
}

#[test]
fn a_newcomer_reads_the_notice_then_the_neutral_question() {
    let html = render(newcomer(), None);
    assert!(html.contains("Before you start"));
    assert!(html.contains("For each learner you add: a nickname"));
    assert!(html.contains("Only if you later share"));
    assert!(html.contains("What year were you born?"));
    assert!(html.contains("never keep it"));
    assert!(!html.contains("18"), "no hint which answer passes");
    assert!(!html.contains("Add a learner"));
}

#[test]
fn a_guardian_sees_their_learners_and_forms() {
    let html = render(wire().page, None);
    assert!(html.contains("My learners"));
    assert!(html.contains("Robin"));
    assert!(html.contains("aria-label=\"Otter\""));
    assert!(html.contains("Invite another guardian"));
    assert!(html.contains("Add a learner"));
    assert!(html.contains("Please don't use a full name"));
    for a in AVATARS {
        assert!(
            html.contains(&format!("value=\"{}\"", a.name)),
            "{}",
            a.name
        );
    }
    assert!(html.contains("Join as a second guardian"));
    assert!(!html.contains("What year were you born?"));
}

#[test]
fn an_invite_code_is_text_to_pass_on_in_blue_eel() {
    let html = render(wire().page, None);
    assert!(html.contains("K7M2-QX9P-WR"));
    // One invitation shape (sparkhill decision 0008 item 8): the link, its
    // QR code and the short code.
    assert!(html.contains("https://blue-eel.jimhillr.com/join#code=K7M2QX9PWR"));
    assert!(html.contains("aria-label=\"QR code of the invitation link\""));
    assert!(html.contains("sign in with their own jimhillr account"));
    assert!(html.contains("href=\"/join\""));
    assert!(!html.contains("management app"));
    assert!(!html.contains("pair"), "nothing about devices");
}

#[test]
fn a_full_learner_has_no_invite_and_ten_learners_no_add() {
    let mut page = wire().page;
    page.learners[0].guardians = 2;
    let template = page.learners[0].clone();
    page.learners = (0..10)
        .map(|i| {
            let mut learner = template.clone();
            learner.id = format!("{i:032}");
            learner
        })
        .collect();
    let html = render(page, None);
    assert!(!html.contains("Invite another guardian"));
    assert!(!html.contains("Add a learner"));
    assert!(html.contains("You and one other guardian look after them."));
}

#[test]
fn closed_countries_and_refusals_say_so() {
    let mut page = newcomer();
    page.open = false;
    let html = render(page, Some("We couldn't confirm you're an adult.".into()));
    assert!(html.contains("aren't open where you are yet"));
    assert!(html.contains("role=\"alert\""));
}

#[test]
fn the_page_links_nowhere_and_loads_no_script() {
    let html = render(wire().page, None);
    assert!(!html.contains("github") && !html.contains("gitlab"));
    // Its only link is Blue Eel's own invitation page.
    let hrefs: Vec<&str> = html.split("href=\"").skip(1).collect();
    assert!(hrefs.iter().all(|h| h.starts_with("/join\"")), "{hrefs:?}");
    assert!(!html.contains("<script"));
}

#[test]
fn the_workers_answers_read_as_sentences() {
    let page = serde_json::to_string(&wire().page).unwrap_or_default();
    assert_eq!(read(200, &page).ok(), Some(wire().page));
    assert_eq!(
        read(503, r#"{"error":"guardian accounts aren't open yet"}"#),
        Err("Guardian accounts aren't open yet.".to_owned())
    );
    // Too many wrong invite codes: the Worker's words say what to do.
    assert_eq!(
        read(
            429,
            r#"{"error":"that's 5 wrong codes in an hour; wait an hour, or ask the other guardian for a new code"}"#
        ),
        Err(
            "That's 5 wrong codes in an hour; wait an hour, or ask the other guardian for a new code."
                .to_owned()
        )
    );
    assert!(read(401, "").is_err_and(|e| e.contains("Sign in again")));
    assert!(read(-1, "").is_err_and(|e| e.contains("couldn't reach")));
    assert!(read(500, "").is_err_and(|e| e.contains("didn't answer")));
    assert!(read(200, "not json").is_err());
}
