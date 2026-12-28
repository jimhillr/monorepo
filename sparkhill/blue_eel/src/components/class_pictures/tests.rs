//! A class tablet on the pretend device (`test_device.rs`): from My class
//! to the class's pictures, a learner's three pictures and their session,
//! answered from the Worker's `tests/schools-wire.json`.

use crate::account;
use crate::guardian_mode::wire::GUARDIAN_PATH;
use crate::learner_session::{self as session, Session, call_path_js};
use crate::programs::wire::PROGRAMS_PATH;
use crate::schools::FLAGS_PATH;
use crate::schools::wire::SCHOOLS_PATH;
use crate::test_device::{Screen, app_at, assert_has};
use serde_json::{Value, json};

const TOKEN: &str = "t0ken";
/// 2026-12-23, before Room 4 ends.
const NOW: u64 = 1_797_984_000;
const ROBIN: &str = "0a1b2c3d4e5f60718293a4b5c6d7e8f9";

fn file(name: &str) -> Value {
    let text = match name {
        "schools" => include_str!("../../../../blue_eel_manage_worker/tests/schools-wire.json"),
        "guardians" => include_str!("../../../../blue_eel_manage_worker/tests/guardians-wire.json"),
        _ => include_str!("../../../../blue_eel_manage_worker/tests/programs-wire.json"),
    };
    serde_json::from_str::<Value>(text).unwrap()["page"].clone()
}

fn answer(status: i64, body: &Value) -> String {
    json!({ "status": status, "body": body.to_string() }).to_string()
}

fn robin() -> Session {
    Session {
        learner: ROBIN.into(),
        nickname: "Robin".into(),
        avatar: "otter".into(),
        ends_at: NOW + 1800,
        shares: true,
        drawings: false,
        school: true,
    }
}

/// The app at `/class` with a teacher signed in, their class's picture
/// codes `on`, and `then` answering what is sent.
fn tablet(codes: bool, stored: Option<&Session>, then: &[(String, String)]) -> Screen {
    let mut schools = file("schools");
    if !codes {
        for learner in schools["schools"][0]["classes"][0]["learners"]
            .as_array_mut()
            .unwrap()
        {
            learner["pictures"] = json!([]);
        }
    }
    let mut adult = file("guardians");
    adult["adult"]["educator"] = json!(true);
    let mut programs = file("programs");
    programs["learners"][0]["id"] = json!(ROBIN);
    let boot = json!({ "stored": stored, "token": TOKEN, "dev": true, "back": "/class" });
    let who = json!({ "sub": "auth0|t", "roles": ["educator"], "waiting": {} });
    let flags = json!({ "flags": { "school_accounts": "on" }, "persona": null });
    let get = |path: &str, body: &Value| (call_path_js(path, TOKEN, None), answer(200, body));
    let mut answers = vec![
        (session::boot_js(), boot.to_string()),
        (session::NOW_JS.to_owned(), NOW.to_string()),
        get(account::PATH, &who),
        get(GUARDIAN_PATH, &adult),
        get(PROGRAMS_PATH, &programs),
        get(FLAGS_PATH, &flags),
        get(SCHOOLS_PATH, &schools),
    ];
    answers.extend_from_slice(then);
    app_at("/", &answers)
}

fn start(pictures: &[&str], reply: &str) -> (String, String) {
    let pictures: Vec<String> = pictures.iter().map(|&p| p.to_owned()).collect();
    let action = session::school_start_action(ROBIN, 30, &pictures);
    (session::call_js(TOKEN, Some(&action)), reply.to_owned())
}

fn started() -> String {
    answer(
        200,
        &json!({ "learner": ROBIN, "ends_at": NOW + 1800, "shares": true }),
    )
}

fn words(screen: &Screen) -> String {
    screen.html().replace("&#39;", "'")
}

#[test]
fn a_learner_taps_their_picture_and_practices_their_program() {
    let mut screen = tablet(false, None, &[start(&[], &started())]);
    assert_has(&words(&screen), &["id=\"my-class-title\"", "How long?"]);
    screen.submit("How long?");
    let html = words(&screen);
    assert_has(&html, &["Tap your picture", ">Room 4</span>", "Grown-up"]);
    screen.assert_role("button", "Robin");
    // Nothing of the teacher's is left on the page.
    for gone in ["my-class-title", "href=", "Take out Robin", "Sign out"] {
        assert!(!html.contains(gone), "{gone}: {html}");
    }
    screen.click("Robin");
    let html = words(&screen);
    assert_has(&html, &[">Robin</span>", "30 minutes left"]);
    assert!(!html.contains("Tap your picture"));
    // Kept as a session at school, on the program their teacher set.
    assert!(screen.ran(&session::save_js(&robin())));
    let program = file("programs")["learners"][0]["program"].clone();
    let practice: Vec<&str> = program["practice"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(Value::as_str)
        .collect();
    assert!(screen.ran_containing(&practice.join(", ")));
}

#[test]
fn with_picture_codes_three_wrong_taps_start_nothing_and_begin_again() {
    let no = json!({ "error": "those aren't that learner's three pictures; try again" });
    let mut screen = tablet(
        true,
        None,
        &[
            start(&["fox", "eel", "dog"], &answer(403, &no)),
            start(&["bee", "owl", "cat"], &started()),
        ],
    );
    screen.submit("How long?");
    screen.click("Robin");
    assert_has(
        &words(&screen),
        &["Robin, tap your three pictures", "0 of 3"],
    );
    screen.click("Fox");
    assert_has(&words(&screen), &["1 of 3"]);
    screen.click("That's not me");
    assert_has(&words(&screen), &["Tap your picture"]);
    screen.click("Robin");
    for picture in ["Fox", "Eel", "Dog"] {
        screen.click(picture);
    }
    assert_has(&words(&screen), &["three pictures; try again", "0 of 3"]);
    for picture in ["Bee", "Owl", "Cat"] {
        screen.click(picture);
    }
    assert_has(&words(&screen), &[">Robin</span>", "30 minutes left"]);
}

#[test]
fn only_a_teacher_of_theirs_turns_the_features_back_on() {
    let end = session::call_js(TOKEN, Some(&session::end_action(&robin())));
    let ended = (end.clone(), answer(200, &json!({})));
    let mut screen = tablet(true, Some(&robin()), &[ended]);
    let html = words(&screen);
    assert_has(&html, &["Teacher features are on", ">Educator</span>"]);
    screen.click("End session now");
    assert!(screen.ran(&end));

    let sky = Session {
        learner: "someone-else".into(),
        nickname: "Sky".into(),
        ..robin()
    };
    let html = words(&tablet(true, Some(&sky), &[]));
    assert_has(&html, &["Only Sky's teacher can turn a teacher's features"]);
    assert!(!html.contains("Teacher features are on"));
}
