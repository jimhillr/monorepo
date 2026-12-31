//! The Data page used on the pretend device: what a guardian presses, what
//! the Worker is asked, and that it is always about the learner on screen.

use super::*;
use crate::guardian_mode::wire::LearnerProfile;
use crate::test_device::{Screen, assert_has};
use crate::test_worker::{
    TOKEN, answer, call, guardian_page, guardian_reads, part, posted, posts, refuses, times, words,
};
use serde_json::json;

const RIGHTS: &str = include_str!("../../../../blue_eel_manage_worker/tests/rights-wire.json");
const ROBIN: &str = "5c1f0d6b2a9e4f7c8d3b1a0e9f8c7d6b";
const KIT: &str = "l-kit";

#[component]
fn Page() -> Element {
    rsx! { LearnerData { token: TOKEN } }
}

/// The guardian's page with Robin, then Kit.
fn family() -> GuardianPage {
    let mut page = guardian_page();
    let kit = LearnerProfile {
        id: KIT.into(),
        nickname: "Kit".into(),
        avatar: "fox".into(),
        ..page.learners[0].clone()
    };
    page.learners.push(kit);
    page
}

/// What Blue Eel keeps about `learner`, added on a day of their own.
fn data_of(learner: &LearnerProfile) -> DataPage {
    let mut data: DataPage = part(RIGHTS, "data");
    data.learner = learner.clone();
    if learner.id == KIT {
        data.created_at = 951_782_400;
    }
    data
}

fn read_data(id: &str) -> GuardianAction {
    GuardianAction::Data { learner: id.into() }
}

/// The Data page for `page`'s learners, with `then` answering the rest.
fn screen(page: &GuardianPage, then: &[(String, String)]) -> Screen {
    let mut answers = vec![guardian_reads(page)];
    for learner in &page.learners {
        let data = data_of(learner);
        answers.push(posts(GUARDIAN_PATH, &read_data(&learner.id), &data));
    }
    answers.extend_from_slice(then);
    Screen::new(Page, (), &answers)
}

#[test]
fn the_first_learners_data_opens_and_picking_another_shows_theirs_only() {
    let mut screen = screen(&family(), &[]);
    let html = words(&screen);
    assert_has(&html, &["Nickname: Robin.", "Added by you on 2026-12-12."]);
    // Another child's data is read only once they are picked.
    assert!(!screen.ran(&call(GUARDIAN_PATH, Some(&read_data(KIT)))));
    screen.click("Kit");
    let html = words(&screen);
    assert_has(&html, &["Nickname: Kit.", "Added by you on 2000-02-29."]);
    assert!(!html.contains("Nickname: Robin."), "{html}");
}

#[test]
fn a_learner_whose_data_is_refused_never_shows_the_last_ones() {
    // The last answer for a script wins: Kit's data is refused.
    let refused = refuses(GUARDIAN_PATH, &read_data(KIT), "that learner isn't yours");
    let mut screen = screen(&family(), &[refused]);
    screen.click("Kit");
    let html = words(&screen);
    assert_has(&html, &["That learner isn't yours."]);
    assert!(!html.contains("Nickname: Robin."), "{html}");
}

#[test]
fn a_sign_in_that_ran_out_says_so_and_shows_nothing() {
    let screen = Screen::new(
        Page,
        (),
        &[(
            call::<()>(GUARDIAN_PATH, None),
            answer(401, &json!({ "error": "expired" })),
        )],
    );
    screen.assert_role("alert", "Your sign-in has run out.");
    assert!(!screen.has_role("button", ""));
}

#[test]
fn a_correction_is_sent_for_the_learner_on_screen_with_a_tidy_nickname() {
    let correct = GuardianAction::Correct {
        learner: KIT.into(),
        nickname: "Kitty".into(),
        avatar: "owl".into(),
    };
    let mut after = family();
    after.learners[1].nickname = "Kitty".into();
    let mut screen = screen(&family(), &[posts(GUARDIAN_PATH, &correct, &after)]);
    screen.click("Kit");
    screen.type_in("nickname", "  ");
    assert_has(
        &words(&screen),
        &["disabled=true>Save the correction</button>"],
    );
    screen.type_in("nickname", " Kitty ");
    screen.choose("avatar", "owl");
    screen.submit("Save the correction");
    assert!(screen.ran(&call(GUARDIAN_PATH, Some(&correct))));
    // Still on the same learner, read again for what is kept now.
    screen.assert_role("button", "Kitty");
    assert_eq!(
        times(&screen, &call(GUARDIAN_PATH, Some(&read_data(KIT)))),
        2
    );
    assert_eq!(
        times(&screen, &call(GUARDIAN_PATH, Some(&read_data(ROBIN)))),
        1
    );
}

#[test]
fn pausing_and_resuming_are_for_the_learner_on_screen() {
    let pause = GuardianAction::Pause {
        learner: ROBIN.into(),
    };
    let resume = GuardianAction::Resume {
        learner: KIT.into(),
    };
    let mut page = family();
    page.learners[1].paused = true;
    let mut screen = screen(
        &page,
        &[
            posts(GUARDIAN_PATH, &pause, &page),
            posts(GUARDIAN_PATH, &resume, &page),
        ],
    );
    screen.click("Pause Robin");
    assert!(screen.ran(&call(GUARDIAN_PATH, Some(&pause))));
    screen.click("Kit");
    screen.click("Resume Kit");
    assert!(screen.ran(&call(GUARDIAN_PATH, Some(&resume))));
}

#[test]
fn deleting_a_learner_asks_first_then_shows_who_is_left() {
    let delete = GuardianAction::DeleteLearner {
        learner: ROBIN.into(),
    };
    let mut after = family();
    after.learners.remove(0);
    let mut screen = screen(&family(), &[posts(GUARDIAN_PATH, &delete, &after)]);
    screen.click("Delete Robin…");
    screen.assert_role("alert", "Delete Robin for good?");
    screen.click("Keep them");
    assert!(!screen.has_role("alert", ""));
    assert!(!screen.ran(&call(GUARDIAN_PATH, Some(&delete))));
    screen.click("Delete Robin…");
    screen.click("Yes, delete Robin");
    assert_eq!(times(&screen, &call(GUARDIAN_PATH, Some(&delete))), 1);
    assert_eq!(times(&screen, &forget::clear_js(ROBIN)), 1);
    assert!(!screen.ran(&forget::clear_js(KIT)));
    let html = words(&screen);
    assert_has(&html, &["Nickname: Kit."]);
    assert!(!html.contains("Robin"), "{html}");
}

#[test]
fn a_delete_the_worker_refuses_keeps_the_learner_and_says_why() {
    let delete = GuardianAction::DeleteLearner {
        learner: ROBIN.into(),
    };
    let mut screen = screen(
        &family(),
        &[refuses(GUARDIAN_PATH, &delete, "try again in a minute")],
    );
    screen.click("Delete Robin…");
    screen.click("Yes, delete Robin");
    screen.assert_role("alert", "Try again in a minute.");
    assert_has(&words(&screen), &["Nickname: Robin."]);
    assert!(!screen.ran(&forget::clear_js(ROBIN)));
}

#[test]
fn clearing_the_tablet_asks_first_and_deletes_nothing_at_blue_eel() {
    let mut screen = screen(&family(), &[(forget::clear_js(KIT), "4".to_owned())]);
    screen.click("Kit");
    screen.click("Clear Kit from this tablet…");
    screen.assert_role("alert", "Clear Kit from this tablet?");
    screen.click("Keep it");
    assert!(!screen.ran(&forget::clear_js(KIT)));
    let before = posted(&screen, GUARDIAN_PATH);
    screen.click("Clear Kit from this tablet…");
    screen.click("Yes, clear Kit");
    assert!(screen.ran(&forget::clear_js(KIT)));
    screen.assert_role("status", "Kit's practice is cleared from this tablet.");
    assert_eq!(posted(&screen, GUARDIAN_PATH), before);
    // Robin never practiced here.
    screen.click("Robin");
    screen.click("Clear Robin from this tablet…");
    screen.click("Yes, clear Robin");
    screen.assert_role("status", "This tablet keeps nothing for Robin.");
}

#[test]
fn deleting_the_last_learner_leaves_the_account() {
    let delete = GuardianAction::DeleteLearner {
        learner: ROBIN.into(),
    };
    let mut after = guardian_page();
    after.learners.clear();
    let mut screen = screen(&guardian_page(), &[posts(GUARDIAN_PATH, &delete, &after)]);
    screen.click("Delete Robin…");
    screen.click("Yes, delete Robin");
    let html = words(&screen);
    assert_has(
        &html,
        &[
            "You don't look after any learners yet.",
            "Save a copy of everything",
        ],
    );
    assert!(!html.contains("Robin"), "{html}");
}

#[test]
fn a_copy_is_of_one_learner_or_of_everything_and_says_when_it_is_saved() {
    let robins = GuardianAction::Export {
        learner: Some(ROBIN.into()),
    };
    let all = GuardianAction::Export { learner: None };
    let file: ExportFile = part(RIGHTS, "export");
    let everything = ExportFile {
        file_name: "blue-eel-everything.zip".into(),
        ..file.clone()
    };
    let mut screen = screen(
        &family(),
        &[
            posts(GUARDIAN_PATH, &robins, &file),
            posts(GUARDIAN_PATH, &all, &everything),
            (download_js(&file), "saved".to_owned()),
        ],
    );
    screen.click("Save a copy of Robin's data");
    screen.assert_role("status", "Saved blue-eel-robin-2026-12-12.zip.");
    // The device can't save this one: no "Saved", and the words to try.
    screen.click("Save a copy of everything");
    assert!(screen.ran(&download_js(&everything)));
    screen.assert_role("alert", "The file couldn't be saved on this device.");
    assert!(!screen.has_role("status", "Saved"));
    // An export changes nothing, so nothing is read again.
    assert_eq!(posted(&screen, GUARDIAN_PATH), 3);
}

#[test]
fn a_refused_copy_saves_no_file() {
    let robins = GuardianAction::Export {
        learner: Some(ROBIN.into()),
    };
    let mut screen = screen(
        &family(),
        &[refuses(GUARDIAN_PATH, &robins, "one copy a minute")],
    );
    screen.click("Save a copy of Robin's data");
    screen.assert_role("alert", "One copy a minute.");
    assert!(!screen.ran_containing("file.saveBase64"));
}

/// The events in a learner's history read in the guardian's words, not as
/// the event's own name.
#[test]
fn history_events_have_words_of_their_own() {
    for (event, what) in [
        ("learner_created", "added this learner"),
        ("invite_made", "made an invitation for a second guardian"),
        ("guardian_added", "joined as a second guardian"),
        ("learner_session_started", "started a learner session"),
        ("learner_session_ended", "ended a learner session early"),
        ("learner_corrected", "corrected the nickname or picture"),
        ("learner_paused", "paused this learner"),
        ("learner_resumed", "resumed this learner"),
        ("exported", "exported this learner's data"),
        ("guardian_left", "stopped being a guardian"),
        ("grant_requested", "asked to share this learner"),
        ("grant_link_made", "made a link to share this learner"),
        ("grant_approved", "shared this learner"),
        ("grant_accepted", "accepted a share of this learner"),
        ("grant_declined", "declined a request to share this learner"),
        ("grant_renewed", "renewed a share of this learner"),
        ("grant_revoked", "ended a share of this learner"),
        (
            "grant_expired",
            "ended a share of this learner on its end date",
        ),
        (
            "grant_request_dropped",
            "ended a request to share this learner that wasn't finished in time",
        ),
        ("grant_opened", "opened this learner's shared practice"),
        ("program_set", "set this learner's program"),
        ("program_cleared", "took this learner's program off"),
        (
            "grant_form_confirmed",
            "uploaded the signed consent form, and the share began",
        ),
        (
            "educator_session_started",
            "started this learner's practice",
        ),
        (
            "educator_session_ended",
            "ended this learner's practice early",
        ),
        (
            "school_learner_added",
            "added this learner to a class at school",
        ),
        (
            "claim_code_made",
            "made a code for a guardian to claim this learner",
        ),
        ("learner_claimed", "claimed this learner"),
        (
            "school_session_started",
            "started a session for this learner at school",
        ),
        ("school_session_ended", "ended a session at school early"),
        (
            "school_progress_opened",
            "opened how this learner is doing in their class",
        ),
        (
            "school_link_ended",
            "ended the school's link to this learner",
        ),
    ] {
        for (who, name) in [
            ("you", "You"),
            ("an expert or educator", "An expert or educator"),
            ("their educator", "Their educator"),
            ("Blue Eel", "Blue Eel"),
        ] {
            let row = DataEvent {
                at: 1_797_033_600,
                who: who.into(),
                event: event.into(),
                detail: String::new(),
            };
            assert_eq!(event_words(&row), format!("2026-12-12 {name} {what}."));
        }
    }
}
