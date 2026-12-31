//! Sharing used on the pretend device: what a guardian presses and what
//! the Worker is asked, so nothing is shared that they didn't approve.

use super::*;
use crate::grants::wire::GRANTS_PATH;
use crate::learner_session::NOW_JS;
use crate::test_device::{Screen, assert_has};
use crate::test_worker::{
    TOKEN, answer, call, guardian_page, part, posted, posts, reads, refuses, words,
};
use serde_json::json;

const GRANTS: &str = include_str!("../../../../blue_eel_manage_worker/tests/grants-wire.json");
const ROBIN: &str = "5c1f0d6b2a9e4f7c8d3b1a0e9f8c7d6b";
const KIT: &str = "l-kit";

/// The Worker's page with no code just made.
fn grants_page() -> GrantsPage {
    let mut page: GrantsPage = part(GRANTS, "page");
    page.code = None;
    page
}

/// Robin and Kit.
fn learners() -> Vec<LearnerProfile> {
    let robin = guardian_page().learners.remove(0);
    let kit = LearnerProfile {
        id: KIT.into(),
        nickname: "Kit".into(),
        ..robin.clone()
    };
    vec![robin, kit]
}

#[component]
fn Sharing(only_waiting: bool) -> Element {
    let notice_items = guardian_page().notice_items;
    rsx! { GuardianGrants { token: TOKEN, learners: learners(), notice_items, only_waiting } }
}

/// Sharing with `page` read first and `then` answering the rest.
fn screen(page: &GrantsPage, then: &[(String, String)]) -> Screen {
    let mut answers = vec![reads(GRANTS_PATH, page)];
    answers.extend_from_slice(then);
    Screen::new(
        Sharing,
        SharingProps {
            only_waiting: false,
        },
        &answers,
    )
}

/// The two ways to share on their own, each asking the Worker as the
/// Sharing view does.
#[component]
fn LinkOnly() -> Element {
    let on_action = move |action: GrantsAction| {
        spawn(async move {
            let _ = grants::send(TOKEN, Some(&action)).await;
        });
    };
    rsx! {
        ShareLinkForm { learners: learners(), notice: 17, notice_items: Vec::new(), busy: false, on_action }
    }
}

#[test]
fn approving_answers_that_request_with_the_notice_the_guardian_read() {
    let approve = GrantsAction::Approve {
        request: "r1".into(),
        label: "Ana".into(),
        notice: 17,
    };
    let mut after = grants_page();
    after.waiting.clear();
    let mut screen = screen(&grants_page(), &[posts(GRANTS_PATH, &approve, &after)]);
    screen.type_in("their-label", " Ana ");
    screen.click("Approve sharing Robin with ana@example.com");
    assert!(screen.ran(&call(GRANTS_PATH, Some(&approve))));
    assert!(!words(&screen).contains("waits for you"));
}

#[test]
fn declining_approves_nothing() {
    let decline = GrantsAction::Decline {
        request: "r1".into(),
    };
    let mut after = grants_page();
    after.waiting.clear();
    let mut screen = screen(&grants_page(), &[posts(GRANTS_PATH, &decline, &after)]);
    screen.click("Decline sharing Robin with ana@example.com");
    assert!(screen.ran(&call(GRANTS_PATH, Some(&decline))));
    assert_eq!(posted(&screen, GRANTS_PATH), 1);
}

#[test]
fn renewing_and_stopping_are_for_the_share_pressed() {
    let renew = GrantsAction::Renew {
        grant: "g1".into(),
        notice: 17,
    };
    let stop_live = GrantsAction::Revoke { grant: "g1".into() };
    let stop_waiting = GrantsAction::Revoke { grant: "g3".into() };
    let page = grants_page();
    let mut stopped = page.clone();
    stopped.given.retain(|g| g.id != "g3");
    let mut screen = screen(
        &page,
        &[
            posts(GRANTS_PATH, &renew, &page),
            posts(GRANTS_PATH, &stop_waiting, &stopped),
            refuses(GRANTS_PATH, &stop_live, "try again in a minute"),
        ],
    );
    screen.click("Renew sharing Robin with Ana, school therapist");
    assert!(screen.ran(&call(GRANTS_PATH, Some(&renew))));
    screen.click("Stop sharing Robin with tea@example.com");
    assert!(!words(&screen).contains("tea@example.com"));
    // A stop that didn't go through says so and still lists the share.
    screen.click("Stop sharing Robin with Ana, school therapist");
    screen.assert_role("alert", "Try again in a minute.");
    screen.assert_role("button", "Stop sharing Robin with Ana, school therapist");
}

/// A share says what the guardian calls them; the email is looked up when
/// they ask (standards decision 0056).
#[test]
fn a_guardian_renames_who_they_share_with_and_looks_up_their_email() {
    let (rename, show) = (
        GrantsAction::SetLabel {
            grant: "g1".into(),
            label: "Ana".into(),
        },
        GrantsAction::ShowEmail { grant: "g1".into() },
    );
    let mut page = grants_page();
    page.signs_in_with = None;
    page.waiting.clear();
    let mut renamed = page.clone();
    let live = renamed.given.iter_mut().find(|g| g.id == "g1").unwrap();
    live.label = Some("Ana".into());
    let with = |email: Option<&str>| {
        let mut page = renamed.clone();
        page.signs_in_with = Some(SignsInWith {
            grant: "g1".into(),
            email: email.map(str::to_owned),
        });
        page
    };
    let mut screen = screen(
        &page,
        &[
            posts(GRANTS_PATH, &rename, &renamed),
            posts(GRANTS_PATH, &show, &with(Some("ana@new.example"))),
        ],
    );
    assert!(!screen.has_role("button", "Save"));
    screen.click("Rename Ana, school therapist");
    screen.click("Cancel");
    assert!(!screen.has_role("button", "Save"));
    screen.click("Rename Ana, school therapist");
    screen.type_in("their-label", " Ana ");
    screen.submit("What do you call them?");
    assert!(screen.ran(&call(GRANTS_PATH, Some(&rename))));
    assert!(!screen.has_role("button", "Save"));
    assert!(!words(&screen).contains("ana@new.example"));
    screen.click("Show current email of Ana");
    screen.assert_role("status", "Ana signs in with ana@new.example now.");
    assert_eq!(signs_in("Ana", None), "Ana has no confirmed email now.");
}

#[test]
fn sharing_by_email_waits_for_an_address_a_scope_and_the_tick() {
    let share = GrantsAction::Share {
        learner: KIT.into(),
        email: "bo@example.com".into(),
        label: String::new(),
        scopes: vec![Scope::Drawings],
        notice: 17,
    };
    let page = grants_page();
    let mut screen = screen(&page, &[posts(GRANTS_PATH, &share, &page)]);
    let off = "disabled=true>Share</button>";
    screen.pick("learner", KIT);
    screen.type_in("expert-email", " bo@example.com ");
    assert_has(&words(&screen), &[off]);
    screen.pick("agree", "true");
    assert!(!words(&screen).contains(off));
    // Progress starts ticked; with nothing ticked there is nothing to share.
    screen.tick("scope", "progress", false);
    assert_has(&words(&screen), &[off]);
    screen.tick("scope", "drawings", true);
    screen.submit("Share with an expert");
    assert!(screen.ran(&call(GRANTS_PATH, Some(&share))));
    // The next share is agreed to on its own.
    assert_has(&words(&screen), &[off]);
}

#[test]
fn a_share_link_for_an_expert_never_carries_setting_programs() {
    let for_teacher = GrantsAction::ShareLink {
        learner: ROBIN.into(),
        kind: Kind::Educator,
        scopes: vec![Scope::Progress, Scope::Programs],
        notice: 17,
    };
    let for_expert = GrantsAction::ShareLink {
        learner: ROBIN.into(),
        kind: Kind::Expert,
        scopes: vec![Scope::Progress],
        notice: 17,
    };
    let mut screen = Screen::new(LinkOnly, (), &[]);
    let off = "disabled=true>Make the link</button>";
    assert_has(&words(&screen), &[off]);
    screen.tick("scope", "programs", true);
    screen.pick("agree", "true");
    screen.submit("Make a share link");
    assert!(screen.ran(&call(GRANTS_PATH, Some(&for_teacher))));
    assert_has(&words(&screen), &[off]);
    // Ticked for a teacher, then the link is for an expert after all.
    screen.choose("share-kind", "expert");
    assert!(!words(&screen).contains("programs: setting"));
    screen.pick("agree", "true");
    screen.submit("Make a share link");
    assert!(screen.ran(&call(GRANTS_PATH, Some(&for_expert))));
}

#[test]
fn the_consent_form_names_this_share_and_todays_date() {
    let form = |today: &str| {
        let text = consent_form::fill(&Share {
            nickname: "Robin",
            grantee: Some("tea@example.com"),
            kind: Kind::Educator,
            scopes: crate::grants::TEACHING,
            today,
        });
        consent_form::download_js("blue-eel-consent-form-robin-educator.txt", &text)
    };
    let clock = (NOW_JS.to_owned(), "1797984000".to_owned());
    let download = "Download the consent form for Robin";
    let saved = (form("2026-12-23"), "saved".to_owned());
    let mut works = screen(&grants_page(), &[clock.clone(), saved]);
    works.click(download);
    assert!(works.ran(&form("2026-12-23")));
    assert!(!works.has_role("alert", ""));
    // A device that can't save it says so.
    let mut fails = screen(&grants_page(), &[clock]);
    fails.click(download);
    fails.assert_role("alert", "The form couldn't be saved on this device.");
}

#[test]
fn while_sharing_is_off_only_the_sharing_view_says_so() {
    let off = [(
        call::<()>(GRANTS_PATH, None),
        answer(503, &json!({ "error": "sharing isn't open yet" })),
    )];
    let view = |only_waiting| Screen::new(Sharing, SharingProps { only_waiting }, &off);
    view(false).assert_role("status", "Sharing isn't open yet.");
    // My learners stays as it is without sharing.
    assert!(view(true).roles().is_empty());
}

#[test]
fn my_learners_shows_only_what_waits() {
    let view = |page: &GrantsPage| {
        Screen::new(
            Sharing,
            SharingProps { only_waiting: true },
            &[reads(GRANTS_PATH, page)],
        )
    };
    let waiting = view(&grants_page());
    waiting.assert_role("heading", "1 request waits for you");
    assert!(!waiting.has_role("heading", "Shared now"));
    let mut quiet = grants_page();
    quiet.waiting.clear();
    assert!(view(&quiet).roles().is_empty());
}

#[test]
fn two_requests_are_counted() {
    let mut page = grants_page();
    let mut second = page.waiting[0].clone();
    second.id = "r2".into();
    page.waiting.push(second);
    screen(&page, &[]).assert_role("heading", "2 requests wait for you");
}
