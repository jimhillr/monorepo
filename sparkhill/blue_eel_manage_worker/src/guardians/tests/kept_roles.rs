//! Migration 0029: the accounts blocked before the year of birth was asked
//! only once get back the roles their history confirms, and nobody else
//! does.

use super::*;

const MIGRATION: &str = include_str!("../../../migrations/0029_blue_eel_confirmed_roles_kept.sql");

/// An `adult_confirmed` history row for `sub` at `at`.
fn confirmed(db: &Sqlite, sub: &str, at: u64, detail: &str) {
    db.batch(&format!(
        "INSERT INTO blue_eel_learner_history (id, at, learner_id, actor, event, detail)
         VALUES ('{sub} {at} {detail}', {at}, '', '{sub}', 'adult_confirmed', '{detail}')"
    ));
}

/// Blocks `sub` at `at`, on notice 9, as a year under 18 does.
fn block(db: &Sqlite, sub: &str, at: u64) {
    db.batch(&format!(
        "INSERT OR REPLACE INTO blue_eel_adults (sub, guardian, educator, blocked, notice, confirmed_at, consent_method, consent_at)
           VALUES ('{sub}', 0, 0, 1, 9, {at}, '', 0);
         INSERT INTO blue_eel_learner_history (id, at, learner_id, actor, event, detail)
           VALUES ('{sub} {at} blocked', {at}, '', '{sub}', 'adult_blocked', '')"
    ));
}

/// `sub`'s guardian, educator, blocked, notice and `confirmed_at`.
fn row(db: &Sqlite, sub: &str) -> [i64; 5] {
    ["guardian", "educator", "blocked", "notice", "confirmed_at"].map(|column| {
        db.query_i64(&format!(
            "SELECT {column} FROM blue_eel_adults WHERE sub = '{sub}'"
        ))
    })
}

#[test]
fn a_locked_guardian_reaches_their_learners_again() {
    let db = Sqlite::new();
    let robin = guardian_with_learner(&db, PAT);
    block(&db, PAT, NOW + 60);
    let see = format!(r#"{{"action":"data","learner":"{robin}"}}"#);
    assert_eq!(post(&db, PAT, &see).0, 403);

    db.batch(MIGRATION);
    let page = get(&db, PAT);
    let adult = page.adult.unwrap();
    assert!(adult.guardian && !adult.educator);
    assert_eq!(page.learners.len(), 1);
    assert_eq!(post(&db, PAT, &see).0, 200);
    assert!(db.events().contains(&"adult_unblocked".to_owned()));
}

#[test]
fn each_account_gets_back_exactly_what_it_confirmed() {
    let db = Sqlite::new();
    confirmed(&db, PAT, 10, "educator notice 3");
    block(&db, PAT, 20);
    confirmed(&db, SAM, 10, "guardian notice 3");
    confirmed(&db, SAM, 15, "educator notice 10");
    block(&db, SAM, 20);
    db.batch(MIGRATION);
    // The notice they agreed to, not the one shown when they were blocked.
    assert_eq!(row(&db, PAT), [0, 1, 0, 3, 10]);
    assert_eq!(row(&db, SAM), [1, 1, 0, 10, 15]);

    // Once is enough: a second run changes nothing.
    let rows = db.count("blue_eel_learner_history");
    db.batch(MIGRATION);
    assert_eq!(db.count("blue_eel_learner_history"), rows);
    assert_eq!(row(&db, PAT), [0, 1, 0, 3, 10]);
}

#[test]
fn a_first_answer_under_18_stays_blocked() {
    let db = Sqlite::new();
    assert_eq!(confirm(&db, SAM, "guardian", 2012).0, 403);
    // Confirmed once, then deleted everything, then answered under 18.
    confirmed(&db, PAT, 10, "guardian notice 3");
    db.batch(&format!(
        "INSERT INTO blue_eel_learner_history (id, at, learner_id, actor, event, detail)
         VALUES ('gone', 15, '', '{PAT}', 'account_deleted', '')"
    ));
    block(&db, PAT, 20);
    let before = db.dump("blue_eel_adults");
    db.batch(MIGRATION);
    assert_eq!(db.dump("blue_eel_adults"), before);
    assert!(!db.events().contains(&"adult_unblocked".to_owned()));

    // Confirmed again since the delete: that one counts, the first doesn't.
    let db = Sqlite::new();
    confirmed(&db, PAT, 10, "guardian notice 3");
    db.batch(&format!(
        "INSERT INTO blue_eel_learner_history (id, at, learner_id, actor, event, detail)
         VALUES ('gone', 15, '', '{PAT}', 'account_deleted', '')"
    ));
    confirmed(&db, PAT, 17, "educator notice 4");
    block(&db, PAT, 20);
    db.batch(MIGRATION);
    assert_eq!(row(&db, PAT), [0, 1, 0, 4, 17]);
}

#[test]
fn an_account_that_was_never_blocked_is_untouched() {
    let db = Sqlite::new();
    guardian_with_learner(&db, PAT);
    let before = (
        db.dump("blue_eel_adults"),
        db.count("blue_eel_learner_history"),
    );
    db.batch(MIGRATION);
    let after = (
        db.dump("blue_eel_adults"),
        db.count("blue_eel_learner_history"),
    );
    assert_eq!(before, after);
}
