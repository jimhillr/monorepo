//! The Guardian page on given pages, rendered with SSR.

use dioxus::prelude::*;
use sparkhill_tracing::avatars::AVATARS;

use super::view::{GuardianPanel, open};
use super::wire::{GuardianAction, GuardianPage};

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
fn the_wire_file_reads_as_the_apps_types() {
    let wire = wire();
    assert_eq!(wire.page.learners.len(), 1);
    assert_eq!(wire.actions.len(), 6);
    // Every action the app sends reads back the same.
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
    // No hint which answer passes, and nothing a learner could be added
    // with yet.
    assert!(!html.contains("18"));
    assert!(!html.contains("Add a learner"));
    assert!(!html.contains("Pair a device"));
}

#[test]
fn a_guardian_sees_their_learners_devices_and_forms() {
    let html = render(wire().page, None);
    assert!(html.contains("Robin"));
    assert!(html.contains("aria-label=\"Otter\""));
    assert!(html.contains("Kitchen tablet"));
    assert!(html.contains("aria-label=\"Unpair Kitchen tablet\""));
    assert!(html.contains("Make a pairing code"));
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
fn a_pairing_code_is_a_qr_code_of_a_blue_eel_pairing_link() {
    let html = render(wire().page, None);
    assert!(html.contains("Pairing code K7M2-QX9P-WR"));
    assert!(html.contains("https://blue-eel.jimhillr.com/#pair=v1;K7M2QX9PWR"));
    assert!(html.contains("aria-label=\"QR code of the pairing link\""));
    assert!(html.contains("10 minutes"));
}

#[test]
fn an_invite_code_is_text_to_pass_on() {
    let mut page = wire().page;
    if let Some(code) = page.code.as_mut() {
        code.kind = "invite".into();
    }
    let html = render(page, None);
    assert!(html.contains("Invite code"));
    assert!(html.contains("K7M2-QX9P-WR"));
    assert!(!html.contains("QR code"));
    assert!(!html.contains("#pair="));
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
    let html = render(
        page,
        Some("We couldn't confirm you're an adult, so you can't use this part of the app.".into()),
    );
    assert!(html.contains("aren't open where you are yet"));
    assert!(html.contains("role=\"alert\""));
}

#[test]
fn only_an_answered_page_is_shown() {
    assert!(open(&Some(Ok(wire().page))));
    assert!(!open(&Some(Err(
        "Guardian accounts aren't open yet.".into()
    ))));
    assert!(!open(&None));
}

#[test]
fn the_page_links_to_no_forge_and_no_qr_service() {
    let html = render(wire().page, None);
    assert!(!html.contains("github") && !html.contains("gitlab"));
    assert!(!html.contains("api.qrserver") && !html.contains("<script"));
}
