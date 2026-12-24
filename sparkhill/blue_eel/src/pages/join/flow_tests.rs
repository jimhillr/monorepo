//! `/join` used on the pretend device, in the whole app: what each kind of
//! invitation asks before anything is accepted, what accepting sends, and
//! that the code is forgotten once it is answered.

use super::*;
use crate::account;
use crate::grants::wire::{GRANTS_PATH, GrantsAction, GrantsPage};
use crate::guardian_mode::wire::{LearnerProfile, Role};
use crate::learner_session::{self as session, NOW_JS};
use crate::test_device::{Screen, app_at, assert_has};
use crate::test_worker::{
    TOKEN, answer, call, guardian_page, guardian_reads, ok, part, posted, posts, reads, refuses,
    words,
};
use serde_json::json;

const GRANTS: &str = include_str!("../../../../blue_eel_manage_worker/tests/grants-wire.json");
const CODE: &str = "K7M2QX9PWR";
const NOW: u64 = 1_797_984_000;
const DAY: u64 = 86_400;
const ROBIN: &str = "5c1f0d6b2a9e4f7c8d3b1a0e9f8c7d6b";

/// What the Worker says `CODE` opens, with no token.
fn opens(kind: InvitationKind) -> (String, String) {
    let invitation = Invitation {
        kind,
        expires_at: NOW + 3 * DAY,
    };
    (invitation::preview_js(CODE), ok(&invitation))
}

/// The page load: signed in on `/join`, or not.
fn boot(token: Option<&str>) -> (String, String) {
    let boot =
        json!({ "stored": null, "token": token, "error": null, "dev": true, "back": "/join" });
    (session::boot_js(), boot.to_string())
}

/// `/join` opened by a link with `CODE`, signed in, with `then` answering
/// the rest.
fn signed_in(kind: InvitationKind, then: &[(String, String)]) -> Screen {
    let me = json!({ "sub": "auth0|g", "roles": ["guardian"], "waiting": {} });
    let mut answers = vec![
        boot(Some(TOKEN)),
        (NOW_JS.to_owned(), NOW.to_string()),
        reads(account::PATH, &me),
        (invitation::take_js(), CODE.to_owned()),
        opens(kind),
    ];
    answers.extend_from_slice(then);
    app_at("/join", &answers)
}

/// The adult's page before they said they are a guardian.
fn newcomer() -> GuardianPage {
    let mut page = guardian_page();
    page.adult = None;
    page.learners.clear();
    page
}

fn accept_invite() -> GuardianAction {
    GuardianAction::AcceptInvite { code: CODE.into() }
}

#[test]
fn before_sign_in_a_link_says_what_it_is_and_accepts_nothing() {
    let screen = app_at(
        "/join",
        &[
            boot(None),
            (NOW_JS.to_owned(), NOW.to_string()),
            (invitation::take_js(), CODE.to_owned()),
            opens(InvitationKind::SecondGuardian),
        ],
    );
    let html = words(&screen);
    assert_has(
        &html,
        &[
            "Never shared",
            "It ends by itself in 3 days.",
            "Nothing is shared until you accept.",
        ],
    );
    assert!(!screen.has_role("button", "Accept"));
    assert!(!screen.ran_containing(GUARDIAN_PATH));
    // The code stays for after the sign-in.
    assert!(!screen.ran(&invitation::forget_js()));
}

#[test]
fn a_typed_code_is_kept_for_the_sign_in_and_opened() {
    let mut screen = app_at(
        "/join",
        &[
            boot(None),
            (NOW_JS.to_owned(), NOW.to_string()),
            (invitation::take_js(), String::new()),
            opens(InvitationKind::ShareLearner),
        ],
    );
    let off = "disabled=true>Open the invitation</button>";
    assert_has(&words(&screen), &[off]);
    // A code cut short opens nothing.
    screen.type_in("invitation-code", "k7m2-qx9p");
    screen.submit("The code you were given");
    assert_has(&words(&screen), &[off]);
    assert!(!screen.ran_containing("/api/join"));
    screen.type_in("invitation-code", "k7m2-qx9p-wr");
    screen.submit("The code you were given");
    assert!(screen.ran(&invitation::keep_js(CODE)));
    assert_has(&words(&screen), &["If you accept"]);
}

#[test]
fn a_code_that_ended_asks_for_another() {
    let screen = app_at(
        "/join",
        &[
            boot(None),
            (invitation::take_js(), CODE.to_owned()),
            (
                invitation::preview_js(CODE),
                answer(404, &json!({ "error": "no such code" })),
            ),
        ],
    );
    screen.assert_role("alert", "That code isn't right or has expired.");
    screen.assert_role("textbox", "The code you were given");
}

#[test]
fn a_second_guardian_accepts_and_lands_on_my_learners() {
    let mut screen = signed_in(
        InvitationKind::SecondGuardian,
        &[
            guardian_reads(&guardian_page()),
            posts(GUARDIAN_PATH, &accept_invite(), &guardian_page()),
        ],
    );
    assert_eq!(posted(&screen, GUARDIAN_PATH), 0, "opening accepts nothing");
    screen.click("Accept");
    assert!(screen.ran(&call(GUARDIAN_PATH, Some(&accept_invite()))));
    assert!(screen.ran(&invitation::forget_js()));
    assert!(screen.ran(&save_role_js("guardian")));
    screen.assert_role("heading", "My learners");
}

#[test]
fn an_acceptance_the_worker_refuses_keeps_the_code_to_try_again() {
    let why = "you already look after this learner";
    let mut screen = signed_in(
        InvitationKind::SchoolLearner,
        &[
            guardian_reads(&guardian_page()),
            refuses(GUARDIAN_PATH, &accept_invite(), why),
        ],
    );
    screen.click("Accept");
    screen.assert_role("alert", "You already look after this learner.");
    screen.assert_role("button", "Accept");
    assert!(!screen.ran(&invitation::forget_js()));
    assert!(!screen.ran(&save_role_js("guardian")));
}

#[test]
fn declining_sends_nothing_and_forgets_the_code_for_every_kind() {
    let mut family = guardian_page();
    family.learners.truncate(1);
    for kind in [
        InvitationKind::SecondGuardian,
        InvitationKind::SchoolLearner,
        InvitationKind::FollowLearner,
        InvitationKind::ShareLearner,
    ] {
        let mut screen = signed_in(kind, &[guardian_reads(&family)]);
        screen.click("Decline");
        screen.assert_role("status", "You declined. Nothing was shared");
        assert!(screen.ran(&invitation::forget_js()), "{kind:?}");
        assert!(!screen.has_role("button", "Accept"), "{kind:?}");
        assert!(!screen.has_role("button", "Approve"), "{kind:?}");
        assert_eq!(posted(&screen, GUARDIAN_PATH), 0, "{kind:?}");
        assert_eq!(posted(&screen, GRANTS_PATH), 0, "{kind:?}");
    }
}

#[test]
fn a_newcomer_answers_the_adult_question_before_accepting() {
    let adult = GuardianAction::ConfirmAdult {
        role: Role::Guardian,
        birth_year: Some(1980),
        notice: 3,
    };
    let mut confirmed = guardian_page();
    confirmed.learners.clear();
    let mut screen = signed_in(
        InvitationKind::SecondGuardian,
        &[
            guardian_reads(&newcomer()),
            posts(GUARDIAN_PATH, &adult, &confirmed),
        ],
    );
    assert_has(
        &words(&screen),
        &["First, one question: guardians on Blue Eel are adults."],
    );
    assert!(!screen.has_role("button", "Accept"));
    screen.type_in("birth-year", "1980");
    screen.submit("Agree and continue");
    screen.assert_role("button", "Accept");
}

#[test]
fn a_follow_link_is_approved_for_the_learner_picked_after_reading_what_it_keeps() {
    let mut family = guardian_page();
    let kit = LearnerProfile {
        id: "l-kit".into(),
        nickname: "Kit".into(),
        ..family.learners[0].clone()
    };
    family.learners.push(kit);
    let approve = GrantsAction::AcceptFollow {
        code: CODE.into(),
        learner: "l-kit".into(),
        notice: 3,
    };
    let page: GrantsPage = part(GRANTS, "page");
    let mut screen = signed_in(
        InvitationKind::FollowLearner,
        &[
            guardian_reads(&family),
            reads(GRANTS_PATH, &page),
            posts(GRANTS_PATH, &approve, &page),
        ],
    );
    let off = "disabled=true>Approve</button>";
    assert_has(
        &words(&screen),
        &[
            off,
            "While a learner shares: the newest 3 drawings of each letter or word.",
        ],
    );
    screen.pick("learner", "l-kit");
    assert_has(&words(&screen), &[off]);
    screen.pick("agree", "true");
    assert!(!words(&screen).contains(off));
    screen.click("Approve");
    assert!(screen.ran(&call(GRANTS_PATH, Some(&approve))));
    assert!(screen.ran(&invitation::forget_js()));
    screen.assert_role("heading", "Sharing");
}

#[test]
fn a_follow_link_the_worker_refuses_shares_nothing_and_says_why() {
    let approve = GrantsAction::AcceptFollow {
        code: CODE.into(),
        learner: ROBIN.into(),
        notice: 3,
    };
    let why = "each learner shares with at most 5 people";
    let mut screen = signed_in(
        InvitationKind::FollowLearner,
        &[
            guardian_reads(&guardian_page()),
            refuses(GRANTS_PATH, &approve, why),
        ],
    );
    // One learner: named, with nothing to pick.
    assert_has(&words(&screen), &["For Robin."]);
    screen.pick("agree", "true");
    screen.click("Approve");
    screen.assert_role("alert", "Each learner shares with at most 5 people.");
    assert!(!screen.ran(&invitation::forget_js()));
}

#[test]
fn a_guardian_with_no_learner_adds_one_then_approves_for_them() {
    let mut empty = guardian_page();
    empty.learners.clear();
    let add = GuardianAction::AddLearner {
        nickname: "Robin".into(),
        avatar: "eel".into(),
    };
    let approve = GrantsAction::AcceptFollow {
        code: CODE.into(),
        learner: ROBIN.into(),
        notice: 3,
    };
    let mut screen = signed_in(
        InvitationKind::FollowLearner,
        &[
            guardian_reads(&empty),
            posts(GUARDIAN_PATH, &add, &guardian_page()),
        ],
    );
    assert_has(&words(&screen), &["First, set up your family"]);
    assert!(!screen.has_role("button", "Approve"));
    screen.type_in("nickname", " Robin ");
    screen.submit("Nickname");
    assert_has(&words(&screen), &["For Robin."]);
    screen.pick("agree", "true");
    screen.click("Approve");
    assert!(screen.ran(&call(GRANTS_PATH, Some(&approve))));
}

#[test]
fn a_share_link_is_accepted_by_its_expert_or_the_reason_is_said() {
    let accept = GrantsAction::AcceptShare { code: CODE.into() };
    let page: GrantsPage = part(GRANTS, "page");
    let mut works = signed_in(
        InvitationKind::ShareLearner,
        &[posts(GRANTS_PATH, &accept, &page)],
    );
    works.click("Accept");
    assert!(works.ran(&call(GRANTS_PATH, Some(&accept))));
    assert!(works.ran(&invitation::forget_js()));
    assert!(!works.has_role("heading", "Invitation"));
    let mut refused = signed_in(
        InvitationKind::ShareLearner,
        &[refuses(GRANTS_PATH, &accept, "only experts can accept")],
    );
    refused.click("Accept");
    refused.assert_role("alert", "Only experts can accept.");
    assert!(!refused.ran(&invitation::forget_js()));
}
