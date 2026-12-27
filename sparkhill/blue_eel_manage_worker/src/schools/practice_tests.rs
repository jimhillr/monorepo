//! Practice at school on `SQLite` (the engine D1 runs), through the same
//! `product_db` statements the Worker sends.

use super::practice::pictures;
use super::tests::{
    OTHER, PAT, TEA, a_class, claim, claim_code, confirm, guardian_post, post, send, version,
};
use super::wire::{SchoolsAction, SchoolsPage};
use super::*;
use crate::access::tests::{NOW, run};
use crate::feedback::tests::Sqlite;
use crate::guardians::wire::DataPage;
use crate::sessions::wire::SessionAction;

fn session_as(db: &Sqlite, sub: &str, body: &str, now: u64, schools: bool) -> (u16, String) {
    let answer = run(crate::sessions::handle(
        db,
        crate::sessions::Request {
            sub,
            verified: true,
            sharing: true,
            schools,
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

fn start(learner: &str, pictures: &[&str]) -> SessionAction {
    SessionAction::Start {
        learner: learner.into(),
        minutes: 15,
        school: true,
        pictures: pictures.iter().map(|&p| p.to_owned()).collect(),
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
        school: true,
    }
}

/// Tea's class, with Robin having tried `a` twice and passed it once.
fn practiced_class(db: &Sqlite) -> (String, String, String) {
    let (school, class, robin) = a_class(db);
    let (status, body) = session(db, TEA, &start(&robin, &[]), NOW);
    assert_eq!(status, 200, "{body}");
    for passed in [false, true] {
        let (status, body) = session(db, TEA, &tried(&robin, "a", passed), NOW + 5);
        assert_eq!((status, body.as_str()), (200, r#"{"kept":1}"#));
    }
    (school, class, robin)
}

fn open_progress(db: &Sqlite, class: &str) -> ClassProgress {
    let page = post(
        db,
        TEA,
        &SchoolsAction::ClassProgress {
            class: class.into(),
        },
        1,
    );
    page.progress.unwrap()
}

fn data(db: &Sqlite, learner: &str) -> DataPage {
    let ask = format!(r#"{{"action":"data","learner":"{learner}"}}"#);
    let (status, body) = guardian_post(db, PAT, &ask, 1);
    assert_eq!(status, 200, "{body}");
    serde_json::from_str(&body).unwrap()
}

#[test]
fn a_teacher_starts_a_session_and_sees_how_the_learner_did() {
    let db = Sqlite::new();
    let (_, class, robin) = practiced_class(&db);
    let progress = open_progress(&db, &class);
    assert_eq!(progress.learners.len(), 1);
    assert_eq!(progress.learners[0].learner, robin);
    let a = &progress.learners[0].letters[0];
    assert_eq!((a.expression.as_str(), a.tries, a.passes), ("a", 2, 1));
    assert_eq!(a.last_at, NOW + 5);
    // Nobody but the teacher has a page that says so: the plain page
    // carries no progress, and the history holds no letters.
    let (_, body) = send(&db, TEA, None, NOW, 1);
    let page: SchoolsPage = serde_json::from_str(&body).unwrap();
    assert_eq!(page.progress, None);
    let events = db.events();
    assert!(events.contains(&event::SESSION_STARTED.to_owned()));
    // No guardian to tell, so no row for opening it.
    assert!(!events.contains(&event::PROGRESS_OPENED.to_owned()));
}

#[test]
fn the_session_ends_on_time_or_early_and_then_keeps_nothing() {
    let db = Sqlite::new();
    let (_, _, robin) = practiced_class(&db);
    assert_eq!(session(&db, TEA, &check_of(&robin), NOW + 60).0, 200);
    let late = NOW + 15 * 60;
    assert_eq!(session(&db, TEA, &check_of(&robin), late).0, 403);
    assert_eq!(session(&db, TEA, &tried(&robin, "b", true), late).0, 403);
    let end = SessionAction::End {
        learner: robin.clone(),
        school: true,
    };
    for _ in 0..2 {
        assert_eq!(session(&db, TEA, &end, NOW + 60).0, 200);
    }
    assert_eq!(
        session(&db, TEA, &tried(&robin, "b", true), NOW + 61).0,
        403
    );
    assert_eq!(db.count("blue_eel_class_letters"), 1);
    let ends = db
        .events()
        .iter()
        .filter(|e| *e == event::SESSION_ENDED)
        .count();
    assert_eq!(ends, 1);
}

#[test]
fn a_drawing_is_refused_and_so_is_anything_but_a_letter_or_word() {
    let db = Sqlite::new();
    let (_, _, robin) = a_class(&db);
    assert_eq!(session(&db, TEA, &start(&robin, &[]), NOW).0, 200);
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
        assert_eq!(session(&db, TEA, &tried(&robin, bad, true), NOW + 1).0, 400);
    }
    assert_eq!(db.count("blue_eel_class_letters"), 0);
    assert_eq!(db.count("blue_eel_grant_drawings"), 0);
}

#[test]
fn only_the_learners_own_teacher_starts_or_reads_with_the_flag_on() {
    let db = Sqlite::new();
    let (_, class, robin) = practiced_class(&db);
    let body = serde_json::to_string(&start(&robin, &[])).unwrap();
    let (status, words) = session_as(&db, TEA, &body, NOW, false);
    assert_eq!(status, 403);
    assert!(words.contains(SCHOOLS_OFF), "{words}");
    confirm(&db, OTHER, "educator");
    confirm(&db, PAT, "guardian");
    assert_eq!(session(&db, PAT, &start(&robin, &[]), NOW).0, 403);
    for action in [
        start(&robin, &[]),
        check_of(&robin),
        tried(&robin, "a", true),
    ] {
        assert_eq!(session(&db, OTHER, &action, NOW).0, 404, "{action:?}");
    }
    for action in [
        SchoolsAction::ClassProgress {
            class: class.clone(),
        },
        SchoolsAction::PictureCodes { class, on: true },
    ] {
        assert_eq!(send(&db, OTHER, Some(&action), NOW, 1).0, 404, "{action:?}");
    }
    // A teacher is no guardian: the guardian's own kind of session stays shut.
    let guardian_kind = SessionAction::Start {
        learner: robin,
        minutes: 15,
        school: false,
        pictures: Vec::new(),
    };
    assert_eq!(session(&db, TEA, &guardian_kind, NOW).0, 403);
}

#[test]
fn nothing_is_kept_until_the_school_agrees_to_the_notice_that_names_it() {
    let db = Sqlite::new();
    let (school, _, robin) = practiced_class(&db);
    db.write_sql("UPDATE blue_eel_schools SET terms = 1");
    for action in [start(&robin, &[]), tried(&robin, "b", true)] {
        let (status, body) = session(&db, TEA, &action, NOW + 9);
        assert_eq!(status, 409, "{body}");
        assert!(body.contains("agree to it again"), "{body}");
    }
    assert_eq!(db.count("blue_eel_class_letters"), 1);
    let agree = SchoolsAction::AgreeTerms {
        school,
        notice: version(),
    };
    post(&db, TEA, &agree, 2);
    assert_eq!(session(&db, TEA, &start(&robin, &[]), NOW + 9).0, 200);
}

#[test]
fn a_paused_learner_starts_nothing() {
    let db = Sqlite::new();
    let (_, _, robin) = practiced_class(&db);
    let code = claim_code(&db, &robin);
    claim(&db, &code.code);
    let pause = format!(r#"{{"action":"pause","learner":"{robin}"}}"#);
    assert_eq!(guardian_post(&db, PAT, &pause, 1).0, 200);
    let (status, body) = session(&db, TEA, &start(&robin, &[]), NOW + 9);
    assert_eq!(status, 403);
    assert!(body.contains("guardian paused"), "{body}");
    // The session that was running stops too.
    assert_eq!(session(&db, TEA, &tried(&robin, "b", true), NOW + 9).0, 403);
}

#[test]
fn with_picture_codes_on_only_the_learners_own_three_pictures_start() {
    let db = Sqlite::new();
    let (_, class, robin) = a_class(&db);
    let codes = |on| SchoolsAction::PictureCodes {
        class: class.clone(),
        on,
    };
    let page = post(&db, TEA, &codes(true), 21);
    let own = page.schools[0].classes[0].learners[0].pictures.clone();
    assert_eq!(own.len(), 3);
    let own: Vec<&str> = own.iter().map(String::as_str).collect();
    let mut wrong = own.clone();
    wrong.reverse();
    for tapped in [&[][..], &wrong, &own[..2]] {
        let (status, body) = session(&db, TEA, &start(&robin, tapped), NOW);
        assert_eq!(status, 403, "{body}");
        assert!(body.contains("three pictures"), "{body}");
    }
    assert_eq!(session(&db, TEA, &start(&robin, &own), NOW).0, 200);
    // On again makes new ones; off asks for none.
    let (status, body) = send(&db, TEA, Some(&codes(true)), NOW + 1, 22);
    assert_eq!(status, 200, "{body}");
    let again: SchoolsPage = serde_json::from_str(&body).unwrap();
    assert_ne!(again.schools[0].classes[0].learners[0].pictures, own);
    let off = post(&db, TEA, &codes(false), 23);
    assert_eq!(off.schools[0].classes[0].learners[0].pictures.len(), 0);
    assert_eq!(db.count("blue_eel_class_picture_codes"), 0);
    assert_eq!(session(&db, TEA, &start(&robin, &[]), NOW + 2).0, 200);
}

#[test]
fn a_code_is_three_different_pictures_for_any_learner() {
    for n in 0..200 {
        let [a, b, c] = pictures("seed", &format!("learner {n}"));
        assert!(a != b && b != c && a != c, "{a} {b} {c}");
    }
    assert_eq!(pictures("seed", "x"), pictures("seed", "x"));
}

#[test]
fn a_claimed_learners_guardian_sees_the_progress_and_who_opened_it() {
    let db = Sqlite::new();
    let (_, class, robin) = practiced_class(&db);
    let code = claim_code(&db, &robin);
    claim(&db, &code.code);
    open_progress(&db, &class);
    let page = data(&db, &robin);
    assert_eq!(page.created_by, "their teacher");
    let school = page.school.unwrap();
    assert_eq!(school.letters[0].tries, 2);
    for event in [
        event::LEARNER_ADDED,
        event::SESSION_STARTED,
        event::CLAIM_CODE_MADE,
        event::PROGRESS_OPENED,
    ] {
        let row = page.history.iter().find(|h| h.event == event).unwrap();
        assert_eq!(row.who, "their teacher", "{event}");
    }
    let claimed = page.history.iter().find(|h| h.event == event::CLAIMED);
    assert_eq!(claimed.unwrap().detail, "their teacher");
    // The class's sessions reach none of the guardian's shares.
    assert_eq!(page.practice.len(), 0);
}

#[test]
fn a_guardians_session_and_a_teachers_never_stand_for_each_other() {
    let db = Sqlite::new();
    let (_, _, robin) = a_class(&db);
    let code = claim_code(&db, &robin);
    claim(&db, &code.code);
    // Pat is also a teacher at another school, and starts at home.
    let home = SessionAction::Start {
        learner: robin.clone(),
        minutes: 15,
        school: false,
        pictures: Vec::new(),
    };
    assert_eq!(session(&db, PAT, &home, NOW).0, 200);
    assert_eq!(session(&db, TEA, &check_of(&robin), NOW + 1).0, 403);
    assert_eq!(session(&db, TEA, &tried(&robin, "a", true), NOW + 1).0, 403);
    assert_eq!(db.count("blue_eel_class_letters"), 0);
}

#[test]
fn the_progress_goes_with_the_link_even_for_a_claimed_learner() {
    for how in ["remove", "end", "account", "class", "guardian"] {
        for claimed in [false, true] {
            if how == "guardian" && !claimed {
                continue;
            }
            let db = Sqlite::new();
            let (school, class, robin) = practiced_class(&db);
            post(
                &db,
                TEA,
                &SchoolsAction::PictureCodes {
                    class: class.clone(),
                    on: true,
                },
                3,
            );
            if claimed {
                let code = claim_code(&db, &robin);
                claim(&db, &code.code);
            }
            match how {
                "remove" => {
                    let learner = robin.clone();
                    post(&db, TEA, &SchoolsAction::RemoveLearner { learner }, 9);
                }
                "end" => {
                    post(&db, TEA, &SchoolsAction::EndSchool { school }, 9);
                }
                "account" => {
                    guardian_post(&db, TEA, r#"{"action":"delete_account"}"#, 1);
                }
                "class" => {
                    post(&db, TEA, &SchoolsAction::DeleteClass { class }, 9);
                }
                _ => {
                    let ask = format!(r#"{{"action":"delete_learner","learner":"{robin}"}}"#);
                    guardian_post(&db, PAT, &ask, 1);
                }
            }
            assert_eq!(db.count("blue_eel_class_letters"), 0, "{how} {claimed}");
            let codes = i64::from(matches!(how, "remove" | "guardian"));
            assert_eq!(db.count("blue_eel_class_picture_codes"), codes, "{how}");
            if claimed && how != "guardian" {
                assert_eq!(data(&db, &robin).school, None, "{how}");
            }
        }
    }
}

/// `restore/replay-deletes.sql` after a restore put a claimed learner's
/// class progress and an ended school back.
#[test]
fn a_restore_deletes_ended_links_and_their_progress_again() {
    let db = Sqlite::new();
    let (school, class, robin) = practiced_class(&db);
    let code = claim_code(&db, &robin);
    claim(&db, &code.code);
    let replay = include_str!("../../restore/replay-deletes.sql");
    // Nothing ended: nothing goes.
    db.batch(replay);
    assert_eq!(db.count("blue_eel_class_letters"), 1);
    for (ends, kept) in [
        (
            SchoolsAction::DeleteClass {
                class: class.clone(),
            },
            1,
        ),
        (
            SchoolsAction::EndSchool {
                school: school.clone(),
            },
            0,
        ),
    ] {
        post(&db, TEA, &ends, 9);
        // As a restore to just before would leave it.
        for table in tables::ALL {
            db.batch(&format!("DELETE FROM {};", table.name));
        }
        db.batch(&format!(
            "INSERT INTO blue_eel_schools VALUES ('{school}', 'Hill School', '{TEA}', {NOW}, 2, {NOW});
             INSERT INTO blue_eel_school_educators (school_id, educator_sub, since) VALUES ('{school}', '{TEA}', {NOW});
             INSERT INTO blue_eel_classes (class_id, school_id, name, school_year, made_by, made_at) VALUES ('{class}', '{school}', 'Room 4', '2026-27', '{TEA}', {NOW});
             INSERT INTO blue_eel_school_learners VALUES ('{robin}', '{class}', '{school}', '{TEA}', {NOW}, 1);
             INSERT INTO blue_eel_class_letters VALUES ('{robin}', '{class}', 'a', 'letter', 2, 1, {NOW});
             INSERT INTO blue_eel_class_picture_codes VALUES ('{class}', '{school}', 's', '{TEA}', {NOW});"
        ));
        db.batch(replay);
        for table in tables::ALL {
            // Deleting a class leaves its school and its teachers.
            let stays = [SCHOOLS.name, SCHOOL_EDUCATORS.name].contains(&table.name);
            let left = if stays { kept } else { 0 };
            assert_eq!(db.count(table.name), left, "{} after {ends:?}", table.name);
        }
    }
    assert_eq!(db.count("blue_eel_learners"), 1, "Robin stays with Pat");
}
