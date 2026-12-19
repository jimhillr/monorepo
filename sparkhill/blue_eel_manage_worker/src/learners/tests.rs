//! Sharing with experts, on `SQLite` (the engine D1 runs) through the same
//! `product_db` statements the Worker sends.

use auth_sdk_authz::access::{Access, MemoryStore};

use super::check::tests::{KEY, sample};
use super::wire::{LearnersPage, Shared, TracingsPage};
use super::*;
use crate::access::tests::{NOW, run, with_expert};
use crate::feedback::tests::Sqlite;

/// The learner the tests share as: the hash of [`KEY`].
fn learner() -> String {
    check::learner_id(Some(&format!("Learner {KEY}"))).unwrap()
}

/// The expert `with_expert` appoints: `auth0|expert`, ana@example.com.
const ANA: &str = "auth0|expert";

fn grant_action(db: &Sqlite, access: &Access<MemoryStore>, body: &str, now: u64) -> (u16, String) {
    let answer = run(grants(db, access, &learner(), "POST", body, now));
    (answer.status, answer.body)
}

fn share(db: &Sqlite, access: &Access<MemoryStore>) -> Shared {
    let (status, body) = grant_action(
        db,
        access,
        r#"{"action":"grant","email":" Ana@Example.com ","agreed":true}"#,
        NOW,
    );
    assert_eq!(status, 200, "{body}");
    serde_json::from_str(&body).unwrap()
}

fn send(db: &Sqlite, expression: &str, passed: bool, now: u64) -> u16 {
    let mut tracing = sample(expression);
    tracing.passed = passed;
    let body = serde_json::to_string(&tracing).unwrap();
    run(super::tracing(db, &learner(), &body, now)).status
}

fn page(db: &Sqlite, expert: &str) -> LearnersPage {
    let answer = run(for_expert(db, expert, "GET", "", NOW));
    assert_eq!(answer.status, 200, "{}", answer.body);
    serde_json::from_str(&answer.body).unwrap()
}

fn drawings_of(db: &Sqlite, expert: &str) -> (u16, String) {
    let body = format!(r#"{{"action":"tracings","learner":"{}"}}"#, learner());
    let answer = run(for_expert(db, expert, "POST", &body, NOW));
    (answer.status, answer.body)
}

fn count(db: &Sqlite, table: &str) -> i64 {
    db.count(table)
}

#[test]
fn the_migration_is_the_tables() {
    assert_eq!(
        include_str!("../../migrations/0003_blue_eel_learner_sharing.sql"),
        tables::migration().unwrap(),
        "regenerate migrations/0003_blue_eel_learner_sharing.sql from learners::tables::migration()"
    );
}

#[test]
fn nothing_is_shared_and_nothing_kept_until_an_adult_shares() {
    let db = Sqlite::new();
    let access = with_expert();
    let mine = run(grants(&db, &access, &learner(), "GET", "", NOW));
    assert_eq!(mine.status, 200);
    let mine: Shared = serde_json::from_str(&mine.body).unwrap();
    assert_eq!(mine.experts, vec![]);
    assert_eq!(send(&db, "a", true, NOW), 403);
    assert_eq!(count(&db, "blue_eel_learner_tracings"), 0);
    assert_eq!(count(&db, "blue_eel_learner_letters"), 0);
    assert_eq!(page(&db, ANA).learners, vec![]);
}

#[test]
fn an_adult_shares_with_an_appointed_expert_by_email() {
    let db = Sqlite::new();
    let access = with_expert();
    let shared = share(&db, &access);
    assert_eq!(shared.experts.len(), 1);
    assert_eq!(shared.experts[0].email, "ana@example.com");
    assert_eq!(shared.code, check::code(&learner()));
    // Sharing again changes nothing.
    assert_eq!(share(&db, &access).experts.len(), 1);
    let seen = page(&db, ANA);
    assert_eq!(seen.learners.len(), 1);
    assert_eq!(seen.learners[0].code, shared.code);
    assert_eq!(db.history(), vec!["granted"]);
}

#[test]
fn sharing_needs_the_adults_agreement_and_an_appointed_experts_email() {
    let db = Sqlite::new();
    let access = with_expert();
    let (status, body) = grant_action(
        &db,
        &access,
        r#"{"action":"grant","email":"ana@example.com","agreed":false}"#,
        NOW,
    );
    assert_eq!(status, 400);
    assert!(body.contains("tick the box"));
    for (email, status) in [("stranger@example.com", 404), ("not an email", 400)] {
        let body = format!(r#"{{"action":"grant","email":"{email}","agreed":true}}"#);
        assert_eq!(grant_action(&db, &access, &body, NOW).0, status, "{email}");
    }
    assert_eq!(grant_action(&db, &access, "nonsense", NOW).0, 400);
    assert_eq!(count(&db, "blue_eel_learner_grants"), 0);
    assert_eq!(db.history(), Vec::<String>::new());
}

#[test]
fn the_expert_sees_counts_and_the_newest_drawings_only() {
    let db = Sqlite::new();
    let access = with_expert();
    share(&db, &access);
    for (i, passed) in [true, false, true, true, false].into_iter().enumerate() {
        assert_eq!(send(&db, "a", passed, NOW + i as u64), 200);
    }
    assert_eq!(send(&db, "cat", true, NOW + 10), 200);
    let seen = page(&db, ANA);
    let letters = &seen.learners[0].letters;
    assert_eq!(letters[0].expression, "cat");
    let a = letters.iter().find(|l| l.expression == "a").unwrap();
    assert_eq!((a.tries, a.passes), (5, 3));
    let (status, body) = drawings_of(&db, ANA);
    assert_eq!(status, 200, "{body}");
    let drawings: TracingsPage = serde_json::from_str(&body).unwrap();
    let of_a: Vec<_> = drawings
        .tracings
        .iter()
        .filter(|t| t.expression == "a")
        .collect();
    assert_eq!(of_a.len(), KEEP_PER_EXPRESSION);
    assert_eq!(of_a[0].at, NOW + 4, "newest first");
    assert_eq!(drawings.tracings.len(), KEEP_PER_EXPRESSION + 1);
    assert_eq!(drawings.tracings[0].recording.path.len(), 3);
}

#[test]
fn nobody_else_sees_a_learner() {
    let db = Sqlite::new();
    let access = with_expert();
    share(&db, &access);
    assert_eq!(send(&db, "a", true, NOW), 200);
    for other in ["auth0|owner", "auth0|parent"] {
        assert!(page(&db, other).learners.is_empty(), "{other}");
        let (status, body) = drawings_of(&db, other);
        assert_eq!(status, 404, "{other}");
        assert!(!body.contains("boundary"));
    }
}

#[test]
fn removing_the_last_expert_deletes_what_was_shared() {
    let db = Sqlite::new();
    let access = with_expert();
    share(&db, &access);
    assert_eq!(send(&db, "a", true, NOW), 200);
    let (status, body) = grant_action(
        &db,
        &access,
        r#"{"action":"revoke","email":"ANA@example.com"}"#,
        NOW + 1,
    );
    assert_eq!(status, 200, "{body}");
    assert_eq!(page(&db, ANA).learners, vec![]);
    assert_eq!(drawings_of(&db, ANA).0, 404);
    assert_eq!(count(&db, "blue_eel_learner_tracings"), 0);
    assert_eq!(count(&db, "blue_eel_learner_letters"), 0);
    assert_eq!(send(&db, "a", true, NOW + 2), 403, "Blue Eel stops sending");
    assert_eq!(db.history(), vec!["granted", "revoked"]);
}

fn hide(db: &Sqlite, expert: &str, now: u64) -> (u16, String) {
    let body = format!(r#"{{"action":"hide","learner":"{}"}}"#, learner());
    let answer = run(for_expert(db, expert, "POST", &body, now));
    (answer.status, answer.body)
}

/// A second appointed expert, `auth0|bo`, bo@example.com.
fn with_two_experts() -> Access<MemoryStore> {
    let access = with_expert();
    run(access.ask("auth0|bo", "bo@example.com", NOW)).unwrap();
    run(access.appoint(
        "auth0|owner",
        "auth0|bo",
        "domain_expert",
        "bo@example.com",
        "approved their request",
        NOW,
    ))
    .unwrap();
    access
}

#[test]
fn an_expert_hides_their_only_learner_and_what_was_shared_goes() {
    let db = Sqlite::new();
    let access = with_expert();
    share(&db, &access);
    assert_eq!(send(&db, "a", true, NOW), 200);
    let (status, body) = hide(&db, ANA, NOW + 1);
    assert_eq!(status, 200, "{body}");
    let after: LearnersPage = serde_json::from_str(&body).unwrap();
    assert_eq!(
        after.learners,
        vec![],
        "the answer is the list without them"
    );
    assert_eq!(count(&db, "blue_eel_learner_grants"), 0);
    assert_eq!(count(&db, "blue_eel_learner_tracings"), 0);
    assert_eq!(count(&db, "blue_eel_learner_letters"), 0);
    assert_eq!(send(&db, "a", true, NOW + 2), 403, "Blue Eel stops sending");
    assert_eq!(db.history(), vec!["granted", "hidden"]);
    // The grown-up's device sees no expert left.
    let answer = run(grants(&db, &access, &learner(), "GET", "", NOW + 3));
    let shared: Shared = serde_json::from_str(&answer.body).unwrap();
    assert_eq!(shared.experts, vec![]);
}

#[test]
fn hiding_leaves_the_other_experts_grant_and_the_drawings() {
    let db = Sqlite::new();
    let access = with_two_experts();
    share(&db, &access);
    let (status, body) = grant_action(
        &db,
        &access,
        r#"{"action":"grant","email":"bo@example.com","agreed":true}"#,
        NOW,
    );
    assert_eq!(status, 200, "{body}");
    assert_eq!(send(&db, "a", true, NOW), 200);
    assert_eq!(hide(&db, ANA, NOW + 1).0, 200);
    assert_eq!(page(&db, ANA).learners, vec![]);
    assert_eq!(drawings_of(&db, ANA).0, 404);
    assert_eq!(page(&db, "auth0|bo").learners.len(), 1);
    assert_eq!(drawings_of(&db, "auth0|bo").0, 200);
    assert_eq!(count(&db, "blue_eel_learner_tracings"), 1);
    assert_eq!(db.history(), vec!["granted", "granted", "hidden"]);
}

#[test]
fn nobody_hides_a_learner_who_doesnt_share_with_them() {
    let db = Sqlite::new();
    let access = with_two_experts();
    share(&db, &access);
    assert_eq!(send(&db, "a", true, NOW), 200);
    for other in ["auth0|bo", "auth0|owner", "auth0|parent"] {
        let (status, body) = hide(&db, other, NOW + 1);
        assert_eq!(status, 404, "{other}: {body}");
    }
    assert_eq!(page(&db, ANA).learners.len(), 1);
    assert_eq!(count(&db, "blue_eel_learner_tracings"), 1);
    assert_eq!(db.history(), vec!["granted"]);
}

#[test]
fn stop_sharing_ends_every_grant_and_deletes_everything() {
    let db = Sqlite::new();
    let access = with_expert();
    share(&db, &access);
    assert_eq!(send(&db, "a", true, NOW), 200);
    let (status, _) = grant_action(&db, &access, r#"{"action":"stop"}"#, NOW + 1);
    assert_eq!(status, 200);
    assert_eq!(count(&db, "blue_eel_learner_grants"), 0);
    assert_eq!(count(&db, "blue_eel_learner_tracings"), 0);
    assert_eq!(db.history(), vec!["granted", "stopped"]);
}

#[test]
fn the_grant_history_is_append_only() {
    let db = Sqlite::new();
    let access = with_expert();
    share(&db, &access);
    assert!(
        db.raw("DELETE FROM blue_eel_learner_grant_history")
            .is_err()
    );
    assert!(
        db.raw("UPDATE blue_eel_learner_grant_history SET change = 'x'")
            .is_err()
    );
}

#[test]
fn a_bad_tracing_is_refused_before_anything_is_read() {
    let db = Sqlite::new();
    let access = with_expert();
    share(&db, &access);
    assert_eq!(run(super::tracing(&db, &learner(), "{}", NOW)).status, 400);
    assert_eq!(send(&db, "Ada said hi", true, NOW), 400);
    assert_eq!(count(&db, "blue_eel_learner_letters"), 0);
}

/// What Blue Eel and the management app send and read, in
/// `tests/learners-wire.json`; the app's test reads the same file.
#[test]
fn the_wire_file_is_what_the_worker_reads_and_writes() {
    #[derive(serde::Deserialize)]
    struct Wire {
        page: LearnersPage,
        action: LearnersAction,
        tracings: TracingsPage,
        tracing: Tracing,
        grant: GrantAction,
        shared: Shared,
    }
    let wire: Wire = serde_json::from_str(include_str!("../../tests/learners-wire.json")).unwrap();
    assert_eq!(wire.page.learners[0].code, "9f86-d081");
    assert!(matches!(wire.action, LearnersAction::Tracings { .. }));
    assert_eq!(wire.tracings.tracings[0].recording.path.len(), 3);
    assert!(check::tracing(&wire.tracing).is_ok());
    assert!(matches!(
        wire.grant,
        GrantAction::Grant { agreed: true, .. }
    ));
    assert_eq!(wire.shared.experts.len(), 1);
    // Blue Eel's JavaScript sends exactly what `share.rs` builds.
    let share = include_str!("../../../blue_eel/src/share.rs");
    assert!(
        share.contains(r#""/api/learner/grants""#) && share.contains(r#""/api/learner/tracings""#)
    );
    assert!(share.contains("'Learner ' + saved.key"));
}
