//! An educator's session with one learner on `SQLite` (the engine D1
//! runs), through the same `product_db` statements the Worker sends.

use super::educator::event;
use super::wire::{LiveSession, SessionAction};
use crate::access::tests::{NOW, run, with_expert};
use crate::feedback::tests::Sqlite;
use crate::grants::wire::GrantsAction;
use crate::guardians::consent::Consent;
use crate::programs::tests::{DAY, PAT, TEA, confirm, data, grant_to, guardian_post, learner};

const OTHER: &str = "auth0|other";
const ALL: &str = "progress,programs,sessions";

/// Robin, Pat's, shared with Tea to progress, programs and sessions.
fn robin_with_tea(db: &Sqlite) -> String {
    let robin = learner(db, PAT, "Robin", 3);
    confirm(db, TEA, "educator");
    grant_to(db, TEA, &robin, ALL, NOW + DAY);
    robin
}

/// `sub` posts `action` to `/api/grants`; the status and answer.
fn grants(db: &Sqlite, sub: &str, action: &GrantsAction, now: u64) -> (u16, String) {
    let body = serde_json::to_string(action).unwrap();
    let answer = run(crate::grants::handle(
        &with_expert(),
        db,
        &crate::lookup::tests::Accounts::default(),
        &Consent::committed().unwrap(),
        crate::grants::Request {
            sub,
            email: Some("someone@example.com"),
            method: "POST",
            body: &body,
            now,
            random: &[7; 32],
        },
    ));
    (answer.status, answer.body)
}

fn session_as(db: &Sqlite, sub: &str, body: &str, now: u64, teaching: bool) -> (u16, String) {
    let answer = run(crate::sessions::handle(
        db,
        crate::sessions::Request {
            sub,
            verified: true,
            sharing: true,
            teaching,
            method: "POST",
            body,
            now,
        },
    ));
    (answer.status, answer.body)
}

fn session(db: &Sqlite, sub: &str, action: &SessionAction, now: u64) -> (u16, String) {
    session_as(db, sub, &serde_json::to_string(action).unwrap(), now, true)
}

fn start(learner: &str) -> SessionAction {
    SessionAction::Start {
        learner: learner.into(),
        minutes: 15,
        educator: true,
    }
}

fn tried(learner: &str, expression: &str, passed: bool) -> SessionAction {
    SessionAction::Tried {
        learner: learner.into(),
        level: "letter".into(),
        expression: expression.into(),
        passed,
    }
}

fn check_of(learner: &str) -> SessionAction {
    SessionAction::Check {
        learner: learner.into(),
        educator: true,
    }
}

/// Robin with Tea, having tried `a` twice and passed it once.
fn practiced(db: &Sqlite) -> String {
    let robin = robin_with_tea(db);
    let (status, body) = session(db, TEA, &start(&robin), NOW);
    assert_eq!(status, 200, "{body}");
    let live: LiveSession = serde_json::from_str(&body).unwrap();
    assert!(live.shares && !live.drawings);
    for passed in [false, true] {
        let (status, body) = session(db, TEA, &tried(&robin, "a", passed), NOW + 5);
        assert_eq!((status, body.as_str()), (200, r#"{"kept":1}"#));
    }
    robin
}

#[test]
fn an_educator_starts_a_session_and_the_guardian_sees_what_they_saw() {
    let db = Sqlite::new();
    let robin = practiced(&db);
    // Tea opened their own account by it. Pat's is the sweep's to see
    // (src/retention/unopened.rs).
    assert!(db.dump("blue_eel_adult_seen").contains(TEA));
    // Tea opens the learner's progress.
    let grant = crate::grants::grant_id(&robin, TEA);
    let (status, body) = grants(&db, TEA, &GrantsAction::Open { grant }, NOW + 6);
    assert_eq!(status, 200, "{body}");
    let page: crate::grants::wire::GrantsPage = serde_json::from_str(&body).unwrap();
    let a = &page.practice.unwrap().letters[0];
    assert_eq!((a.expression.as_str(), a.tries, a.passes), ("a", 2, 1));
    assert_eq!(a.last_at, NOW + 5);
    let page = data(&db, PAT, &robin);
    assert_eq!(page.practice[0].letters[0].tries, 2);
    for event in [event::STARTED, crate::grants::event::OPENED] {
        let row = page.history.iter().find(|h| h.event == event).unwrap();
        assert_eq!(row.who, "their educator", "{event}");
    }
}

#[test]
fn nothing_starts_before_the_signed_form_or_after_the_share() {
    let db = Sqlite::new();
    let robin = learner(&db, PAT, "Robin", 3);
    confirm(&db, TEA, "educator");
    // Pat approved Tea's link, and the signed form isn't uploaded yet.
    let follow =
        r#"{"action":"follow_link","kind":"educator","scopes":["progress","programs","sessions"]}"#;
    let (status, body) = grants(&db, TEA, &serde_json::from_str(follow).unwrap(), NOW);
    assert_eq!(status, 200, "{body}");
    let page: crate::grants::wire::GrantsPage = serde_json::from_str(&body).unwrap();
    let accept = GrantsAction::AcceptFollow {
        label: String::new(),
        code: page.code.unwrap().code,
        learner: robin.clone(),
        notice: page.notice,
    };
    let (status, body) = grants(&db, PAT, &accept, NOW);
    assert_eq!(status, 200, "{body}");
    assert_eq!(session(&db, TEA, &start(&robin), NOW).0, 404);
    grant_to(&db, TEA, &robin, ALL, NOW + DAY);
    let grant = crate::grants::grant_id(&robin, TEA);
    assert_eq!(session(&db, TEA, &start(&robin), NOW).0, 200);
    let revoke = GrantsAction::Revoke { grant };
    assert_eq!(grants(&db, PAT, &revoke, NOW + 1).0, 200);
    // The session that was running stops too, and can still be ended.
    assert_eq!(session(&db, TEA, &check_of(&robin), NOW + 2).0, 404);
    assert_eq!(session(&db, TEA, &tried(&robin, "a", true), NOW + 2).0, 404);
    assert_eq!(db.count("blue_eel_grant_letters"), 0);
    let end = SessionAction::End {
        learner: robin,
        educator: true,
    };
    assert_eq!(session(&db, TEA, &end, NOW + 3).0, 200);
}

#[test]
fn the_session_ends_on_time_or_early_and_then_keeps_nothing() {
    let db = Sqlite::new();
    let robin = practiced(&db);
    assert_eq!(session(&db, TEA, &check_of(&robin), NOW + 60).0, 200);
    let late = NOW + 15 * 60;
    assert_eq!(session(&db, TEA, &check_of(&robin), late).0, 403);
    assert_eq!(session(&db, TEA, &tried(&robin, "b", true), late).0, 403);
    let end = SessionAction::End {
        learner: robin.clone(),
        educator: true,
    };
    for _ in 0..2 {
        assert_eq!(session(&db, TEA, &end, NOW + 60).0, 200);
    }
    let after = session(&db, TEA, &tried(&robin, "b", true), NOW + 61).0;
    assert_eq!(after, 403);
    assert_eq!(db.count("blue_eel_grant_letters"), 1);
    let events = db.events();
    let ends = events.iter().filter(|e| *e == event::ENDED);
    assert_eq!(ends.count(), 1);
}

#[test]
fn a_drawing_is_refused_and_so_is_anything_but_a_letter_or_word() {
    let db = Sqlite::new();
    let robin = robin_with_tea(&db);
    assert_eq!(session(&db, TEA, &start(&robin), NOW).0, 200);
    let wire: serde_json::Value =
        serde_json::from_str(include_str!("../../tests/progress-wire.json")).unwrap();
    let recording = &wire["tracing"]["recording"];
    let with_drawing = serde_json::json!({
        "action": "tried", "learner": robin, "level": "letter",
        "expression": "a", "passed": true, "recording": recording,
    });
    let as_practice = serde_json::json!({
        "action": "practice", "learner": robin, "tracing": wire["tracing"],
    });
    for body in [with_drawing, as_practice] {
        let (status, _) = session_as(&db, TEA, &body.to_string(), NOW + 1, true);
        assert!((400..404).contains(&status), "{status}: {body}");
    }
    for bad in ["", "my name is", "a1"] {
        let status = session(&db, TEA, &tried(&robin, bad, true), NOW + 1).0;
        assert_eq!(status, 400);
    }
    assert_eq!(db.count("blue_eel_grant_letters"), 0);
    assert_eq!(db.count("blue_eel_grant_drawings"), 0);
}

#[test]
fn only_an_educator_the_learner_is_shared_with_starts_with_sharing_on() {
    let db = Sqlite::new();
    let robin = practiced(&db);
    let body = serde_json::to_string(&start(&robin)).unwrap();
    assert_eq!(session_as(&db, TEA, &body, NOW, false).0, 503);
    confirm(&db, OTHER, "educator");
    assert_eq!(session(&db, PAT, &start(&robin), NOW).0, 403);
    for action in [start(&robin), check_of(&robin), tried(&robin, "a", true)] {
        assert_eq!(session(&db, OTHER, &action, NOW).0, 404, "{action:?}");
    }
    // An educator is no guardian: the guardian's own kind of session stays shut.
    let guardian_kind = SessionAction::Start {
        learner: robin.clone(),
        minutes: 15,
        educator: false,
    };
    assert_eq!(session(&db, TEA, &guardian_kind, NOW).0, 403);
    // A share without `sessions` starts none either.
    db.write_sql("UPDATE blue_eel_access_grants SET scopes = 'progress,programs';");
    assert_eq!(session(&db, TEA, &start(&robin), NOW).0, 404);
}

#[test]
fn a_paused_learner_starts_nothing() {
    let db = Sqlite::new();
    let robin = practiced(&db);
    let pause = format!(r#"{{"action":"pause","learner":"{robin}"}}"#);
    assert_eq!(guardian_post(&db, PAT, &pause, 1).0, 200);
    let (status, body) = session(&db, TEA, &start(&robin), NOW + 9);
    assert_eq!(status, 403);
    assert!(body.contains("guardian paused"), "{body}");
    let after = session(&db, TEA, &tried(&robin, "b", true), NOW + 9).0;
    assert_eq!(after, 403);
}

#[test]
fn a_guardians_session_and_an_educators_never_stand_for_each_other() {
    let db = Sqlite::new();
    let robin = robin_with_tea(&db);
    let home = SessionAction::Start {
        learner: robin.clone(),
        minutes: 15,
        educator: false,
    };
    assert_eq!(session(&db, PAT, &home, NOW).0, 200);
    assert_eq!(session(&db, TEA, &check_of(&robin), NOW + 1).0, 403);
    assert_eq!(session(&db, TEA, &tried(&robin, "a", true), NOW + 1).0, 403);
    assert_eq!(db.count("blue_eel_grant_letters"), 0);
}
