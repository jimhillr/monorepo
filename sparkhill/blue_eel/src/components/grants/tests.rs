//! The guardian's grants on the Worker's wire page, rendered with SSR.

use super::*;
use crate::grants::wire::GrantsPage;
use crate::guardian_mode::wire::GuardianPage;

const GRANTS: &str = include_str!("../../../../blue_eel_manage_worker/tests/grants-wire.json");
const GUARDIANS: &str =
    include_str!("../../../../blue_eel_manage_worker/tests/guardians-wire.json");

#[derive(serde::Deserialize)]
struct Wire<T> {
    page: T,
}

fn grants_page() -> GrantsPage {
    serde_json::from_str::<Wire<GrantsPage>>(GRANTS)
        .unwrap_or_else(|e| panic!("tests/grants-wire.json: {e}"))
        .page
}

fn guardian_page() -> GuardianPage {
    serde_json::from_str::<Wire<GuardianPage>>(GUARDIANS)
        .unwrap_or_else(|e| panic!("tests/guardians-wire.json: {e}"))
        .page
}

#[component]
fn Harness(page: GrantsPage) -> Element {
    let guardian = guardian_page();
    rsx! {
        GrantsPanel {
            page,
            learners: guardian.learners,
            notice_items: guardian.notice_items,
            error: None,
            busy: false,
            on_action: |_| {},
        }
    }
}

fn render(page: GrantsPage) -> String {
    let mut dom = VirtualDom::new_with_props(Harness, HarnessProps { page });
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom).replace("&#39;", "'")
}

#[test]
fn a_waiting_request_comes_first_with_approve_and_decline() {
    let html = render(grants_page());
    let waits = html.find("1 request waits for you").unwrap_or(usize::MAX);
    let shared = html.find("Shared now").unwrap_or(0);
    assert!(waits < shared, "requests come first");
    assert!(html.contains("ana@example.com, as an expert, asks to see Robin's drawings."));
    assert!(html.contains(">Approve</button>") && html.contains(">Decline</button>"));
    assert!(html.contains("Nothing is shared until you approve and sign Blue Eel's consent form."));
}

#[test]
fn a_share_waiting_for_the_signed_form_says_so_with_the_form_and_no_renew() {
    let html = render(grants_page());
    assert!(html.contains(
        "<strong>Robin</strong> is waiting for the signed form: you approved sharing progress, programs and practice sessions with tea@example.com, an educator."
    ));
    assert!(html.contains(
        "give it to tea@example.com. They upload it to Blue Eel, and only then is anything shared."
    ));
    assert!(html.contains(">Download the consent form</button>"));
    // Renew is for live shares only; both can be stopped.
    assert_eq!(html.matches(">Renew</button>").count(), 1);
    assert_eq!(html.matches(">Stop sharing</button>").count(), 2);
}

/// While a request is open the guardian sees the name, the email and the
/// day they were given (standards PID-105).
#[test]
fn a_named_share_waiting_for_its_form_still_shows_the_email() {
    let mut page = grants_page();
    for grant in &mut page.given {
        grant.label = Some("Ms. Rivera".into());
    }
    let html = render(page);
    assert!(html.contains("practice sessions with Ms. Rivera, an educator."));
    assert_eq!(
        html.matches("Ms. Rivera signed in with tea@example.com on 20")
            .count(),
        1
    );
    // The live share shows the name alone.
    assert!(!html.contains("Ms. Rivera signed in with ana@"), "{html}");
}

#[test]
fn what_sharing_keeps_shows_before_every_approval_in_the_notices_words() {
    let html = render(grants_page());
    let says = "While a learner shares: the newest 3 drawings of each letter or word.";
    // Under the requests, and in both ways to share.
    assert_eq!(html.matches(says).count(), 3, "{html}");
    assert!(
        !html.contains("For each learner you add"),
        "level 0 items stay on My learners"
    );
    assert!(html.contains("I've read what sharing keeps, and I approve it."));
}

#[test]
fn each_grant_says_what_with_whom_until_when_with_renew_and_stop() {
    let html = render(grants_page());
    assert!(html.contains(
        "<strong>Robin</strong> shares progress and drawings with Ana, school therapist, an expert"
    ));
    assert!(html.contains(">Renew</button>") && html.contains(">Stop sharing</button>"));
}

/// Standards decision 0056: a live share holds no email to fall back on.
#[test]
fn someone_with_no_name_is_shown_by_what_they_are() {
    let mut page = grants_page();
    let mut given = page.given[0].clone();
    given.label = None;
    given.email = String::new();
    given.waiting_for_form = false;
    page.signs_in_with = Some(SignsInWith {
        grant: given.id.clone(),
        email: Some("ana@new.example".into()),
    });
    given.kind = Kind::Expert;
    page.given = vec![given.clone()];
    let html = render(page);
    assert!(html.contains(" with an expert, since "), "{html}");
    assert!(
        html.contains("An expert signs in with ana@new.example now."),
        "{html}"
    );
    given.kind = Kind::Educator;
    let mut page = grants_page();
    page.given = vec![given];
    assert!(render(page).contains(" with an educator, since "));
}

#[test]
fn a_link_just_made_shows_once_with_its_qr_code() {
    let html = render(grants_page());
    assert!(html.contains("Your follow link"));
    assert!(html.contains("https://blue-eel.jimhillr.com/join#code=ABCDEFGHJK"));
    assert!(html.contains("invitation-qr"));
    let mut quiet = grants_page();
    quiet.code = None;
    assert!(!render(quiet).contains("invitation-qr"));
}

#[test]
fn with_nothing_shared_the_guardian_reads_so_and_can_share_two_ways() {
    let mut page = grants_page();
    page.waiting.clear();
    page.given.clear();
    page.code = None;
    let html = render(page);
    assert!(!html.contains("waits for you"));
    assert!(html.contains("You don't share any learner."));
    assert!(html.contains("Share with an expert") && html.contains("Make a share link"));
    // Nothing is sent before the guardian ticks the notice.
    assert!(
        html.contains(r#"type="submit" disabled"#) || html.contains("disabled=true"),
        "{html}"
    );
}

#[test]
fn a_learner_shared_five_times_offers_no_more() {
    let mut page = grants_page();
    let one = page.given[0].clone();
    page.given = (0..MAX_GRANTS)
        .map(|i| Given {
            id: format!("g{i}"),
            ..one.clone()
        })
        .collect();
    let html = render(page);
    assert!(html.contains("at most 5 experts or educators"));
    assert!(!html.contains("Make a share link"));
}
