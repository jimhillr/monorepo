//! Migration 0035: what Blue Eel kept about accounts blocked for an answer
//! under 18 goes, and nothing of anyone else's does.

use super::kept_roles::block;
use super::*;

const UNBLOCK: &str = include_str!("../../../migrations/0029_blue_eel_confirmed_roles_kept.sql");
const FORGET: &str = include_str!("../../../migrations/0035_blue_eel_forget_turned_away.sql");

#[test]
fn what_was_kept_about_a_blocked_child_is_deleted() {
    let db = Sqlite::new();
    guardian_with_learner(&db, PAT);
    let adults = (
        db.dump("blue_eel_adults"),
        db.dump("blue_eel_learner_history"),
    );
    block(&db, SAM, NOW);
    // Blocked, then deleted what Blue Eel kept: only the line was left.
    block(&db, "auth0|lee", NOW);
    db.batch("DELETE FROM blue_eel_adults WHERE sub = 'auth0|lee'");

    for _ in 0..2 {
        db.batch(FORGET);
        let left = (
            db.dump("blue_eel_adults"),
            db.dump("blue_eel_learner_history"),
        );
        assert_eq!(left, adults);
    }
    // Asked again, as anyone new is.
    assert_eq!(confirm(&db, SAM, "guardian", 1980).0, 200);
}

#[test]
fn an_adult_unblocked_before_keeps_their_history() {
    let db = Sqlite::new();
    guardian_with_learner(&db, PAT);
    block(&db, PAT, NOW + 60);
    db.batch(UNBLOCK);
    let before = db.dump("blue_eel_learner_history");
    assert!(before.contains("adult_blocked"));
    db.batch(FORGET);
    assert_eq!(db.dump("blue_eel_learner_history"), before);
    assert!(get(&db, PAT).adult.unwrap().guardian);
}

#[test]
fn the_history_still_refuses_to_lose_a_line() {
    let db = Sqlite::new();
    db.batch(FORGET);
    // The trigger goes by the machine's own clock.
    db.batch(
        "INSERT INTO blue_eel_learner_history (id, at, learner_id, actor, event, detail)
         VALUES ('new', CAST(strftime('%s', 'now') AS INTEGER), '', 'auth0|pat', 'adult_confirmed', '')",
    );
    let refused = db.try_batch("DELETE FROM blue_eel_learner_history");
    assert!(refused.unwrap_err().to_string().contains("three years"));
}
