//! A guardian's data rights (decision 0006 item 7) on `SQLite`, through
//! the guardian route, and the restore replay in `restore/`.

use base64::Engine;

use super::*;
use crate::guardians::rights::{PAUSED, event};
use crate::guardians::wire::{DataPage, ExportFile};
use crate::sessions;

/// `body` posted by `sub` at `now`.
fn post_at(db: &Sqlite, sub: &str, body: &str, now: u64) -> (u16, String) {
    let answer = run(handle(
        db,
        db,
        &open(),
        Request {
            now,
            ..req(sub, "POST", body, &RANDOM)
        },
    ));
    (answer.status, answer.body)
}

fn data(db: &Sqlite, sub: &str, learner: &str) -> (u16, String) {
    post(
        db,
        sub,
        &format!(r#"{{"action":"data","learner":"{learner}"}}"#),
    )
}

/// `sub`'s session call with `action`, at `now`.
fn session(db: &Sqlite, sub: &str, action: &str, now: u64) -> (u16, String) {
    let answer = run(sessions::handle(
        db,
        sessions::Request {
            sub,
            verified: true,
            sharing: true,
            teaching: false,
            method: "POST",
            body: action,
            now,
        },
    ));
    (answer.status, answer.body)
}

/// Pat with Robin, and Sam as Robin's second guardian.
fn two_guardians(db: &Sqlite) -> String {
    let robin = guardian_with_learner(db, PAT);
    let (_, body) = post(
        db,
        PAT,
        &format!(r#"{{"action":"invite_guardian","learner":"{robin}"}}"#),
    );
    let code = code_of(&body);
    assert_eq!(confirm(db, SAM, "guardian", 1979).0, 200);
    let (status, body) = post(
        db,
        SAM,
        &format!(r#"{{"action":"accept_invite","code":"{code}"}}"#),
    );
    assert_eq!(status, 200, "{body}");
    robin
}

#[test]
fn the_data_page_shows_everything_kept_naming_other_adults_by_their_part() {
    let db = Sqlite::new();
    let robin = two_guardians(&db);
    let (status, body) = data(&db, PAT, &robin);
    assert_eq!(status, 200, "{body}");
    let page: DataPage = serde_json::from_str(&body).unwrap();
    assert_eq!(page.learner.nickname, "Robin");
    assert_eq!(page.created_by, "you");
    let who: Vec<&str> = page.guardians.iter().map(|g| g.who.as_str()).collect();
    assert_eq!(who, ["you", "another guardian"]);
    let events: Vec<&str> = page.history.iter().map(|e| e.event.as_str()).collect();
    assert_eq!(events, ["learner_created", "invite_made", "guardian_added"]);
    // Sam's row names Pat, who made the code, by their part.
    assert_eq!(page.history[2].who, "another guardian");
    assert_eq!(page.history[2].detail, "you");
    assert!(!body.contains("auth0|"), "{body}");
    // Nobody else sees Robin's data, as if Robin didn't exist.
    assert_eq!(confirm(&db, "auth0|lee", "guardian", 1985).0, 200);
    assert_eq!(data(&db, "auth0|lee", &robin).0, 404);
    assert_eq!(data(&db, PAT, "no-such-learner").0, 404);
}

#[test]
fn an_export_is_a_zip_of_json_and_is_in_the_history() {
    let db = Sqlite::new();
    let robin = guardian_with_learner(&db, PAT);
    let (status, body) = post(
        &db,
        PAT,
        &format!(r#"{{"action":"export","learner":"{robin}"}}"#),
    );
    assert_eq!(status, 200, "{body}");
    let file: ExportFile = serde_json::from_str(&body).unwrap();
    assert_eq!(file.file_name, "blue-eel-robin-2026-12-12.zip");
    let zip = base64::engine::general_purpose::STANDARD
        .decode(&file.zip_base64)
        .unwrap();
    assert_eq!(&zip[..4], b"PK\x03\x04");
    let text = String::from_utf8_lossy(&zip);
    assert!(text.contains("README.txt") && text.contains("learners/robin.json"));
    assert!(text.contains("\"nickname\": \"Robin\""), "{text}");
    assert!(
        !text.contains("auth0|"),
        "no account IDs in a learner export"
    );
    assert_eq!(
        db.events().last().map(String::as_str),
        Some(event::EXPORTED)
    );
    // The whole account: every learner, and what the account holds.
    let (status, body) = post_at(&db, PAT, r#"{"action":"export"}"#, NOW + 1);
    assert_eq!(status, 200, "{body}");
    let file: ExportFile = serde_json::from_str(&body).unwrap();
    assert_eq!(file.file_name, "blue-eel-account-2026-12-12.zip");
    let zip = base64::engine::general_purpose::STANDARD
        .decode(&file.zip_base64)
        .unwrap();
    let text = String::from_utf8_lossy(&zip);
    assert!(text.contains("account.json") && text.contains("adult_confirmed"));
    assert!(!text.contains("1980"), "the year of birth is never kept");
}

#[test]
fn a_guardian_corrects_a_nickname_and_picture_with_the_same_checks() {
    let db = Sqlite::new();
    let robin = guardian_with_learner(&db, PAT);
    let fix = |nickname: &str, avatar: &str| {
        post(
            &db,
            PAT,
            &format!(
                r#"{{"action":"correct","learner":"{robin}","nickname":"{nickname}","avatar":"{avatar}"}}"#
            ),
        )
    };
    assert_eq!(fix("Robin2", "owl").0, 400);
    assert_eq!(fix("Rob", "dragon").0, 400);
    let (status, body) = fix(" Rob ", "owl");
    assert_eq!(status, 200, "{body}");
    let page = get(&db, PAT);
    assert_eq!(page.learners[0].nickname, "Rob");
    assert_eq!(page.learners[0].avatar, "owl");
    assert!(db.events().contains(&event::CORRECTED.to_owned()));
    // The history keeps neither name.
    assert!(!db.dump("blue_eel_learner_history").contains("Rob"));
}

#[test]
fn a_paused_learner_has_no_session_until_resumed() {
    let db = Sqlite::new();
    let robin = guardian_with_learner(&db, PAT);
    let start = format!(r#"{{"action":"start","learner":"{robin}","minutes":15}}"#);
    let check = format!(r#"{{"action":"check","learner":"{robin}"}}"#);
    assert_eq!(session(&db, PAT, &start, NOW).0, 200);
    let pause = format!(r#"{{"action":"pause","learner":"{robin}"}}"#);
    let (status, body) = post_at(&db, PAT, &pause, NOW + 1);
    assert_eq!(status, 200, "{body}");
    assert!(get(&db, PAT).learners[0].paused);
    // The running session stops at once, and no new one starts.
    let (status, body) = session(&db, PAT, &check, NOW + 2);
    assert_eq!((status, body.contains(PAUSED)), (403, true), "{body}");
    assert_eq!(session(&db, PAT, &start, NOW + 3).0, 403);
    let resume = format!(r#"{{"action":"resume","learner":"{robin}"}}"#);
    assert_eq!(post_at(&db, PAT, &resume, NOW + 4).0, 200);
    assert!(!get(&db, PAT).learners[0].paused);
    assert_eq!(session(&db, PAT, &start, NOW + 5).0, 200);
}

#[test]
fn deleting_a_learner_deletes_every_row_and_ends_their_session_at_once() {
    let db = Sqlite::new();
    let robin = two_guardians(&db);
    let start = format!(r#"{{"action":"start","learner":"{robin}","minutes":15}}"#);
    assert_eq!(session(&db, SAM, &start, NOW).0, 200);
    let (status, body) = post(
        &db,
        PAT,
        &format!(r#"{{"action":"invite_guardian","learner":"{robin}"}}"#),
    );
    // Two guardians already: no third.
    assert_eq!(status, 400, "{body}");
    let delete = format!(r#"{{"action":"delete_learner","learner":"{robin}"}}"#);
    let (status, body) = post_at(&db, PAT, &delete, NOW + 1);
    assert_eq!(status, 200, "{body}");
    for table in [
        "blue_eel_learners",
        "blue_eel_guardians",
        "blue_eel_learner_codes",
    ] {
        assert_eq!(db.count(table), 0, "{table}");
    }
    let check = format!(r#"{{"action":"check","learner":"{robin}"}}"#);
    assert_eq!(session(&db, SAM, &check, NOW + 2).0, 404);
    assert_eq!(get(&db, SAM).learners, Vec::new());
    // The history keeps that it happened, as the record of consent.
    assert!(db.events().contains(&event::LEARNER_DELETED.to_owned()));
    assert_eq!(post_at(&db, PAT, &delete, NOW + 3).0, 404);
}

#[test]
fn deleting_an_account_leaves_a_shared_learner_with_the_other_guardian() {
    let db = Sqlite::new();
    let robin = two_guardians(&db);
    let (status, body) = post_with(
        &db,
        &open(),
        SAM,
        r#"{"action":"add_learner","nickname":"Kit","avatar":"fox"}"#,
        &random(9),
    );
    assert_eq!(status, 200, "{body}");
    let (status, body) = post_at(&db, SAM, r#"{"action":"delete_account"}"#, NOW + 1);
    assert_eq!(status, 200, "{body}");
    let page: GuardianPage = serde_json::from_str(&body).unwrap();
    assert!(page.adult.is_none() && page.learners.is_empty());
    // Robin stays with Pat; Kit, Sam's alone, is gone.
    let pat = get(&db, PAT);
    assert_eq!(pat.learners.len(), 1);
    assert_eq!(
        (pat.learners[0].id.as_str(), pat.learners[0].guardians),
        (robin.as_str(), 1)
    );
    assert_eq!(db.count("blue_eel_learners"), 1);
    assert_eq!(db.count("blue_eel_adults"), 1);
    let events = db.events();
    for e in [
        event::GUARDIAN_LEFT,
        event::LEARNER_DELETED,
        event::ACCOUNT_DELETED,
    ] {
        assert!(events.contains(&e.to_owned()), "{e}");
    }
}

#[test]
fn an_adult_who_is_not_a_guardian_can_still_delete_their_account() {
    let db = Sqlite::new();
    assert_eq!(confirm(&db, "auth0|lee", "educator", 1985).0, 200);
    let (status, body) = post(&db, "auth0|lee", r#"{"action":"pause","learner":"x"}"#);
    assert_eq!(status, 403, "{body}");
    assert_eq!(
        post(&db, "auth0|lee", r#"{"action":"delete_account"}"#).0,
        200
    );
    assert_eq!(db.count("blue_eel_adults"), 0);
}

/// `restore/replay-deletes.sql` after a restore put deleted rows back.
#[test]
fn a_restore_replays_the_deletes_and_pauses_from_the_history() {
    let db = Sqlite::new();
    let robin = two_guardians(&db);
    let (_, body) = post_with(
        &db,
        &open(),
        PAT,
        r#"{"action":"add_learner","nickname":"Kit","avatar":"fox"}"#,
        &random(9),
    );
    let page: GuardianPage = serde_json::from_str(&body).unwrap();
    let kit = page.learners[1].id.clone();
    let pause = format!(r#"{{"action":"pause","learner":"{kit}"}}"#);
    assert_eq!(post_at(&db, PAT, &pause, NOW + 1).0, 200);
    let delete = format!(r#"{{"action":"delete_learner","learner":"{robin}"}}"#);
    assert_eq!(post_at(&db, PAT, &delete, NOW + 2).0, 200);
    // A restore from before brings back Robin, Kit unpaused and Lee, who
    // then deleted their account.
    assert_eq!(confirm(&db, "auth0|lee", "guardian", 1985).0, 200);
    assert_eq!(
        post_at(&db, "auth0|lee", r#"{"action":"delete_account"}"#, NOW + 3).0,
        200
    );
    db.batch(&format!(
        "INSERT INTO blue_eel_learners VALUES ('{robin}', 'Robin', 'otter', 0, '{PAT}', {NOW}, 0);
         INSERT INTO blue_eel_guardians (learner_id, guardian_sub, since) VALUES ('{robin}', '{PAT}', {NOW});
         INSERT INTO blue_eel_guardians (learner_id, guardian_sub, since) VALUES ('{robin}', '{SAM}', {NOW});
         UPDATE blue_eel_learners SET paused = 0 WHERE learner_id = '{kit}';
         INSERT INTO blue_eel_adults (sub, guardian, educator, blocked, notice, confirmed_at, consent_method, consent_at) VALUES ('auth0|lee', 1, 0, 0, 1, {NOW}, '', 0);"
    ));
    assert_eq!(db.count("blue_eel_learners"), 2);
    let replay = include_str!("../../../restore/replay-deletes.sql");
    db.batch(replay);
    assert_eq!(db.count("blue_eel_learners"), 1, "Robin is deleted again");
    assert_eq!(db.count("blue_eel_guardians"), 1, "only Pat with Kit");
    assert_eq!(db.count("blue_eel_adults"), 2, "Lee is deleted again");
    assert!(get(&db, PAT).learners[0].paused, "Kit is paused again");
    // Twice changes nothing; an adult who confirmed again later stays.
    db.batch(replay);
    assert_eq!(db.count("blue_eel_learners"), 1);
    assert_eq!(
        run(handle(
            &db,
            &db,
            &open(),
            Request {
                now: NOW + 10,
                ..req(
                    "auth0|lee",
                    "POST",
                    &format!(
                        r#"{{"action":"confirm_adult","role":"guardian","birth_year":1985,"notice":{}}}"#,
                        notice()
                    ),
                    &RANDOM
                )
            }
        ))
        .status,
        200
    );
    db.batch(replay);
    assert_eq!(db.count("blue_eel_adults"), 3);
}

/// What Blue Eel's Data page reads, in `tests/rights-wire.json`; Blue
/// Eel's test reads the same file.
#[test]
fn the_rights_wire_file_is_what_the_worker_answers() {
    #[derive(serde::Deserialize)]
    struct Wire {
        data: DataPage,
        export: ExportFile,
    }
    let wire: Wire = serde_json::from_str(include_str!("../../../tests/rights-wire.json")).unwrap();
    assert_eq!(wire.data.guardians.len(), 2);
    let zip = base64::engine::general_purpose::STANDARD
        .decode(&wire.export.zip_base64)
        .unwrap();
    assert_eq!(&zip[..4], b"PK\x05\x06", "an empty zip");
    assert_eq!(zip, crate::guardians::zip::stored(&[]));
}
