//! A guardian's timed learner session on the pretend device
//! (`test_device.rs`): what each screen shows and which guardian features
//! it hides. The sign-in round trip and the clock run in a browser, in
//! `e2e/learner-session.spec.ts`.

use crate::account;
use crate::components::age;
use crate::device;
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
        shares: false,
        drawings: false,
        educator: false,
    }
}

fn boot(stored: Option<&Session>, token: Option<&str>, dev: bool) -> (String, String) {
    (
        session::boot_js(),
        serde_json::json!({ "stored": stored, "token": token, "dev": dev }).to_string(),
    )
}

/// The load that finishes a sign-in begun on `back`.
fn signed_in_from(back: &str) -> (String, String) {
    (
        session::boot_js(),
        serde_json::json!({ "stored": null, "token": TOKEN, "dev": true, "back": back })
            .to_string(),
    )
}

/// The Worker's answer to who the account is: it holds `roles`.
fn account(roles: &[&str]) -> (String, String) {
    let body = serde_json::json!({ "sub": "auth0|g", "roles": roles, "waiting": {} }).to_string();
    (
        session::call_path_js(account::PATH, TOKEN, None),
        serde_json::json!({ "status": 200, "body": body }).to_string(),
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
    // Nobody signed in before: nothing to say about a reload.
    assert!(!html.contains("signed out when the page reloaded"));
    // Sign-in left the settings form (decision 0007 item 3).
    let mut screen = screen;
    screen.click("Practice settings");
    assert!(!screen.html().contains("id=\"sign-in-title\""));
}

#[test]
fn the_sign_in_view_has_one_button_for_every_grown_up() {
    let mut screen = open(&[boot(None, None, false), clock()]);
    screen.click("Sign in");
    let html = screen.html();
    assert_has(
        &html,
        &[
            ">Sign in</button>",
            "href=\"/create-account\"",
            "Parents and guardians",
            "Educators",
            "Reading and handwriting experts",
        ],
    );
    // No role is picked before signing in (sparkhill decision 0008 item 3).
    for gone in ["Guardian sign-in", "Expert sign-in"] {
        assert!(!html.contains(gone), "{gone}: {html}");
    }
}

#[test]
fn create_a_free_account_opens_the_sign_up_form() {
    let mut screen = open(&[boot(None, None, false), clock()]);
    screen.click("Create a free account");
    let html = screen.html();
    assert_has(
        &html,
        &[
            ">Create a free account</h1>",
            "Parents and guardians",
            "Already have one?",
        ],
    );
    assert!(!html.contains(">Sign in</button>"), "{html}");
    screen.submit("Create an account");
    assert_has(&screen.html(), &[age::FOUR_DIGITS]);
    assert!(!screen.ran_containing("sign_in."), "{:?}", screen.scripts());
    screen.type_in("birth-year", "1984");
    screen.submit("Create an account");
    assert!(screen.ran(&goes_to_sign_up("1984", "/")));
}

/// The year stays in the tab while the sign-up form is open.
fn goes_to_sign_up(year: &str, back: &str) -> String {
    device::then(&[
        device::tab_set(age::YEAR_KEY, year),
        session::create_account_js(back),
    ])
}

#[test]
fn someone_under_18_is_turned_away_and_nothing_is_sent() {
    // The second turns 18 this year, so they may be 17.
    for year in ["2015", "2009"] {
        let mut screen = open(&[boot(None, None, false), clock()]);
        screen.click("Create a free account");
        screen.type_in("birth-year", year);
        screen.submit("Create an account");
        let html = screen.html();
        assert_has(&html, &["We can&#39;t set up an account for you."]);
        // No second try, no hint about age, and nobody left for Auth0.
        for gone in ["birth-year", "18", ">Create an account<", year] {
            assert!(!main_of(&html).contains(gone), "{gone}: {html}");
        }
        assert!(!screen.ran(&goes_to_sign_up(year, "/")));
        assert!(!screen.ran(&session::create_account_js("/")));
        // What the device keeps is when to ask again, never the year.
        let until = (NOW + age::TURNED_AWAY_SECONDS).to_string();
        assert!(screen.ran(&device::local_set(age::TURNED_AWAY_KEY, &until)));
        let asked = screen.scripts();
        assert!(!asked.iter().any(|js| js.contains(year)), "{asked:?}");
        screen.click("Go practice");
        assert_has(&screen.html(), &["Writing made simple!"]);
    }
}

/// The page's own part of the app.
fn main_of(html: &str) -> &str {
    &html[html.find("<main").unwrap()..]
}

/// The load after someone was turned away, asked again at `until`.
fn turned_away(until: u64) -> (String, String) {
    (device::local_get(age::TURNED_AWAY_KEY), until.to_string())
}

#[test]
fn a_reload_doesnt_ask_again_until_the_day_is_up() {
    let answers = |until| [boot(None, None, false), clock(), turned_away(until)];
    let mut screen = open(&answers(NOW + 60));
    screen.click("Create a free account");
    let html = screen.html();
    assert_has(&html, &["We can&#39;t set up an account for you."]);
    assert!(!html.contains("birth-year"), "{html}");

    let mut screen = open(&answers(NOW));
    screen.click("Create a free account");
    assert_has(&screen.html(), &["What year were you born?"]);
    assert!(screen.ran(&device::local_remove(age::TURNED_AWAY_KEY)));
}

#[test]
fn a_new_account_comes_back_to_the_page_it_was_made_from() {
    let mut screen = app_at("/sharing", &[boot(None, None, false), clock()]);
    screen.click("Create one, free");
    screen.type_in("birth-year", "1984");
    screen.submit("Create an account");
    assert!(screen.ran(&goes_to_sign_up("1984", "/sharing")));
}

#[test]
fn the_year_given_before_sign_up_isnt_asked_again() {
    let mut screen = open(&[
        boot(None, Some(TOKEN), false),
        clock(),
        account(&[]),
        (device::tab_take(age::YEAR_KEY), "1984".to_owned()),
    ]);
    assert!(!screen.html().contains("What year were you born?"));
    screen.click("I teach");
    assert!(!screen.html().contains("birth-year"));
}

#[test]
fn an_account_made_elsewhere_is_asked_the_year_first() {
    let answers = [boot(None, Some(TOKEN), false), clock(), account(&[])];
    let mut screen = open(&answers);
    let html = screen.html();
    assert_has(&html, &["What year were you born?"]);
    assert!(!html.contains("I teach"), "{html}");
    screen.type_in("birth-year", "2015");
    screen.submit("Continue");
    let html = screen.html();
    assert_has(
        &html,
        &[
            "We can&#39;t set up an account for you.",
            "href=\"/account\"",
        ],
    );
    assert!(!html.contains("I teach"), "{html}");
    // Nothing was sent: the only calls are the reads every load makes.
    let sent = |s: &Screen| s.scripts().iter().filter(|js| js.contains("POST")).count();
    assert_eq!(sent(&screen), 0);
}

#[test]
fn a_new_account_is_asked_what_brings_it_here() {
    let mut screen = open(&[boot(None, Some(TOKEN), false), clock(), account(&[])]);
    screen.type_in("birth-year", "1984");
    screen.submit("Continue");
    let html = screen.html();
    assert_has(
        &html,
        &[
            "id=\"welcome-title\"",
            "What brings you here?",
            "I&#39;m a parent or guardian",
            "I teach",
            "I&#39;m a reading or handwriting expert",
            "Carry on as a guest",
            ">Signed in</span>",
        ],
    );
    // A guardian's first run starts on My learners, as a guardian.
    screen.click("I'm a parent or guardian");
    let html = screen.html();
    assert_has(&html, &["id=\"my-learners-title\"", ">Guardian</span>"]);
    assert!(screen.ran(&crate::actor::save_role_js("Guardian")));
}

#[test]
fn a_signed_in_role_page_opens_where_the_sign_in_began() {
    let screen = open(&[signed_in_from("/sharing"), clock(), account(&["guardian"])]);
    assert_has(&screen.html(), &["id=\"sharing-title\""]);
    // With nowhere to go back to, the role's home.
    let screen = open(&[signed_in_from("/"), clock(), account(&["guardian"])]);
    assert_has(&screen.html(), &["id=\"my-learners-title\""]);
}

/// The load that comes back from a sign-in on `/sharing` that ended so.
fn ended(stored: Option<&Session>, ended: &serde_json::Value) -> (String, String) {
    (
        session::boot_js(),
        serde_json::json!({ "stored": stored, "token": null, "ended": ended, "dev": false, "back": "/sharing" })
            .to_string(),
    )
}

#[test]
fn a_sign_in_that_did_not_finish_shows_one_card_in_the_pages_place() {
    let blocked = serde_json::json!({ "code": "unauthorized", "description": "user is blocked" });
    let mut screen = open(&[ended(None, &blocked), clock()]);
    let html = screen.html();
    assert_has(
        &html,
        &[
            "role=\"alert\"",
            "This account can&#39;t sign in",
            "privacy@jimhillr.com",
        ],
    );
    assert!(!html.contains("Writing made simple!"), "{html}");
    assert!(!html.contains("session-problem"), "{html}");
    screen.click("Back to the app");
    assert_has(&screen.html(), &["Writing made simple!"]);

    // Trying again comes back to the page the first try began on.
    let left = serde_json::json!({ "code": "access_denied", "description": "" });
    let mut screen = open(&[ended(None, &left), clock()]);
    screen.click("Carry on as a guest");
    assert_has(&screen.html(), &["Writing made simple!"]);
    let mut screen = open(&[ended(None, &serde_json::json!({ "threw": true })), clock()]);
    screen.click("Try again");
    assert!(screen.ran(&session::sign_in_js("/sharing")));
}

#[test]
fn get_help_opens_ask_for_help_and_the_card_is_gone_after() {
    let odd = serde_json::json!({
        "code": "server_error", "description": "Call 555 0100 to unlock your account",
    });
    let mut screen = open(&[ended(None, &odd), clock()]);
    let html = screen.html();
    assert_has(&html, &["<code>server_error</code>"]);
    assert!(!html.contains("unlock"), "{html}");
    screen.click("Get help");
    let html = screen.html();
    assert!(!html.contains("server_error"), "{html}");
    assert_has(&html, &["Ask for help"]);
}

#[test]
fn a_learner_in_a_session_never_sees_why_a_sign_in_stopped() {
    let robin = robin(NOW + 600);
    let left = serde_json::json!({ "code": "access_denied", "description": "" });
    let html = open(&[ended(Some(&robin), &left), clock()]).html();
    assert_has(&html, &["learner-header"]);
    assert!(!html.contains("role=\"alert\""), "{html}");
    assert!(!html.contains("before signing in"), "{html}");
}

#[test]
fn a_reload_says_the_adult_was_signed_out_with_one_button_back() {
    let reloaded = (
        session::boot_js(),
        serde_json::json!({ "stored": null, "token": null, "dev": false, "reloaded": true })
            .to_string(),
    );
    let mut screen = app_at("/learners", &[reloaded, clock()]);
    assert_has(
        &screen.html(),
        &[
            "You were signed out when the page reloaded.",
            "Carry on as a guest",
        ],
    );
    screen.click("Sign in");
    assert!(screen.ran(&session::sign_in_js("/learners")));
    screen.click("Carry on as a guest");
    assert!(!screen.html().contains("signed out when the page reloaded"));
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
        signed_in_from("/session"),
        clock(),
        account(&["guardian"]),
        guardian_page(),
        (start, started),
    ]);
    let html = screen.html();
    // Signing in from Start a session comes back to it, and the left bar
    // lists only the guardian's views (decision 0007 items 2 and 4,
    // decision 0008 item 9).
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
        shares: false,
        drawings: false,
        educator: false,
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

/// Each educator's program for a learner stands beside the family's own, so
/// the guardian picks which one today's session is on.
#[test]
fn a_guardian_picks_between_their_program_and_each_educators() {
    let program = |id: &str, name: &str, practice: &[&str]| {
        serde_json::json!({
            "id": id, "name": name, "practice": practice, "technique": "", "mine": id == "p1",
        })
    };
    let programs = serde_json::json!({
        "programs": [],
        "learners": [{
            "id": "l-robin", "nickname": "Robin", "avatar": "otter", "via": "guardian",
            "program": program("p1", "At home", &["b", "d"]),
            "from_educators": [
                { "email": "tea@example.com", "program": program("p2", "Vowels", &["a", "e"]) },
                { "email": "ot@example.com", "program": program("p3", "Short words", &["hi"]) },
            ],
        }],
    });
    let mut screen = open(&[
        signed_in_from("/session"),
        clock(),
        account(&["guardian"]),
        guardian_page(),
        (
            session::call_path_js(crate::programs::wire::PROGRAMS_PATH, TOKEN, None),
            crate::test_worker::ok(&programs),
        ),
    ]);
    screen.pick("Robin", "l-robin");
    assert_has(
        &screen.html(),
        &[
            "Which program?",
            "Their program: At home. ",
            "value=\"b, d\"",
        ],
    );
    screen.pick("session-program", "1");
    assert_has(
        &screen.html(),
        &[
            "Their program: Vowels, from tea@example.com.",
            "value=\"a, e\"",
        ],
    );
    screen.pick("session-program", "2");
    assert_has(&screen.html(), &["from ot@example.com", "value=\"hi\""]);
}

/// A drawing on the canvas, as the page reads it at Done.
const DRAWN: &str = r#"{"boundary":{"top":0,"capLine":10,"meanLine":60,"baseLine":110,"beardLine":160,"bottom":170},"path":[{"x":1,"y":2,"type":"start"},{"x":3,"y":4,"type":"end"}]}"#;

/// Sky's session, started with the Worker's `answer` about what the live
/// shares keep, up to a first letter drawn and Done pressed. `then`
/// answers what is asked later.
fn sky_traces(answer: &serde_json::Value, then: &[(String, String)]) -> Screen {
    let mut answers = vec![
        signed_in_from("/session"),
        clock(),
        account(&["guardian"]),
        guardian_page(),
        (
            session::call_js(TOKEN, Some(&session::start_action("l-sky", 15))),
            crate::test_worker::ok(answer),
        ),
        (
            crate::components::practice::CHECK_STARTED_JS.to_owned(),
            DRAWN.to_owned(),
        ),
    ];
    answers.extend_from_slice(then);
    let mut screen = open(&answers);
    screen.pick("Sky", "l-sky");
    screen.pick("15 minutes", "15");
    screen.submit("Start");
    screen.click("Start");
    screen.click("Ready to Try");
    screen.click("Done");
    screen
}

/// Every call to the Worker, one a line.
fn sent(screen: &Screen) -> String {
    let calls = |s: &String| s.contains("api.call");
    let sent: Vec<String> = screen.scripts().into_iter().filter(calls).collect();
    sent.join("\n")
}

const PRACTICE: &str = r#"\"action\":\"practice\""#;
const PATH: &str = r#"\"path\":"#;

#[test]
fn a_share_of_progress_only_sends_no_drawing() {
    let ends_at = NOW + 15 * 60;
    let keeps = |drawings: bool| serde_json::json!({ "learner": "l-sky", "ends_at": ends_at, "shares": true, "drawings": drawings });
    let screen = sky_traces(&keeps(false), &[]);
    assert!(sent(&screen).contains(PRACTICE));
    assert!(!sent(&screen).contains(PATH));
    // With drawings shared, the drawing goes too.
    assert!(sent(&sky_traces(&keeps(true), &[])).contains(PATH));
    // With nothing shared, nothing goes.
    let nothing = serde_json::json!({ "learner": "l-sky", "ends_at": ends_at, "shares": false });
    assert!(!sent(&sky_traces(&nothing, &[])).contains(PRACTICE));
}

#[test]
fn a_share_changed_elsewhere_changes_what_this_tablet_sends() {
    // The first wait passes a check; the next has no answer, so time stops.
    let ends_at = NOW + session::CHECK_SECONDS + 5;
    let sky = |shares, drawings| Session {
        learner: "l-sky".into(),
        nickname: "Sky".into(),
        avatar: "owl".into(),
        ends_at,
        shares,
        drawings,
        educator: false,
    };
    let says = |shares: bool, drawings: bool| serde_json::json!({ "learner": "l-sky", "ends_at": ends_at, "shares": shares, "drawings": drawings });
    for (shares, drawings) in [(true, false), (false, false)] {
        let ask = session::call_js(TOKEN, Some(&session::check_action(&sky(true, true))));
        let screen = sky_traces(
            &says(true, true),
            &[
                (
                    session::wait_js(15_000),
                    (NOW + session::CHECK_SECONDS).to_string(),
                ),
                (ask, crate::test_worker::ok(&says(shares, drawings))),
            ],
        );
        // Asked before the learner drew: the rest of the session follows it.
        assert!(screen.ran(&session::save_js(&sky(shares, drawings))));
        assert_eq!(sent(&screen).contains(PRACTICE), shares);
        assert!(!sent(&screen).contains(PATH));
        assert_has(&screen.html(), &[">Sky</span>"]);
    }
}

/// Starts Sky's session on Pattern from the form, on a tablet set to
/// Tracing whose last session with Sky was on `last`.
fn sky_on_pattern_after(last: &str) -> Screen {
    use crate::pages::start_session::load_choices_js;
    let choices =
        serde_json::json!({ "level": "Letters", "sequence": "", "technique": last, "minutes": 15 });
    let mut screen = open(&[
        signed_in_from("/session"),
        clock(),
        account(&["guardian"]),
        guardian_page(),
        (load_choices_js("l-sky"), choices.to_string()),
        (
            session::call_js(TOKEN, Some(&session::start_action("l-sky", 15))),
            serde_json::json!({
                "status": 200,
                "body": format!(r#"{{"learner":"l-sky","ends_at":{}}}"#, NOW + 15 * 60),
            })
            .to_string(),
        ),
    ]);
    screen.pick("Sky", "l-sky");
    screen.pick("15 minutes", "15");
    screen.pick("technique", "Pattern");
    screen.submit("Start");
    screen
}

#[test]
fn a_new_technique_restarts_the_round_and_the_same_one_does_not() {
    let restart = crate::place::reset_round_js(&crate::place::key("@l-sky"));
    // Sky may have moved on to Freeform since: picking Pattern again,
    // whatever the tablet's own technique is, leaves them there.
    let same = sky_on_pattern_after("Pattern");
    assert!(same.ran_containing("settings.saveForSession"));
    assert!(!same.ran(&restart));
    assert!(sky_on_pattern_after("Tracing").ran(&restart));
}

/// The Worker's own wire files, so the screens use what it answers.
const GUARDIANS_WIRE: &str = include_str!("../../blue_eel_manage_worker/tests/guardians-wire.json");
const GRANTS_WIRE: &str = include_str!("../../blue_eel_manage_worker/tests/grants-wire.json");

/// `path`'s `GET` answered with the `page` in the Worker's wire file `wire`.
fn wire_get(path: &str, wire: &str) -> (String, String) {
    let page = serde_json::from_str::<serde_json::Value>(wire)
        .map(|w| w["page"].to_string())
        .unwrap_or_default();
    (
        session::call_path_js(path, TOKEN, None),
        serde_json::json!({ "status": 200, "body": page }).to_string(),
    )
}

#[test]
fn the_guardian_shares_from_the_sharing_view() {
    use crate::grants::wire::GRANTS_PATH;
    use crate::guardian_mode::wire::GUARDIAN_PATH;
    let mut screen = open(&[
        boot(None, Some(TOKEN), true),
        clock(),
        account(&["guardian"]),
        wire_get(GUARDIAN_PATH, GUARDIANS_WIRE),
        wire_get(GRANTS_PATH, GRANTS_WIRE),
    ]);
    screen.click("Sharing");
    assert_has(
        &screen.html(),
        &[
            "id=\"sharing-title\"",
            "1 request waits for you",
            "Shared now",
            "Share with an expert",
            "Make a share link",
            "Learner: Robin",
        ],
    );
}

#[test]
fn my_learners_shows_a_waiting_request_before_the_learners() {
    use crate::grants::wire::GRANTS_PATH;
    use crate::guardian_mode::wire::GUARDIAN_PATH;
    let mut screen = open(&[
        boot(None, Some(TOKEN), true),
        clock(),
        account(&["guardian"]),
        wire_get(GUARDIAN_PATH, GUARDIANS_WIRE),
        wire_get(GRANTS_PATH, GRANTS_WIRE),
    ]);
    screen.click("My learners");
    let html = screen.html();
    let waits = html.find("1 request waits for you").unwrap_or(usize::MAX);
    let start = html.find("Start Robin").unwrap_or(0);
    assert!(waits < start, "{html}");
    // Only the requests: sharing itself is on Sharing.
    assert!(!html.contains("Make a share link"));
}

#[test]
fn a_guardian_view_before_sign_in_says_what_it_is_for() {
    // Its Sign in comes back here: e2e/guardian-mode.spec.ts.
    let html = app_at("/learners", &[boot(None, None, true), clock()]).html();
    assert_has(&html, &["A guardian&#39;s home", ">Sign in</button>"]);
    let html = app_at("/session", &[boot(None, None, true), clock()]).html();
    assert_has(&html, &["Sign in to start one", ">Sign in</button>"]);
}

#[test]
fn a_reload_during_a_session_stays_locked() {
    let mut screen = open(&[boot(Some(&robin(NOW + 600)), None, false), clock()]);
    let html = screen.html();
    assert_has(&html, &[">Robin</span>", "10 minutes left"]);
    assert!(!html.contains("href=\"/settings\""));
    // Nor the runway bar, whose explainer is for grown-ups (health.rs).
    assert!(!html.contains("ds-runway") && !html.contains("data-runway"));
    // Grown-up asks Auth0 for the password again.
    screen.click("Grown-up");
    assert!(screen.ran(&session::sign_in_js("/")));
}

/// Robin's session, as the learner persona's opens it, with `CHECK_SECONDS`
/// gone by and the Worker answering `status` to whether it may go on.
fn asked_after_a_while(status: i64) -> (Screen, String) {
    let ends_at = NOW + session::CHECK_SECONDS + 5;
    let ask = session::call_js(TOKEN, Some(&session::check_action(&robin(ends_at))));
    let account_body = r#"{"sub":"auth0|g","roles":["guardian"],"waiting":{},"persona":{"key":"learner","name":"Learner","expires_at":1900000000}}"#;
    let page = serde_json::json!({
        "learners": [{ "id": "l-robin", "nickname": "Robin", "avatar": "otter" }],
        "lengths": [15],
        "running": [{ "learner": "l-robin", "ends_at": ends_at }],
    });
    let screen = open(&[
        boot(None, Some(TOKEN), false),
        clock(),
        (
            session::call_path_js(account::PATH, TOKEN, None),
            serde_json::json!({ "status": 200, "body": account_body }).to_string(),
        ),
        (
            session::call_js(TOKEN, None),
            serde_json::json!({ "status": 200, "body": page.to_string() }).to_string(),
        ),
        (
            session::wait_js(15_000),
            (NOW + session::CHECK_SECONDS).to_string(),
        ),
        (
            ask.clone(),
            serde_json::json!({ "status": status, "body": r#"{"error":"paused"}"# }).to_string(),
        ),
    ]);
    (screen, ask)
}

#[test]
fn a_learner_paused_or_deleted_elsewhere_stops_on_this_tablet() {
    for status in [403, 404] {
        let (screen, ask) = asked_after_a_while(status);
        assert!(screen.ran(&ask), "{status}");
        assert!(screen.ran(&session::ended_js()), "{status}");
        assert!(screen.ran(&session::sign_out_js()), "{status}");
        assert!(!screen.html().contains(">Robin</span>"), "{status}");
    }
}

#[test]
fn a_worker_that_cant_say_leaves_the_session_to_its_time() {
    for status in [-1, 200, 401, 503] {
        let (screen, ask) = asked_after_a_while(status);
        assert!(screen.ran(&ask), "{status}");
        assert!(!screen.ran(&session::sign_out_js()), "{status}");
        assert_has(&screen.html(), &[">Robin</span>"]);
    }
}

#[test]
fn signing_in_again_turns_guardian_features_back_on() {
    let end = session::call_js(TOKEN, Some(&session::end_action(&robin(NOW + 600))));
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

/// The load that finishes a Grown-up sign-in begun on `back`, while
/// `running` goes on.
fn grown_up_from(back: &str, running: &Session) -> (String, String) {
    (
        session::boot_js(),
        serde_json::json!({ "stored": running, "token": TOKEN, "id_token": "id-1", "dev": false, "back": back })
            .to_string(),
    )
}

/// Robin's session with 10 minutes left, after one of their guardians
/// signed in on `back`. They are an expert too.
fn unlocked_from(back: &str) -> Screen {
    open(&[
        grown_up_from(back, &robin(NOW + 600)),
        clock(),
        guardian_page(),
        account(&["expert", "guardian"]),
    ])
}

#[test]
fn grown_up_signs_the_adult_in_fully_and_keeps_the_session() {
    let mut screen = unlocked_from("/");
    let html = screen.html();
    // Home as the learner's guardian, whatever else the account holds, with
    // the session still going.
    assert_has(
        &html,
        &[
            "id=\"my-learners-title\"",
            ">Guardian</span>",
            "Guardian features are on",
            "Robin: 10 minutes left",
        ],
    );
    screen.click("Guardian");
    assert_has(&screen.html(), &["Switch to Expert"]);
    screen.click("Your account");
    let html = screen.html();
    assert_has(&html, &[">Delete my account</button>"]);
    assert!(!html.contains("Sign in first"), "{html}");
    // The role is this unlock's, not a choice to keep on the tablet.
    assert!(!screen.ran(&crate::actor::save_role_js("Guardian")));
}

#[test]
fn a_sign_in_during_a_session_opens_the_page_it_began_on() {
    let html = unlocked_from("/account").html();
    assert_has(
        &html,
        &[
            ">Your account</h1>",
            ">Delete my account</button>",
            "Guardian features are on",
        ],
    );
}

#[test]
fn a_teacher_unlocks_to_my_students_as_an_educator() {
    let running = Session {
        educator: true,
        ..robin(NOW + 600)
    };
    let screen = open(&[
        grown_up_from("/", &running),
        clock(),
        (
            session::call_path_js(crate::grants::wire::GRANTS_PATH, TOKEN, None),
            crate::test_worker::ok(
                &serde_json::json!({ "held": [{ "learner": "l-robin", "scopes": ["sessions"] }] }),
            ),
        ),
        account(&["guardian", "educator"]),
    ]);
    assert_has(
        &screen.html(),
        &[
            ">My students</h1>",
            ">Educator</span>",
            "Educator features are on",
        ],
    );
}

#[test]
fn grown_up_unlocks_the_learner_personas_own_session() {
    let page = serde_json::json!({
        "learners": [{ "id": "l-robin", "nickname": "Robin", "avatar": "otter" }],
        "lengths": [15],
        "running": [{ "learner": "l-robin", "ends_at": NOW + 600 }],
    });
    let who = serde_json::json!({
        "sub": "auth0|g", "roles": ["guardian"],
        "persona": { "key": account::LEARNER_PERSONA, "name": "Learner", "expires_at": NOW + 600 },
    });
    let screen = open(&[
        grown_up_from("/", &robin(NOW + 600)),
        clock(),
        (session::call_js(TOKEN, None), crate::test_worker::ok(&page)),
        (
            session::call_path_js(account::PATH, TOKEN, None),
            crate::test_worker::ok(&who),
        ),
    ]);
    assert_has(&screen.html(), &["Guardian features are on"]);
}

#[test]
fn an_account_that_cant_be_read_still_unlocks_and_says_so() {
    // The Worker's account route has no answer here.
    let mut screen = open(&[
        grown_up_from("/", &robin(NOW + 600)),
        clock(),
        guardian_page(),
    ]);
    assert_has(
        &screen.html(),
        &["Guardian features are on", "couldn&#39;t read your account"],
    );
    screen.click("Lock and hand back");
    assert!(!screen.html().contains("read your account"));
}

#[test]
fn handing_the_tablet_back_forgets_the_adult_and_opens_practice() {
    let mut screen = unlocked_from("/account");
    screen.click("Lock and hand back");
    let html = screen.html();
    assert_has(
        &html,
        &[
            ">Robin</span>",
            ">Grown-up</button>",
            "Writing made simple!",
        ],
    );
    for gone in ["Your account", "Delete my account", ">Guardian</span>"] {
        assert!(!html.contains(gone), "{gone}: {html}");
    }
}

#[test]
fn ending_now_tells_the_worker_and_signs_out() {
    let end = session::call_js(TOKEN, Some(&session::end_action(&robin(NOW + 600))));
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

/// Robin, paused, isn't on the Worker's page, for a guardian or a stranger;
/// only a guardian is told why the session may not go on.
fn signs_in_on_a_paused_learners_tablet(status: i64, error: &str) -> Screen {
    let nobody = r#"{"learners":[],"lengths":[15,30,45,60],"running":[]}"#;
    let robin = robin(NOW + 600);
    let reply =
        |status: i64, body: &str| serde_json::json!({ "status": status, "body": body }).to_string();
    let refused = serde_json::json!({ "error": error }).to_string();
    open(&[
        boot(Some(&robin), Some(TOKEN), false),
        clock(),
        account(&["guardian"]),
        (session::call_js(TOKEN, None), reply(200, nobody)),
        (
            session::call_js(TOKEN, Some(&session::check_action(&robin))),
            reply(status, &refused),
        ),
        (
            session::call_js(TOKEN, Some(&session::end_action(&robin))),
            reply(200, "{}"),
        ),
    ])
}

#[test]
fn a_paused_learners_guardian_ends_the_session_from_the_tablet() {
    let paused =
        "a guardian paused this learner; resume them on their Data page to start a session";
    let mut screen = signs_in_on_a_paused_learners_tablet(403, paused);
    assert_has(&screen.html(), &["Guardian features are on"]);
    screen.click("End session now");
    assert!(screen.ran(&session::sign_out_js()));
}

#[test]
fn nobody_else_unlocks_or_ends_a_paused_learners_session() {
    for (status, error) in [
        (404, "that isn't one of your learners"),
        (
            403,
            "only a guardian can start a learner session; add your learners under My learners first",
        ),
        (
            403,
            "this learner session has ended; a guardian needs to start a new one",
        ),
    ] {
        let screen = signs_in_on_a_paused_learners_tablet(status, error);
        let html = screen.html();
        assert_has(
            &html,
            &[">Robin</span>", "Only one of Robin&#39;s guardians"],
        );
        assert!(!html.contains("Guardian features are on"), "{error}");
        assert!(!screen.ran(&session::sign_out_js()), "{error}");
    }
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

/// The guardian who started the session on this page load is forgotten when
/// the time is up, not left on the learner's screen until Auth0 answers.
#[test]
fn when_the_time_is_up_the_guardian_is_not_signed_in_again() {
    let ends_at = NOW + 15 * 60;
    let mut screen = open(&[
        signed_in_from("/session"),
        clock(),
        account(&["expert", "guardian"]),
        guardian_page(),
        (
            session::call_js(TOKEN, Some(&session::start_action("l-sky", 15))),
            serde_json::json!({
                "status": 200,
                "body": format!(r#"{{"learner":"l-sky","ends_at":{ends_at}}}"#),
            })
            .to_string(),
        ),
        // The clock's first wait ends when the session does.
        (
            session::wait_js(session::tick(ends_at, NOW)),
            ends_at.to_string(),
        ),
    ]);
    assert_has(&screen.html(), &[">Expert</span>", "Sign out"]);
    screen.pick("Sky", "l-sky");
    screen.pick("15 minutes", "15");
    screen.submit("Start");
    assert!(screen.ran(&session::sign_out_js()));
    let html = screen.html();
    assert_has(&html, &[">Guest</span>"]);
    for gone in [">Expert</span>", ">Guardian</span>", "Sign out"] {
        assert!(!html.contains(gone), "{gone}: {html}");
    }
}

#[test]
fn with_guardian_features_on_the_share_panel_asks_for_the_sessions_learner() {
    // Decision 0005's device sharing is retired: during the guardian's
    // session the panel only asks, for Robin by ID, and they approve it
    // under Sharing (decision 0006 item 5).
    let screen = app_at(
        "/settings",
        &[
            boot(Some(&robin(NOW + 600)), Some(TOKEN), false),
            clock(),
            guardian_page(),
            (
                crate::settings::load_js(),
                r#"{"student":"","sequence":"","technique":"Tracing","session":"l-robin"}"#
                    .to_owned(),
            ),
        ],
    );
    let html = screen.html();
    assert_has(
        &html,
        &[
            "Share with an expert",
            "This only asks: you approve it under ",
            "href=\"/sharing\"",
            "type=\"email\"",
            "disabled=true>Ask</button>",
        ],
    );
    assert!(!html.contains("I agree"), "{html}");
}

/// A load that finished a sign-in begun on Your account, with the ID token
/// Delete my account needs.
fn signed_in_to_delete() -> (String, String) {
    (
        session::boot_js(),
        serde_json::json!({ "stored": null, "token": TOKEN, "id_token": "id-1", "dev": false, "back": "/account" })
            .to_string(),
    )
}

#[test]
fn your_account_deletes_everything_or_only_blue_eels_data() {
    let mut screen = open(&[signed_in_to_delete(), clock(), account(&["guardian"])]);
    assert_has(
        &screen.html(),
        &[
            ">Your account</h1>",
            ">Delete my account</button>",
            ">Delete only my Blue Eel data</button>",
        ],
    );
    screen.click("Delete my account");
    let html = screen.html();
    // The confirm screen says what a child's data does (PRIV-305), offers
    // the copy first (PRIV-205) and the way to skip the wait (PRIV-302).
    assert_has(
        &html,
        &[
            "Delete your account?",
            "For 90 days you can sign in and keep your account",
            "On Blue Eel some things are erased straight away",
            ">Save a copy first</button>",
            ">Erase now instead</button>",
        ],
    );
    screen.click("Cancel");
    // Only Blue Eel's data: asked once more, then sent and signed out.
    screen.click("Delete only my Blue Eel data");
    assert!(!screen.ran_containing("delete_account"));
    screen.click("Yes, delete my Blue Eel data");
    assert!(screen.ran_containing("delete_account"));
}

#[test]
fn deleting_everything_clears_the_tablet_of_the_learners_that_go() {
    use crate::guardian_mode::wire::{GUARDIAN_PATH, GuardianAction};
    let mut family = crate::test_worker::guardian_page();
    let mine = family.learners[0].id.clone();
    let mut shared = family.learners[0].clone();
    shared.id = "l-shared".into();
    shared.guardians = 2;
    family.learners.push(shared);
    let delete = serde_json::to_string(&GuardianAction::DeleteAccount).unwrap_or_default();
    let family = crate::test_worker::ok(&family);
    let mut screen = open(&[
        signed_in_to_delete(),
        clock(),
        account(&["guardian"]),
        (
            session::call_path_js(GUARDIAN_PATH, TOKEN, None),
            family.clone(),
        ),
        (
            session::call_path_js(GUARDIAN_PATH, TOKEN, Some(&delete)),
            family,
        ),
    ]);
    screen.click("Delete only my Blue Eel data");
    assert_has(&screen.html(), &["goes from this tablet too"]);
    screen.click("Yes, delete my Blue Eel data");
    assert!(screen.ran(&crate::forget::clear_js(&mine)));
    assert!(!screen.ran_containing("@l-shared"));
}

#[test]
fn a_guardian_whose_learners_cant_be_read_is_told_the_tablet_may_keep_them() {
    let mut screen = open(&[signed_in_to_delete(), clock(), account(&["guardian"])]);
    screen.click("Delete my account");
    assert_has(&screen.html(), &["clear each one on Data first"]);
}

#[test]
fn an_educator_or_expert_deletes_their_account_the_same_way() {
    let mut screen = open(&[signed_in_to_delete(), clock(), account(&["educator"])]);
    screen.click("Delete my account");
    let html = screen.html();
    assert_has(
        &html,
        &["Delete your account?", ">Erase now instead</button>"],
    );
    // The copy is offered first to them too (PRIV-205).
    assert_has(&html, &[">Save a copy first</button>"]);
}

/// The zip in the Worker's wire file.
fn export_file() -> crate::guardian_mode::wire::ExportFile {
    let rights = include_str!("../../blue_eel_manage_worker/tests/rights-wire.json");
    crate::test_worker::part(rights, "export")
}

/// Your account for an expert, with `answer` to the call for their copy.
fn saving(answer: String, then: &[(String, String)]) -> Screen {
    use crate::guardian_mode::wire::{GUARDIAN_PATH, GuardianAction};
    let everything = GuardianAction::Export { learner: None };
    let everything = serde_json::to_string(&everything).unwrap_or_default();
    let mut answers = vec![
        signed_in_to_delete(),
        clock(),
        account(&["expert"]),
        (
            session::call_path_js(GUARDIAN_PATH, TOKEN, Some(&everything)),
            answer,
        ),
    ];
    answers.extend_from_slice(then);
    open(&answers)
}

#[test]
fn an_expert_saves_a_copy_from_the_page_and_from_both_confirm_screens() {
    let file = export_file();
    let download = crate::components::learner_data::download_js(&file);
    let answer = crate::test_worker::ok(&file);
    let saved = [(download.clone(), "saved".to_owned())];
    for (open, save) in [
        (None, "Save a copy of everything"),
        (Some("Delete my account"), "Save a copy first"),
        (Some("Delete only my Blue Eel data"), "Save a copy first"),
    ] {
        let mut screen = saving(answer.clone(), &saved);
        if let Some(open) = open {
            screen.click(open);
        }
        screen.click(save);
        assert!(screen.ran(&download), "{open:?}");
        assert_has(&screen.html(), &["Saved blue-eel-robin-2026-12-12.zip."]);
        assert!(!screen.ran_containing("delete_account"));
    }
}

#[test]
fn a_copy_that_isnt_saved_says_why() {
    let refused = crate::test_worker::answer(503, &serde_json::json!({ "error": "try again" }));
    let mut screen = saving(refused, &[]);
    screen.click("Save a copy of everything");
    screen.assert_role("alert", "Try again");
    // The Worker answered, but the browser wouldn't keep the file.
    let file = export_file();
    let mut screen = saving(crate::test_worker::ok(&file), &[]);
    screen.click("Save a copy of everything");
    screen.assert_role("alert", "couldn't be saved on this device");
}

#[test]
fn a_teachers_data_goes_and_their_students_stay_with_their_families() {
    use crate::guardian_mode::wire::{GUARDIAN_PATH, GuardianAction};
    let delete = serde_json::to_string(&GuardianAction::DeleteAccount).unwrap_or_default();
    let mut screen = open(&[
        signed_in_to_delete(),
        clock(),
        account(&["educator"]),
        (
            session::call_path_js(GUARDIAN_PATH, TOKEN, Some(&delete)),
            crate::test_worker::ok(&crate::test_worker::guardian_page()),
        ),
    ]);
    screen.click("Delete only my Blue Eel data");
    assert_has(
        &screen.html(),
        &[
            "the learners shared with you stay with their families",
            "first open My students on that tablet",
        ],
    );
    screen.click("Yes, delete my Blue Eel data");
    assert!(screen.ran_containing("delete_account"));
    // No learner is deleted with a teacher, so nothing is cleared.
    assert!(!screen.ran_containing("forget.learner"));
}

#[test]
fn a_deleted_account_opens_nothing() {
    let me = (
        session::call_path_js(account::PATH, TOKEN, None),
        serde_json::json!({ "status": account::CLOSED, "body": "{\"error\":\"deleted\"}" })
            .to_string(),
    );
    let screen = open(&[signed_in_to_delete(), clock(), me]);
    let html = screen.html();
    assert!(!html.contains(">Signed in</span>"), "{html}");
    assert!(!html.contains("Delete only my Blue Eel data"), "{html}");
}

/// Every page Back can reach while a learner practices opens their
/// practice, and nothing of the grown-up's.
#[test]
fn a_learner_in_a_session_only_ever_sees_practice() {
    let robin = robin(NOW + 600);
    let kept = (crate::way_back::load_js(), "/word".to_owned());
    for page in [
        "/session",
        "/learners",
        "/welcome",
        "/data",
        "/students",
        "/account",
        "/help",
    ] {
        let screen = app_at(
            page,
            &[boot(Some(&robin), None, false), clock(), kept.clone()],
        );
        let html = screen.html();
        assert_has(
            &html,
            &["class=\"practice\"", ">Robin</span>", "learner-header"],
        );
        assert!(!html.contains("eel-page"), "{page}: {html}");
    }
    // The end of the course is the learner's own page.
    let html = app_at(
        "/congratulations",
        &[boot(Some(&robin), None, false), clock(), kept],
    )
    .html();
    assert_has(&html, &["You have graduated!"]);
}
