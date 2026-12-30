//! My learners used on the pretend device: a guardian's first run from the
//! adult question to practice, bringing over a guest's practice, and what
//! the home asks the Worker for.

use super::*;
use crate::guardian_mode::wire::Role;
use crate::test_device::{Screen, app_at, assert_has};
use crate::test_worker::{
    TOKEN, call, guardian_page, guardian_reads, posted, posts, reads, refuses, words,
};
use serde_json::json;

const ROBIN: &str = "5c1f0d6b2a9e4f7c8d3b1a0e9f8c7d6b";

/// My learners in the whole app, signed in, with `then` answering the
/// rest. `guests` are the names with practice on this device.
fn my_learners(page: &GuardianPage, guests: &[&str], then: &[(String, String)]) -> Screen {
    let boot =
        json!({ "stored": null, "token": TOKEN, "error": null, "dev": true, "back": "/learners" });
    let me = json!({ "sub": "auth0|g", "roles": ["guardian"], "waiting": {} });
    let mut answers = vec![
        (crate::learner_session::boot_js(), boot.to_string()),
        (
            crate::learner_session::NOW_JS.to_owned(),
            "1797984000".to_owned(),
        ),
        reads(crate::account::PATH, &me),
        guardian_reads(page),
        (carry_over::names_js(), json!(guests).to_string()),
    ];
    answers.extend_from_slice(then);
    app_at("/learners", &answers)
}

/// A guardian who hasn't added a learner.
fn no_learners() -> GuardianPage {
    let mut page = guardian_page();
    page.learners.clear();
    page
}

fn add_robin(avatar: &str) -> GuardianAction {
    GuardianAction::AddLearner {
        nickname: "Robin".into(),
        avatar: avatar.into(),
    }
}

#[test]
fn a_newcomer_goes_from_the_adult_question_to_their_first_session() {
    let adult = GuardianAction::ConfirmAdult {
        role: Role::Guardian,
        birth_year: Some(1980),
        notice: 3,
    };
    let mut newcomer = no_learners();
    newcomer.adult = None;
    let mut screen = my_learners(
        &newcomer,
        &[],
        &[
            posts(GUARDIAN_PATH, &adult, &no_learners()),
            posts(GUARDIAN_PATH, &add_robin("otter"), &guardian_page()),
        ],
    );
    // Neither a year that isn't one nor silence counts as an answer.
    screen.type_in("birth-year", "last");
    screen.submit("Agree and continue");
    screen.assert_role("alert", "Type the year as four digits.");
    assert_eq!(posted(&screen, GUARDIAN_PATH), 0);
    // A slip that is a year, but nobody's, is caught here too.
    screen.type_in("birth-year", "1890");
    screen.submit("Agree and continue");
    screen.assert_role("alert", "Check the year.");
    assert_eq!(posted(&screen, GUARDIAN_PATH), 0);
    screen.type_in("birth-year", "1980");
    screen.submit("Agree and continue");
    screen.assert_role("heading", "Step 3 of 4: Your first learner");
    assert_has(&words(&screen), &["disabled=true>Add learner</button>"]);
    screen.type_in("nickname", " Robin ");
    screen.choose("avatar", "otter");
    screen.submit("Nickname");
    let html = words(&screen);
    assert_has(&html, &["your first learner: Robin is added."]);
    // No guest practiced here, so nothing is said to have come over.
    assert!(!html.contains("practice already on this device"), "{html}");
    screen.click("Start Robin's session");
    assert!(screen.ran(&start_session::pick_js(ROBIN)));
    screen.assert_role("heading", "Start a session");
}

#[test]
fn a_teacher_setting_up_a_family_isnt_asked_the_year_again() {
    let adult = GuardianAction::ConfirmAdult {
        role: Role::Guardian,
        birth_year: None,
        notice: 3,
    };
    let mut teacher = no_learners();
    if let Some(adult) = teacher.adult.as_mut() {
        (adult.guardian, adult.educator) = (false, true);
    }
    let mut screen = my_learners(
        &teacher,
        &[],
        &[posts(GUARDIAN_PATH, &adult, &no_learners())],
    );
    screen.assert_role("heading", "Step 1 of 4: About you");
    let html = words(&screen);
    assert!(!html.contains("What year were you born?"), "{html}");
    assert_has(
        &html,
        &["You already confirmed you are an adult who teaches"],
    );
    screen.submit("Agree and continue");
    screen.assert_role("heading", "Step 3 of 4: Your first learner");
}

#[test]
fn a_changed_notice_is_agreed_to_before_the_family_shows() {
    let agree = GuardianAction::AgreeNotice { notice: 3 };
    let mut old = guardian_page();
    old.agree_again = Some("Drawings are now kept a year.".into());
    let mut screen = my_learners(&old, &[], &[posts(GUARDIAN_PATH, &agree, &guardian_page())]);
    screen.assert_role("heading", "What Blue Eel keeps has changed");
    let html = words(&screen);
    assert_has(
        &html,
        &[
            "Drawings are now kept a year.",
            "Everything Blue Eel keeps (notice version 3)",
            "For each learner you add",
        ],
    );
    assert!(
        !html.contains("Robin") && !html.contains(">Add learner</button>"),
        "{html}"
    );
    screen.click("Agree and continue");
    screen.assert_role("button", "Start Robin's session");
    assert!(!screen.has_role("heading", "What Blue Eel keeps has changed"));
}

#[test]
fn the_only_guests_practice_comes_over_to_the_new_learner() {
    let copy = carry_over::copy_js("Ada", ROBIN);
    let mut screen = my_learners(
        &no_learners(),
        &["Ada"],
        &[
            posts(GUARDIAN_PATH, &add_robin("eel"), &guardian_page()),
            (copy.clone(), "4".to_owned()),
        ],
    );
    screen.type_in("nickname", "Robin");
    screen.submit("Nickname");
    assert!(screen.ran(&copy));
    screen.assert_role("status", "is now theirs too.");
    // Then the guardian's home, with the learner on it.
    screen.click("Go to My learners");
    assert!(!screen.has_role("heading", "Set up your family"));
    screen.assert_role("button", "Start Robin's session");
}

#[test]
fn a_guardian_can_leave_the_guests_practice_where_it_is() {
    let mut screen = my_learners(
        &no_learners(),
        &["Ada"],
        &[posts(GUARDIAN_PATH, &add_robin("eel"), &guardian_page())],
    );
    screen.pick("bring-over", "false");
    screen.type_in("nickname", "Robin");
    screen.submit("Nickname");
    assert_has(&words(&screen), &["Robin is added."]);
    assert!(!screen.ran_containing("carry.copy"));
}

/// Two children practiced here as guests: neither's practice goes to the
/// new learner unless the guardian says whose.
#[test]
fn on_a_shared_tablet_only_the_guest_picked_comes_over() {
    let add = posts(GUARDIAN_PATH, &add_robin("eel"), &guardian_page());
    let mut nobody = my_learners(&no_learners(), &["Ada", "Bo"], std::slice::from_ref(&add));
    nobody.type_in("nickname", "Robin");
    nobody.submit("Nickname");
    assert!(!nobody.ran_containing("carry.copy"));

    let mut bo = my_learners(&no_learners(), &["Ada", "Bo"], std::slice::from_ref(&add));
    bo.choose("bring-over", "Bo");
    bo.type_in("nickname", "Robin");
    bo.submit("Nickname");
    assert!(bo.ran(&carry_over::copy_js("Bo", ROBIN)));
    assert!(!bo.ran(&carry_over::copy_js("Ada", ROBIN)));

    let mut undone = my_learners(&no_learners(), &["Ada", "Bo"], &[add]);
    undone.choose("bring-over", "Bo");
    undone.choose("bring-over", "");
    undone.type_in("nickname", "Robin");
    undone.submit("Nickname");
    assert!(!undone.ran_containing("carry.copy"));
}

#[test]
fn a_learner_the_worker_refuses_is_not_added_and_brings_nothing_over() {
    let why = "that nickname looks like a full name";
    let mut screen = my_learners(
        &no_learners(),
        &["Ada"],
        &[refuses(GUARDIAN_PATH, &add_robin("eel"), why)],
    );
    screen.type_in("nickname", "Robin");
    screen.submit("Nickname");
    screen.assert_role("alert", "That nickname looks like a full name.");
    screen.assert_role("heading", "Step 3 of 4: Your first learner");
    assert!(!screen.ran_containing("carry.copy"));
}

#[test]
fn an_invitation_for_a_second_guardian_is_made_for_that_learner() {
    let invite = GuardianAction::InviteGuardian {
        learner: ROBIN.into(),
    };
    let mut with_code = guardian_page();
    with_code.code = Some(Code {
        kind: "invite".into(),
        code: "K7M2QX9PWR".into(),
        expires_at: 1_798_243_200,
    });
    let link = "https://blue-eel.jimhillr.com/join#code=K7M2QX9PWR";
    let asked = posts(GUARDIAN_PATH, &invite, &with_code);
    let copies = (copy_js(link), "yes".to_owned());
    let mut screen = my_learners(&guardian_page(), &[], &[asked.clone(), copies]);
    screen.click("Invite another guardian");
    assert!(screen.ran(&call(GUARDIAN_PATH, Some(&invite))));
    // A guardian of several sees whose it is; the link itself never says.
    screen.assert_role("region", "Invitation for Robin's second guardian");
    screen.assert_role("heading", "Invitation for Robin's second guardian");
    assert_has(
        &words(&screen),
        &[
            "https://blue-eel.jimhillr.com/join#code=K7M2QX9PWR",
            "K7M2-QX9P-WR",
        ],
    );
    screen.click("Copy the link");
    screen.assert_role("status", "Copied.");

    let mut cant = my_learners(&guardian_page(), &[], &[asked]);
    cant.click("Invite another guardian");
    cant.click("Copy the link");
    cant.assert_role("alert", "Blue Eel couldn't copy it here.");
}
