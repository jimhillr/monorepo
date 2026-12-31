//! Who is kept waiting, on SQLite, the engine D1 runs.

use super::*;
use crate::access::tests::{NOW, run};
use crate::feedback::tests::Sqlite;

const OWNER: &str = "auth0|owner";

fn is_admin(sub: &str) -> bool {
    sub == OWNER
}

fn at(days_ago: u64) -> u64 {
    NOW - days_ago * DAY
}

fn note(db: &Sqlite, id: &str, by: &str, state: &str, days_ago: u64) {
    let at = at(days_ago);
    db.write_sql(&format!(
        "INSERT INTO blue_eel_feedback (id, version, aligned, letter, tags, body, author_sub, author_name, at, state, keep_out_of_repo)
         VALUES ('{id}', 'v2', 0, 'b', 'shape', 'Zoe draws this backwards', '{by}', 'Ana Ruiz', {at}, '{state}', 0)"
    ));
}

fn note_reply(db: &Sqlite, id: &str, note: &str, by: &str, days_ago: u64) {
    let at = at(days_ago);
    db.write_sql(&format!(
        "INSERT INTO blue_eel_feedback_replies (id, feedback_id, body, author_sub, author_name, at)
         VALUES ('{id}', '{note}', 'ana@example.com', '{by}', 'Ana Ruiz', {at})"
    ));
}

fn given(db: &Sqlite, id: &str, question: &str, by: &str, days_ago: u64) {
    let at = at(days_ago);
    db.write_sql(&format!(
        "INSERT INTO blue_eel_question_answers (id, question_id, body, author_sub, author_name, at)
         VALUES ('{id}', '{question}', 'It helps Zoe', '{by}', 'Ana Ruiz', {at})"
    ));
}

fn waiting(db: &Sqlite) -> Waiting {
    run(read(db, is_admin)).unwrap()
}

#[test]
fn a_note_waits_until_the_admin_replies_or_moves_it() {
    let db = Sqlite::new();
    note(&db, "waits", "auth0|expert", "open", 3);
    note(&db, "taken", "auth0|expert", "taken_up", 9);
    note(&db, "done", "auth0|expert", "done", 9);
    note(&db, "own", OWNER, "open", 9);
    note(&db, "answered", "auth0|expert", "open", 9);
    note_reply(&db, "r1", "answered", OWNER, 8);
    let now = waiting(&db);
    assert_eq!((now.notes, now.answers), (1, 0));
    assert_eq!(now.oldest, i64::try_from(at(3)).ok());

    // An expert's reply to the admin waits again, from when it was sent.
    note_reply(&db, "r2", "answered", "auth0|other", 5);
    note_reply(&db, "r3", "answered", "auth0|expert", 4);
    let now = waiting(&db);
    assert_eq!(now.notes, 2);
    assert_eq!(now.oldest, i64::try_from(at(5)).ok());
}

#[test]
fn an_answer_waits_until_the_admin_replies_or_closes_the_question() {
    let db = Sqlite::new();
    given(&db, "a1", "default-look", "auth0|expert", 2);
    given(&db, "a2", "letters-newest-version", "auth0|expert", 6);
    given(&db, "gone", "a-question-we-dropped", "auth0|expert", 90);
    assert_eq!(waiting(&db).answers, 2);
    let replied = at(1);
    db.write_sql(&format!(
        "INSERT INTO blue_eel_question_replies (id, answer_id, body, author_sub, author_name, at)
         VALUES ('r1', 'a1', 'Thank you', '{OWNER}', 'Jo', {replied})"
    ));
    assert_eq!(waiting(&db).answers, 1);
    db.write_sql(&format!(
        "INSERT INTO blue_eel_question_outcomes (question_id, body, closed_by_sub, closed_by_name, at)
         VALUES ('letters-newest-version', 'Done', '{OWNER}', 'Jo', {replied})"
    ));
    let now = waiting(&db);
    assert_eq!((now.answers, now.oldest), (0, None));
}

#[test]
fn a_question_waits_until_an_expert_answers_it() {
    let db = Sqlite::new();
    let asked = bank::questions().unwrap();
    let first = asked.iter().map(|q| q.asked.clone()).min();
    assert_eq!(waiting(&db).unanswered_since, first);
    for q in &asked {
        given(&db, &format!("own-{}", q.id), &q.id, OWNER, 1);
    }
    assert_eq!(waiting(&db).unanswered_since, first, "the admin's own");
    for q in &asked {
        given(&db, &q.id, &q.id, "auth0|expert", 1);
    }
    assert_eq!(waiting(&db).unanswered_since, None);
}

#[test]
fn it_is_late_only_after_the_days_are_over() {
    let summary = |asked: u64, oldest: u64| {
        let waiting = Waiting {
            oldest: i64::try_from(at(oldest)).ok(),
            unanswered_since: Some(date(at(asked))),
            ..Waiting::default()
        };
        let s = waiting.summary(NOW);
        (
            s.question_unanswered_over_14_days,
            s.admin_reply_waited_over_7_days,
        )
    };
    assert_eq!(summary(QUESTION_DAYS, ADMIN_DAYS), (false, false));
    assert_eq!(summary(QUESTION_DAYS + 1, ADMIN_DAYS + 1), (true, true));
    let nobody = Waiting::default().summary(NOW);
    assert!(!nobody.question_unanswered_over_14_days);
    assert!(!nobody.admin_reply_waited_over_7_days);
}

#[test]
fn the_public_answer_is_two_yes_or_no_answers_and_a_day() {
    let db = Sqlite::new();
    note(&db, "waits", "auth0|expert", "open", 9);
    given(&db, "a1", "default-look", "auth0|expert", 2);
    let kept = run(keep(&db, is_admin, NOW)).unwrap();
    assert!(kept.admin_reply_waited_over_7_days);
    // Kept again an hour later: still one row.
    run(keep(&db, is_admin, NOW)).unwrap();
    assert_eq!(db.count("blue_eel_waiting"), 1);
    let answer = run(answer(Some(&db), NOW + 60));
    assert_eq!(answer.status, 200);
    let day = date(NOW);
    let fields: serde_json::Value = serde_json::from_str(&answer.body).unwrap();
    let late = kept.question_unanswered_over_14_days;
    assert_eq!(
        fields,
        serde_json::json!({
            "counted_on": day,
            "question_unanswered_over_14_days": late,
            "admin_reply_waited_over_7_days": true,
        })
    );
    // The daily check matches these words (../../../evals.toml).
    assert!(
        answer
            .body
            .contains(r#""admin_reply_waited_over_7_days":true"#)
    );
}

#[test]
fn a_count_that_stopped_is_refused_not_repeated() {
    let db = Sqlite::new();
    assert_eq!(run(answer(Some(&db), NOW)).status, 503);
    run(keep(&db, is_admin, NOW)).unwrap();
    assert_eq!(run(answer(Some(&db), NOW + KEPT_SECS)).status, 200);
    assert_eq!(run(answer(Some(&db), NOW + KEPT_SECS + 1)).status, 503);
    assert_eq!(run(answer(None::<&Sqlite>, NOW)).status, 503);
}

#[test]
fn the_migration_is_committed() {
    assert_eq!(
        include_str!("../../migrations/0034_blue_eel_waiting.sql"),
        tables::migration().unwrap(),
        "regenerate migrations/0034_blue_eel_waiting.sql from waiting::tables::migration()"
    );
}
