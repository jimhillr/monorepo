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
    assert_has(&html, &["aria-label=\"Settings\""]);
    assert!(!html.contains("session-bar"));
    // Level 0 sends nothing: boot reads only this device (its one request
    // needs a sign-in this tablet started, see learner_session.rs).
    assert!(!screen.ran_containing(session::SESSION_PATH));
    // With ON, the settings panel offers Guardian sign-in to everyone.
    let mut screen = screen;
    screen.click("Settings");
    assert_eq!(
        screen.html().contains("Guardian sign-in"),
        session::available(false)
    );
}

#[test]
fn when_offered_the_settings_panel_has_guardian_sign_in() {
    let mut screen = open(&[boot(None, None, true), clock()]);
    screen.click("Settings");
    assert_has(&screen.html(), &["Learner session", "Guardian sign-in"]);
    screen.click("Guardian sign-in");
    assert!(screen.ran(&session::sign_in_js(session::Purpose::Guardian)));
}

#[test]
fn a_signed_in_guardian_picks_a_length_and_the_learner_taps_their_picture() {
    let start = session::call_js(TOKEN, Some(&session::start_action("l-robin", 15)));
    let ends_at = NOW + 15 * 60;
    let started = serde_json::json!({
        "status": 200,
        "body": format!(r#"{{"learner":"l-robin","ends_at":{ends_at}}}"#),
    })
    .to_string();
    let mut screen = open(&[
        boot(None, Some(TOKEN), true),
        clock(),
        guardian_page(),
        (start, started),
    ]);
    let html = screen.html();
    assert_has(
        &html,
        &[
            "aria-label=\"Start a learner session\"",
            "How long?",
            "15 minutes",
            "60 minutes",
            "Robin",
            "Sky",
            "aria-label=\"Otter\"",
            "Cancel and sign out",
        ],
    );
    screen.pick("minutes", "15");
    screen.click("Robin");
    assert!(screen.ran(&session::save_js(&robin(ends_at))));
    let html = screen.html();
    assert_has(
        &html,
        &[
            "Robin is practicing",
            "15 minutes left",
            "role=\"timer\"",
            ">Guardian</button>",
        ],
    );
    // Guardian features are hidden: the settings button and the picker.
    assert!(!html.contains("aria-label=\"Settings\""), "{html}");
    assert!(!html.contains("Start a learner session"));
}

#[test]
fn a_reload_during_a_session_stays_locked() {
    let mut screen = open(&[boot(Some(&robin(NOW + 600)), None, false), clock()]);
    let html = screen.html();
    assert_has(&html, &["Robin is practicing", "10 minutes left"]);
    assert!(!html.contains("aria-label=\"Settings\""));
    // Guardian asks Auth0 for the password again.
    screen.click("Guardian");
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
            "aria-label=\"Settings\"",
            "Lock and hand back",
            "End session now",
        ],
    );
    screen.click("Lock and hand back");
    assert!(!screen.html().contains("aria-label=\"Settings\""));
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
            "Robin is practicing",
            "Only one of Robin&#39;s guardians can turn guardian features back on.",
        ],
    );
    assert!(!html.contains("aria-label=\"Settings\""));
}

#[test]
fn a_session_found_after_its_time_signs_out() {
    let screen = open(&[boot(Some(&robin(NOW - 1)), None, false), clock()]);
    assert!(screen.ran(&session::sign_out_js()));
    assert!(!screen.html().contains("session-bar"));
}
