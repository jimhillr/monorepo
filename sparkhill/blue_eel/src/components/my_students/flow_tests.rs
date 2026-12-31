//! My students used on the pretend device: a newcomer's first question, and
//! what each press on a program or a learner asks the Worker for.

use super::*;
use crate::grants::wire::GRANTS_PATH;
use crate::programs::wire::PROGRAMS_PATH;
use crate::test_device::{Screen, assert_has};
use crate::test_worker::{
    TOKEN, call, guardian_page, guardian_reads, no_grants, part, posted, posts, reads, refuses,
    times, words,
};

const WIRE: &str = include_str!("../../../../blue_eel_manage_worker/tests/programs-wire.json");
const ORIGIN: &str = "https://blue-eel.jimhillr.com";
const LINK: &str = "https://blue-eel.jimhillr.com/word?practice=b,d,bed&tech=Freeform";

#[component]
fn Page() -> Element {
    rsx! { MyStudents { token: TOKEN } }
}

/// The adult as a guardian who `teaches` too, or doesn't yet.
fn adult(teaches: bool) -> GuardianPage {
    let mut page = guardian_page();
    if let Some(adult) = page.adult.as_mut() {
        adult.educator = teaches;
    }
    page
}

/// Someone who hasn't answered the adult question at all.
fn newcomer() -> GuardianPage {
    let mut page = guardian_page();
    page.adult = None;
    page
}

fn programs() -> ProgramsPage {
    part(WIRE, "page")
}

/// An educator nobody shares with yet.
fn nobody() -> (String, String) {
    reads(GRANTS_PATH, &no_grants())
}

/// A teacher's My students with `page` read first and `then` answering the
/// rest.
fn teaching(page: &ProgramsPage, then: &[(String, String)]) -> Screen {
    let mut answers = vec![
        (crate::device::call("address.origin", ()), ORIGIN.to_owned()),
        guardian_reads(&adult(true)),
        reads(PROGRAMS_PATH, page),
        nobody(),
    ];
    answers.extend_from_slice(then);
    Screen::new(Page, (), &answers)
}

#[test]
fn a_newcomer_says_they_teach_before_any_program_is_read() {
    let teach = GuardianAction::ConfirmAdult {
        role: Role::Educator,
        birth_year: Some(1980),
        notice: 3,
    };
    let mut screen = Screen::new(
        Page,
        (),
        &[
            guardian_reads(&newcomer()),
            posts(GUARDIAN_PATH, &teach, &adult(true)),
            reads(PROGRAMS_PATH, &programs()),
            nobody(),
        ],
    );
    screen.assert_role("heading", "Step 1 of 3: About you");
    assert!(!screen.ran_containing(PROGRAMS_PATH));
    // Not a year: nothing is sent.
    screen.type_in("birth-year", "19x0");
    screen.submit("Agree and continue");
    screen.assert_role("alert", "Type the year as four digits.");
    assert_eq!(posted(&screen, GUARDIAN_PATH), 0);
    screen.type_in("birth-year", "2980");
    screen.submit("Agree and continue");
    screen.assert_role("alert", "Check the year.");
    assert_eq!(posted(&screen, GUARDIAN_PATH), 0);
    screen.type_in("birth-year", " 1980 ");
    screen.submit("Agree and continue");
    screen.assert_role("heading", "Your programs");
    assert!(!screen.has_role("alert", ""));
}

#[test]
fn a_guardian_who_also_teaches_isnt_asked_the_year_again() {
    let teach = GuardianAction::ConfirmAdult {
        role: Role::Educator,
        birth_year: None,
        notice: 3,
    };
    let mut screen = Screen::new(
        Page,
        (),
        &[
            guardian_reads(&adult(false)),
            posts(GUARDIAN_PATH, &teach, &adult(true)),
            reads(PROGRAMS_PATH, &programs()),
            nobody(),
        ],
    );
    screen.assert_role("heading", "Step 1 of 3: About you");
    let html = words(&screen);
    assert!(!html.contains("What year were you born?"), "{html}");
    assert_has(&html, &["You already confirmed you are an adult"]);
    screen.submit("Agree and continue");
    screen.assert_role("heading", "Your programs");
}

#[test]
fn a_newcomer_the_worker_turns_down_reads_why() {
    let teach = GuardianAction::ConfirmAdult {
        role: Role::Educator,
        birth_year: Some(1980),
        notice: 3,
    };
    let mut screen = Screen::new(
        Page,
        (),
        &[
            guardian_reads(&newcomer()),
            refuses(GUARDIAN_PATH, &teach, "you can't sign up right now"),
        ],
    );
    screen.type_in("birth-year", "1980");
    screen.submit("Agree and continue");
    screen.assert_role("alert", "You can't sign up right now.");
    screen.assert_role("heading", "Step 1 of 3: About you");
    assert!(!screen.ran_containing(PROGRAMS_PATH));
}

#[test]
fn a_teacher_agrees_to_a_changed_notice_above_their_students() {
    let agree = GuardianAction::AgreeNotice { notice: 3 };
    let mut old = adult(true);
    old.agree_again = Some("Drawings are now kept a year.".into());
    let mut screen = Screen::new(
        Page,
        (),
        &[
            guardian_reads(&old),
            reads(PROGRAMS_PATH, &programs()),
            nobody(),
            posts(GUARDIAN_PATH, &agree, &adult(true)),
        ],
    );
    screen.assert_role("heading", "What Blue Eel keeps has changed");
    assert_has(&words(&screen), &["Drawings are now kept a year."]);
    // What they have stays in reach, to remove or end.
    screen.assert_role("heading", "Your programs");
    screen.click("Agree and continue");
    assert!(!screen.has_role("heading", "What Blue Eel keeps has changed"));
    screen.assert_role("heading", "Your programs");
}

#[test]
fn a_program_is_made_from_what_was_typed() {
    let make = ProgramsAction::Make {
        name: "Week 2".into(),
        practice: vec!["b".into(), "d".into(), "Bed".into()],
        technique: "Pattern".into(),
        learner: None,
    };
    let mut none = programs();
    none.programs.clear();
    none.learners.clear();
    let mut screen = teaching(&none, &[posts(PROGRAMS_PATH, &make, &programs())]);
    screen.type_in("program-name", "Week 2");
    screen.type_in("program-practice", "b, d  Bed,");
    screen.pick("program-technique", "Pattern");
    screen.submit("Make the program");
    assert!(screen.ran(&call(PROGRAMS_PATH, Some(&make))));
    // The page moves on and the form is empty for the next one.
    screen.assert_role("heading", "Your programs");
    let html = words(&screen);
    assert!(!html.contains("value=\"Week 2\""));
    // Closed until it is asked for, now that there is one.
    assert_has(&html, &["Make another program</summary>"]);
}

#[test]
fn changing_a_program_starts_from_it_and_saves_it_not_a_new_one() {
    let change = ProgramsAction::Change {
        program: "p1".into(),
        name: "Week 1 letters".into(),
        practice: vec!["b".into(), "d".into(), "bed".into()],
        technique: "Freeform".into(),
    };
    // Nobody to teach, so the only form is the one being changed.
    let mut alone = programs();
    alone.learners.clear();
    let mut screen = teaching(&alone, &[posts(PROGRAMS_PATH, &change, &alone)]);
    screen.click("Change Week 1");
    assert_has(
        &words(&screen),
        &["value=\"Week 1\"", "value=\"b, d, bed\""],
    );
    screen.click("Cancel");
    assert!(!screen.has_role("button", "Save the program"));
    assert_eq!(posted(&screen, PROGRAMS_PATH), 0);
    screen.click("Change Week 1");
    screen.type_in("program-name", "Week 1 letters");
    screen.submit("Save the program");
    assert!(screen.ran(&call(PROGRAMS_PATH, Some(&change))));
    assert!(!screen.has_role("button", "Save the program"));
}

#[test]
fn a_program_that_cant_be_removed_stays_with_the_reason() {
    let remove = ProgramsAction::Remove {
        program: "p1".into(),
    };
    let mut screen = teaching(
        &programs(),
        &[refuses(PROGRAMS_PATH, &remove, "try again in a minute")],
    );
    screen.click("Remove Week 1");
    screen.assert_role("alert", "Try again in a minute.");
    screen.assert_role("heading", "Week 1");
}

#[test]
fn a_learners_program_is_set_for_them_and_taken_off() {
    let assign = |learner: &str, program: Option<&str>| ProgramsAction::Assign {
        learner: learner.into(),
        program: program.map(str::to_owned),
    };
    let mut kit = programs();
    kit.learners.remove(0);
    let mut set = teaching(
        &kit,
        &[posts(PROGRAMS_PATH, &assign("l2", Some("p1")), &programs())],
    );
    set.pick("learner-program", "p1");
    assert!(set.ran(&call(PROGRAMS_PATH, Some(&assign("l2", Some("p1"))))));
    // Robin is first: back to Blue Eel's usual course is no program at all.
    let mut off = teaching(&programs(), &[]);
    off.pick("learner-program", "");
    assert!(off.ran(&call(PROGRAMS_PATH, Some(&assign("l1", None)))));
}

#[test]
fn the_practice_link_is_copied_whole_or_the_teacher_is_told() {
    let mut works = teaching(&programs(), &[(copy_js(LINK), "yes".to_owned())]);
    works.click("Copy the link");
    assert!(works.ran(&copy_js(LINK)));
    assert!(!works.has_role("alert", ""));
    let mut fails = teaching(&programs(), &[]);
    fails.click("Copy the link");
    fails.assert_role("alert", "Blue Eel couldn't copy it here.");
}

#[test]
fn a_full_shelf_offers_no_more_programs() {
    let mut full = programs();
    let one = full.programs[0].clone();
    full.programs = (0..MAX_PROGRAMS)
        .map(|i| Program {
            id: format!("p{i}"),
            ..one.clone()
        })
        .collect();
    let screen = teaching(&full, &[]);
    assert_has(&words(&screen), &["You keep 20 programs"]);
    assert!(!screen.has_role("button", "Make the program"));
}

#[test]
fn programs_that_cant_be_read_say_so_once() {
    let screen = Screen::new(Page, (), &[guardian_reads(&adult(true))]);
    screen.assert_role("alert", crate::programs::UNREADABLE);
    assert_eq!(times(&screen, &call::<()>(PROGRAMS_PATH, None)), 1);
    let screen = Screen::new(Page, (), &[]);
    screen.assert_role("alert", "Blue Eel couldn't reach its server.");
}
