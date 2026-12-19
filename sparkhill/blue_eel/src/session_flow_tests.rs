//! A guardian's timed learner session on the pretend device
//! (`test_device.rs`): what each screen shows and which guardian features
//! it hides. The sign-in round trip and the clock run in a browser, in
//! `e2e/learner-session.spec.ts`.

use crate::learner_session::{self as session, Session};
use crate::test_device::{Screen, app_at, assert_has};

const TOKEN: &str = "guardian-token";
const NOW: u64 = 1_800_000_000;

fn robin(ends_at: u64) -> Session {
    Session {
        learner: "l-robin".into(),
        nickname: "Robin".into(),
        avatar: "otter".into(),
        ends_at,
    }
}

fn boot(stored: Option<&Session>, token: Option<&str>, dev: bool) -> (String, String) {
    (
        session::boot_js(),
        serde_json::json!({ "stored": stored, "token": token, "error": null, "dev": dev })
            .to_string(),
    )
}

fn clock() -> (String, String) {
    (session::NOW_JS.to_owned(), NOW.to_string())
}

const PAGE: &str = r#"{"learners":[{"id":"l-robin","nickname":"Robin","avatar":"otter"},{"id":"l-sky","nickname":"Sky","avatar":"owl"}],"lengths":[15,30,45,60],"running":[]}"#;

fn guardian_page() -> (String, String) {
    (
        session::call_js(TOKEN, None),
        serde_json::json!({ "status": 200, "body": PAGE }).to_string(),
    )
}

fn open(answers: &[(String, String)]) -> Screen {
    app_at("/", answers)
}

#[test]
fn a_device_with_no_session_is_as_it_always_was() {
    let screen = open(&[boot(None, None, false), clock()]);
    let html = screen.html();
    assert_has(&html, &["href=\"/settings\"", "href=\"/sign-in\""]);
    assert!(!html.contains("learner-header"));
    // Level 0 sends nothing: boot reads only this device (its one request
    // needs a sign-in this tablet started, see learner_session.rs).
    assert!(!screen.ran_containing(session::SESSION_PATH));
    // With ON, the Sign in view offers Guardian sign-in to everyone.
    let mut screen = screen;
    screen.click("Sign in");
    assert_eq!(
        screen.html().contains("Guardian sign-in"),
        session::available(false)
    );
    // Guardian sign-in left the settings form (decision 0007 item 3).
    screen.click("Practice settings");
    assert!(!screen.html().contains("Guardian sign-in"));
}

#[test]
fn when_offered_the_sign_in_view_has_guardian_sign_in() {
    let mut screen = open(&[boot(None, None, true), clock()]);
    screen.click("Sign in");
    assert_has(&screen.html(), &["Guardian sign-in", "Expert sign-in"]);
    screen.click("Guardian sign-in");
    assert!(screen.ran(&session::sign_in_js(session::Purpose::Guardian)));
}

#[test]
fn a_signed_in_guardian_sets_the_session_up_and_the_learner_only_practices() {
    let start = session::call_js(TOKEN, Some(&session::start_action("l-sky", 15)));
    let ends_at = NOW + 15 * 60;
    let started = serde_json::json!({
        "status": 200,
        "body": format!(r#"{{"learner":"l-sky","ends_at":{ends_at}}}"#),
    })
    .to_string();
    let mut screen = open(&[
        boot(None, Some(TOKEN), true),
        clock(),
        guardian_page(),
        (start, started),
    ]);
    let html = screen.html();
    // Signing in opens Start a session, and the left bar lists only the
    // guardian's views (decision 0007 items 2 and 4).
    assert_has(
        &html,
        &[
            "id=\"start-session-title\"",
            "What to practice",
            "How long?",
            "15 minutes",
            "60 minutes",
            "Robin",
            "Sky",
            "aria-label=\"Otter\"",
            "No expert setup",
            "href=\"/learners\"",
            "href=\"/sharing\"",
            "Sign out",
            ">Guardian</span>",
        ],
    );
    assert!(!html.contains("href=\"/settings\""), "{html}");
    screen.pick("Sky", "l-sky");
    screen.pick("Words", "Words");
    screen.type_in("sequence", "hi, at");
    screen.pick("15 minutes", "15");
    screen.submit("Start");
    let sky = Session {
        learner: "l-sky".into(),
        nickname: "Sky".into(),
        avatar: "owl".into(),
        ends_at,
    };
    assert!(screen.ran(&session::save_js(&sky)));
    assert!(screen.ran_containing("hi, at"));
    let html = screen.html();
    // The learner sees only practice: the header names them, with the time
    // left and the Grown-up button, and there is no left bar at all.
    assert_has(
        &html,
        &[
            ">Learner</span>",
            ">Sky</span>",
            "15 minutes left",
            "role=\"timer\"",
            ">Grown-up</button>",
        ],
    );
    assert!(!html.contains("aria-label=\"Views\""), "{html}");
    assert!(!html.contains("aria-label=\"Menu\""), "{html}");
    assert!(!html.contains("href=\"/settings\""), "{html}");
}

#[test]
fn the_guardian_shares_one_learner_from_the_sharing_view() {
    let mut screen = open(&[boot(None, Some(TOKEN), true), clock(), guardian_page()]);
    screen.click("Sharing");
    let html = screen.html();
    assert_has(
        &html,
        &[
            "id=\"sharing-title\"",
            "Share with an expert",
            "to see Robin&#39;s practice",
        ],
    );
    screen.pick("learner", "l-sky");
    assert_has(&screen.html(), &["to see Sky&#39;s practice"]);
}

#[test]
fn a_guardian_view_before_sign_in_asks_the_guardian_to_sign_in() {
    let html = app_at("/learners", &[boot(None, None, true), clock()]).html();
    assert_has(&html, &["Sign in as a guardian", "Guardian sign-in"]);
    let html = app_at("/session", &[boot(None, None, true), clock()]).html();
    assert_has(&html, &["Sign in as a guardian", "Guardian sign-in"]);
}

#[test]
fn a_reload_during_a_session_stays_locked() {
    let mut screen = open(&[boot(Some(&robin(NOW + 600)), None, false), clock()]);
    let html = screen.html();
    assert_has(&html, &[">Robin</span>", "10 minutes left"]);
    assert!(!html.contains("href=\"/settings\""));
    // Grown-up asks Auth0 for the password again.
    screen.click("Grown-up");
    assert!(screen.ran(&session::sign_in_js(session::Purpose::Guardian)));
}

#[test]
fn signing_in_again_turns_guardian_features_back_on() {
    let end = session::call_js(TOKEN, Some(&session::end_action("l-robin")));
    let mut screen = open(&[
        boot(Some(&robin(NOW + 600)), Some(TOKEN), false),
        clock(),
        guardian_page(),
        (end.clone(), r#"{"status":200,"body":"{}"}"#.to_owned()),
    ]);
    let html = screen.html();
    assert_has(
        &html,
        &[
            "Guardian features are on",
            "href=\"/learners\"",
            "Lock and hand back",
            "End session now",
        ],
    );
    screen.click("Lock and hand back");
    assert!(!screen.html().contains("href=\"/learners\""));
}

#[test]
fn ending_now_tells_the_worker_and_signs_out() {
    let end = session::call_js(TOKEN, Some(&session::end_action("l-robin")));
    let mut screen = open(&[
        boot(Some(&robin(NOW + 600)), Some(TOKEN), false),
        clock(),
        guardian_page(),
        (end.clone(), r#"{"status":200,"body":"{}"}"#.to_owned()),
    ]);
    screen.click("End session now");
    assert!(screen.ran(&end));
    assert!(screen.ran(&session::sign_out_js()));
}

#[test]
fn someone_else_signing_in_cant_unlock() {
    let not_theirs = r#"{"learners":[],"lengths":[15,30,45,60],"running":[]}"#;
    let screen = open(&[
        boot(Some(&robin(NOW + 600)), Some(TOKEN), false),
        clock(),
        (
            session::call_js(TOKEN, None),
            serde_json::json!({ "status": 200, "body": not_theirs }).to_string(),
        ),
    ]);
    let html = screen.html();
    assert_has(
        &html,
        &[
            ">Robin</span>",
            "Only one of Robin&#39;s guardians can turn guardian features back on.",
        ],
    );
    assert!(!html.contains("href=\"/settings\""));
}

#[test]
fn a_session_found_after_its_time_signs_out() {
    let screen = open(&[boot(Some(&robin(NOW - 1)), None, false), clock()]);
    assert!(screen.ran(&session::sign_out_js()));
    assert!(!screen.html().contains("learner-header"));
}
