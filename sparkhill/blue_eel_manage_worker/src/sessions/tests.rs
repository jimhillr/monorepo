//! Timed learner sessions on `SQLite` (the engine D1 runs), through the
//! same `product_db` statements the Worker sends, with guardians and
//! learners made through the guardian route.

use super::wire::{SessionAction, SessionPage};
use super::*;
use crate::access::tests::{NOW, run};
use crate::feedback::tests::Sqlite;
use crate::guardians::consent::{Consent, Notice};
use crate::guardians::wire::GuardianPage;

const PAT: &str = "auth0|pat";
const SAM: &str = "auth0|sam";

/// A guardian `sub` with one learner, through the guardian route with
/// `consent.toml` as the review will open it. The learner's ID.
fn guardian_with_learner(db: &Sqlite, sub: &str, seed: u8) -> String {
    let mut consent = Consent::committed().unwrap();
    consent.reviewed = true;
    consent.countries = vec!["US".into()];
    let random = [seed; 32];
    let post = |body: &str| {
        run(crate::guardians::handle(
            db,
            db,
            &consent,
            crate::guardians::Request {
                sub,
                verified: true,
                method: "POST",
                body,
                now: NOW,
                country: Some("US"),
                random: &random,
            },
        ))
    };
    let notice = Notice::committed().unwrap().version;
    let confirmed = post(&format!(
        r#"{{"action":"confirm_adult","role":"guardian","birth_year":1980,"notice":{notice}}}"#
    ));
    assert_eq!(confirmed.status, 200, "{}", confirmed.body);
    let added = post(r#"{"action":"add_learner","nickname":"Robin","avatar":"otter"}"#);
    assert_eq!(added.status, 200, "{}", added.body);
    let page: GuardianPage = serde_json::from_str(&added.body).unwrap();
    page.learners.last().unwrap().id.clone()
}

fn call(db: &Sqlite, sub: &str, method: &str, body: &str, now: u64) -> ApiResponse {
    run(handle(
        db,
        Request {
            sub,
            verified: true,
            sharing: true,
            teaching: false,
            method,
            body,
            now,
        },
    ))
}

fn act(db: &Sqlite, sub: &str, action: &SessionAction, now: u64) -> ApiResponse {
    call(
        db,
        sub,
        "POST",
        &serde_json::to_string(action).unwrap(),
        now,
    )
}

fn start(learner: &str, minutes: u16) -> SessionAction {
    SessionAction::Start {
        learner: learner.into(),
        minutes,
        educator: false,
    }
}

fn check_of(learner: &str) -> SessionAction {
    SessionAction::Check {
        learner: learner.into(),
        educator: false,
    }
}

fn end_of(learner: &str) -> SessionAction {
    SessionAction::End {
        learner: learner.into(),
        educator: false,
    }
}

#[test]
fn a_guardian_sees_their_learners_and_the_lengths() {
    let db = Sqlite::new();
    let robin = guardian_with_learner(&db, PAT, 3);
    let answer = call(&db, PAT, "GET", "", NOW);
    assert_eq!(answer.status, 200, "{}", answer.body);
    let page: SessionPage = serde_json::from_str(&answer.body).unwrap();
    assert_eq!(page.learners.len(), 1);
    assert_eq!(page.learners[0].id, robin);
    assert_eq!(page.learners[0].avatar, "otter");
    assert_eq!(page.lengths, vec![15, 30, 45, 60]);
    assert_eq!(page.running, Vec::<super::wire::LiveSession>::new());
}

#[test]
fn a_session_runs_for_its_time_then_every_call_is_refused() {
    let db = Sqlite::new();
    let robin = guardian_with_learner(&db, PAT, 3);
    let started = act(&db, PAT, &start(&robin, 15), NOW);
    assert_eq!(started.status, 200, "{}", started.body);
    let ends_at = NOW + 15 * 60;
    assert!(started.body.contains(&format!(r#""ends_at":{ends_at}"#)));
    assert_eq!(act(&db, PAT, &check_of(&robin), NOW + 60).status, 200);
    let page: SessionPage =
        serde_json::from_str(&call(&db, PAT, "GET", "", NOW + 60).body).unwrap();
    assert_eq!(page.running.len(), 1);
    assert_eq!(page.running[0].ends_at, ends_at);
    // A second after it ends.
    let over = act(&db, PAT, &check_of(&robin), ends_at);
    assert_eq!(over.status, 403);
    assert!(over.body.contains(SESSION_OVER));
    assert_eq!(run(live(&db, PAT, &robin, ends_at)).unwrap(), None);
}

#[test]
fn ending_early_refuses_every_later_call() {
    let db = Sqlite::new();
    let robin = guardian_with_learner(&db, PAT, 3);
    assert_eq!(act(&db, PAT, &start(&robin, 30), NOW).status, 200);
    let ended = act(&db, PAT, &end_of(&robin), NOW + 120);
    assert_eq!(ended.status, 200, "{}", ended.body);
    assert_eq!(act(&db, PAT, &check_of(&robin), NOW + 121).status, 403);
    // Ending again writes nothing more.
    assert_eq!(act(&db, PAT, &end_of(&robin), NOW + 122).status, 200);
    let events = db.events();
    assert_eq!(events.iter().filter(|e| e.as_str() == STARTED).count(), 1);
    assert_eq!(events.iter().filter(|e| e.as_str() == ENDED).count(), 1);
    // A new session starts afresh.
    assert_eq!(act(&db, PAT, &start(&robin, 15), NOW + 200).status, 200);
    assert_eq!(act(&db, PAT, &check_of(&robin), NOW + 201).status, 200);
}

#[test]
fn someone_who_isnt_the_learners_guardian_is_refused() {
    let db = Sqlite::new();
    let robin = guardian_with_learner(&db, PAT, 3);
    let _ = guardian_with_learner(&db, SAM, 9);
    // Sam is a guardian, but not Robin's.
    assert_eq!(act(&db, SAM, &start(&robin, 15), NOW).status, 404);
    assert_eq!(act(&db, PAT, &start(&robin, 15), NOW).status, 200);
    assert_eq!(act(&db, SAM, &check_of(&robin), NOW + 1).status, 404);
    assert_eq!(act(&db, SAM, &end_of(&robin), NOW + 1).status, 404);
    // Pat's session is still running.
    assert_eq!(act(&db, PAT, &check_of(&robin), NOW + 2).status, 200);
    // An adult who never confirmed as a guardian sees an empty picker
    // (My learners adds learners there), and can start nothing.
    let lee = call(&db, "auth0|lee", "GET", "", NOW);
    assert_eq!(lee.status, 200, "{}", lee.body);
    let page: SessionPage = serde_json::from_str(&lee.body).unwrap();
    assert_eq!(page.learners, Vec::<super::wire::SessionLearner>::new());
    assert_eq!(page.lengths, vec![15, 30, 45, 60]);
    let refused = act(&db, "auth0|lee", &start(&robin, 15), NOW);
    assert_eq!(refused.status, 403);
    assert!(refused.body.contains(NOT_A_GUARDIAN));
    assert!(!refused.body.contains("management app"));
}

#[test]
fn only_the_offered_lengths_and_verified_guardians() {
    let db = Sqlite::new();
    let robin = guardian_with_learner(&db, PAT, 3);
    for minutes in [0, 14, 61, 120, 600] {
        assert_eq!(act(&db, PAT, &start(&robin, minutes), NOW).status, 400);
    }
    let unverified = run(handle(
        &db,
        Request {
            sub: PAT,
            verified: false,
            sharing: true,
            teaching: false,
            method: "GET",
            body: "",
            now: NOW,
        },
    ));
    assert_eq!(unverified.status, 403);
    // Unknown fields, such as a name sent by mistake, are refused.
    let extra = format!(r#"{{"action":"start","learner":"{robin}","minutes":15,"name":"Robin"}}"#);
    assert_eq!(call(&db, PAT, "POST", &extra, NOW).status, 400);
    assert!(db.count("blue_eel_learner_history") > 0);
    assert!(!db.events().iter().any(|row| row.contains("Robin")));
}

#[test]
fn starting_a_session_counts_as_opening_the_account() {
    let db = Sqlite::new();
    let robin = guardian_with_learner(&db, PAT, 1);
    db.batch(&format!(
        "INSERT INTO blue_eel_adult_seen (sub, email, seen_at, opened_at, warned_at)
           VALUES ('{PAT}', 'pat@example.com', 5, 5, 6)"
    ));
    let opened =
        |db: &Sqlite| db.query_i64("SELECT opened_at FROM blue_eel_adult_seen WHERE warned_at = 0");
    assert_eq!(act(&db, PAT, &start(&robin, 15), NOW).status, 200);
    assert_eq!(opened(&db), i64::try_from(NOW).unwrap());
    assert!(db.dump("blue_eel_adult_seen").contains("pat@example.com"));
    // Somebody refused a session didn't open anybody's account.
    let later = NOW + 9 * 86_400;
    assert_eq!(act(&db, SAM, &start(&robin, 15), later).status, 403);
    assert_eq!(opened(&db), i64::try_from(NOW).unwrap());
}
