//! Your students on the pretend device (`test_device.rs`), through My
//! students, answered from the Worker's `tests/grants-wire.json` and
//! `tests/programs-wire.json`.

use crate::components::my_students::MyStudents;
use crate::experts::learners::wire::Practice;
use crate::forget::clear_js;
use crate::grants::TEACHING;
use crate::grants::wire::{GRANTS_PATH, GrantsAction, GrantsPage, Held, Kind, Scope};
use crate::learner_session::{call_js, educator_start_action};
use crate::programs::wire::{PROGRAMS_PATH, ProgramsAction, ProgramsPage};
use crate::test_device::{Screen, assert_has};
use crate::test_worker::{
    TOKEN, answer, call, guardian_page, guardian_reads, part, posted, posts, reads, refuses, words,
};
use dioxus::prelude::*;

const PROGRAMS: &str = include_str!("../../../../blue_eel_manage_worker/tests/programs-wire.json");
const GRANTS: &str = include_str!("../../../../blue_eel_manage_worker/tests/grants-wire.json");
const KIT: &str = "l2";

/// The wire file's programs, with Kit the only learner to set one for.
fn programs() -> ProgramsPage {
    let mut page: ProgramsPage = part(PROGRAMS, "page");
    page.learners.remove(0);
    page
}

/// The wire file's share of Kit, a student who may practice.
fn kit() -> Held {
    let page: GrantsPage = part(GRANTS, "page");
    let mut kit = page.held[0].clone();
    kit.paused = false;
    kit
}

/// The educator's shares: `held`, and no invitation just made.
fn shares(held: Vec<Held>) -> GrantsPage {
    let mut page: GrantsPage = part(GRANTS, "page");
    page.held = held;
    page.code = None;
    page
}

#[component]
fn Page() -> Element {
    rsx! { MyStudents { token: TOKEN } }
}

/// My students for an educator with `programs` and `shares`, and `then`
/// answering the rest.
fn screen(programs: &ProgramsPage, shares: &GrantsPage, then: &[(String, String)]) -> Screen {
    with(programs, reads(GRANTS_PATH, shares), then)
}

fn with(programs: &ProgramsPage, shares: (String, String), then: &[(String, String)]) -> Screen {
    let mut adult = guardian_page();
    if let Some(adult) = adult.adult.as_mut() {
        adult.educator = true;
    }
    let mut answers = vec![
        guardian_reads(&adult),
        reads(PROGRAMS_PATH, programs),
        shares,
    ];
    answers.extend_from_slice(then);
    Screen::new(Page, (), &answers)
}

#[test]
fn each_student_has_one_card_with_what_is_shared_and_their_program() {
    let screen = screen(&programs(), &shares(vec![kit()]), &[]);
    let html = words(&screen);
    assert_has(
        &html,
        &[
            ">Your students</h2>",
            ">Kit</h3>",
            "Shared with you until 2027-08-01: progress, programs and practice sessions.",
            "Make a program for Kit",
            "Practice with Kit",
        ],
    );
    assert!(
        html.find(">Kit</h3>") < html.find(">Your programs<"),
        "{html}"
    );
    assert_eq!(html.matches("Program for Kit").count(), 1);
    // No way to add a child, and nothing of a class or a school.
    for gone in [
        "Add a learner",
        "Nickname",
        "school",
        "your class",
        "Your class",
    ] {
        assert!(!html.contains(gone), "{gone}: {html}");
    }
}

#[test]
fn an_educator_invites_one_family_with_a_link_shown_once() {
    let ask = GrantsAction::FollowLink {
        kind: Kind::Educator,
        scopes: TEACHING.to_vec(),
        name: "Ms. Rivera".into(),
    };
    let mut nobody = programs();
    nobody.learners.clear();
    let mut made: GrantsPage = part(GRANTS, "page");
    made.held.clear();
    let mut screen = screen(
        &nobody,
        &shares(Vec::new()),
        &[posts(GRANTS_PATH, &ask, &made)],
    );
    assert_has(
        &words(&screen),
        &[
            "Nobody shares a learner with you yet.",
            "An invitation is for one family. It asks for progress, programs and practice sessions, never drawings.",
        ],
    );
    screen.type_in("your-name", " Ms. Rivera ");
    screen.click("Invite a family");
    assert!(screen.ran(&call(GRANTS_PATH, Some(&ask))));
    assert_has(
        &words(&screen),
        &["The invitation is ready, below.", "ABCDEFGHJK"],
    );
}

#[test]
fn a_student_gets_a_program_made_for_them_alone() {
    let make = ProgramsAction::Make {
        name: "For Kit".into(),
        practice: vec!["k".into()],
        technique: String::new(),
        learner: Some(KIT.into()),
    };
    let mut after = programs();
    let mut theirs = after.programs[0].clone();
    theirs.id = "p2".into();
    theirs.name = "For Kit".into();
    after.programs.push(theirs.clone());
    after.learners[0].program = Some(theirs);
    // None of their own yet, so Kit's is the only open form.
    let mut none = programs();
    none.programs = Vec::new();
    let mut screen = screen(
        &none,
        &shares(vec![kit()]),
        &[posts(PROGRAMS_PATH, &make, &after)],
    );
    // Kit's form comes first on the page.
    screen.type_in("program-name", "For Kit");
    screen.type_in("program-practice", "k");
    screen.submit("Make the program");
    assert!(screen.ran(&call(PROGRAMS_PATH, Some(&make))));
    assert_has(&words(&screen), &["Kit practices For Kit with you now."]);
}

#[test]
fn a_program_that_cant_be_set_says_why_beside_the_student() {
    let assign = ProgramsAction::Assign {
        learner: KIT.into(),
        program: Some("p1".into()),
    };
    let why = "try again in a minute";
    let mut screen = screen(
        &programs(),
        &shares(vec![kit()]),
        &[refuses(PROGRAMS_PATH, &assign, why)],
    );
    screen.pick("learner-program", "p1");
    assert!(screen.ran(&call(PROGRAMS_PATH, Some(&assign))));
    let html = words(&screen);
    let (name, alert) = (html.find(">Kit</h3>"), html.find("role=\"alert\""));
    assert!(name < alert && alert < html.find("More for Kit"), "{html}");
}

#[test]
fn practice_is_asked_for_as_an_educator_and_a_refusal_shows_beside_them() {
    use crate::components::learner_session::SessionState;
    #[component]
    fn InApp() -> Element {
        use_context_provider(SessionState::new);
        rsx! { MyStudents { token: TOKEN } }
    }
    let start = educator_start_action(KIT, 30);
    assert!(start.contains("\"educator\":true"), "{start}");
    let mut adult = guardian_page();
    if let Some(adult) = adult.adult.as_mut() {
        adult.educator = true;
    }
    let refused = serde_json::json!({ "error": "a guardian paused this learner" });
    let mut screen = Screen::new(
        InApp,
        (),
        &[
            guardian_reads(&adult),
            reads(PROGRAMS_PATH, &programs()),
            reads(GRANTS_PATH, &shares(vec![kit()])),
            (call_js(TOKEN, Some(&start)), answer(403, &refused)),
        ],
    );
    screen.pick("30 minutes", "30");
    screen.submit("Start Kit's practice");
    assert!(screen.ran(&call_js(TOKEN, Some(&start))));
    screen.assert_role("alert", "A guardian paused this learner.");
}

#[test]
fn a_student_whose_guardian_paused_them_isnt_offered_to_practice() {
    let mut paused = kit();
    paused.paused = true;
    let screen = screen(&programs(), &shares(vec![paused]), &[]);
    assert_has(&words(&screen), &["Kit's guardian paused them"]);
    assert!(!screen.has_role("button", "Start Kit's practice"));
}

#[test]
fn only_what_the_guardian_shared_is_offered() {
    let mut progress = kit();
    progress.scopes = vec![Scope::Progress];
    let mut none = programs();
    none.learners.clear();
    let screen = screen(&none, &shares(vec![progress]), &[]);
    screen.assert_role("button", "See how Kit is doing");
    let html = words(&screen);
    for gone in [
        "Practice with Kit",
        "Program for Kit",
        "Make a program for Kit",
    ] {
        assert!(!html.contains(gone), "{gone}: {html}");
    }
}

#[test]
fn how_a_student_is_doing_opens_on_request_in_their_card() {
    let ask = GrantsAction::Open { grant: "g2".into() };
    let mut opened = shares(vec![kit()]);
    opened.opened = Some(kit());
    opened.practice = Some(Practice::default());
    let mut screen = screen(
        &programs(),
        &shares(vec![kit()]),
        &[posts(GRANTS_PATH, &ask, &opened)],
    );
    assert!(!words(&screen).contains("learner sessions and in yours"));
    screen.click("See how Kit is doing");
    let html = words(&screen);
    assert_has(&html, &["learner sessions and in yours"]);
    assert!(html.find("in yours") < html.find("More for Kit"), "{html}");
}

#[test]
fn stopping_ends_the_share_and_keeps_them_with_their_family() {
    let revoke = GrantsAction::Revoke { grant: "g2".into() };
    let mut screen = screen(
        &programs(),
        &shares(vec![kit()]),
        &[posts(GRANTS_PATH, &revoke, &shares(Vec::new()))],
    );
    screen.click("Stop teaching Kit");
    assert_has(
        &words(&screen),
        &[
            "Kit's share with you ends at once",
            "Kit stays with their family.",
        ],
    );
    assert_eq!(posted(&screen, GRANTS_PATH), 0);
    screen.click("Yes, stop teaching Kit");
    assert!(screen.ran(&call(GRANTS_PATH, Some(&revoke))));
    assert_has(
        &words(&screen),
        &["Kit is no longer shared with you, and stays with their family."],
    );
    // No learner is deleted, so nothing leaves the tablet by itself.
    assert!(!screen.ran_containing("forget.learner"));
}

#[test]
fn an_educator_clears_one_student_from_the_tablet_and_keeps_the_share() {
    let mut screen = screen(&programs(), &shares(vec![kit()]), &[]);
    screen.click("Clear Kit from this tablet…");
    screen.assert_role("alert", "Clear Kit from this tablet?");
    screen.click("Yes, clear Kit");
    assert!(screen.ran(&clear_js(KIT)));
    assert_has(&words(&screen), &[">Kit</h3>"]);
    assert_eq!(posted(&screen, GRANTS_PATH), 0);
}

#[test]
fn a_waiting_student_can_be_declined_and_a_refusal_shows_beside_them() {
    let mut waiting = kit();
    waiting.waiting_for_form = true;
    let decline = GrantsAction::Revoke { grant: "g2".into() };
    let mut none = programs();
    none.learners.clear();
    let mut works = screen(
        &none,
        &shares(vec![waiting.clone()]),
        &[posts(GRANTS_PATH, &decline, &shares(Vec::new()))],
    );
    let html = words(&works);
    assert_has(
        &html,
        &["Nothing is shared until you upload the consent form they signed"],
    );
    assert!(!html.contains("Practice with Kit"), "{html}");
    works.click("Decline sharing Kit");
    assert_has(&words(&works), &["You declined Kit. Nothing was shared."]);
    let why = "try again in a minute";
    let mut fails = screen(
        &none,
        &shares(vec![waiting]),
        &[refuses(GRANTS_PATH, &decline, why)],
    );
    fails.click("Decline sharing Kit");
    fails.assert_role("alert", "Try again in a minute.");
}

#[test]
fn while_sharing_is_closed_the_page_says_so_and_programs_come_first() {
    let closed = serde_json::json!({ "error": "sharing a learner isn't open yet" });
    let mut none = programs();
    none.learners.clear();
    let screen = with(
        &none,
        (call::<()>(GRANTS_PATH, None), answer(503, &closed)),
        &[],
    );
    let html = words(&screen);
    assert_has(&html, &["Inviting families isn't open yet."]);
    assert!(!screen.has_role("button", "Invite a family"));
    assert!(html.find(">Your programs<") < html.find(">Your students<"));
}
