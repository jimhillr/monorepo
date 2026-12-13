//! Guardians, learners and paired devices on `SQLite` (the engine D1
//! runs), through the same `product_db` statements the Worker sends.

use super::consent::{Consent, Notice};
use super::wire::{GuardianPage, Paired};
use super::*;
use crate::access::tests::{NOW, run};
use crate::feedback::tests::Sqlite;
use crate::learners::check::tests::KEY;

const PAT: &str = "auth0|pat";
const SAM: &str = "auth0|sam";

/// `consent.toml` as it will read once the review opens the United States.
fn open() -> Consent {
    let mut consent = Consent::committed().unwrap();
    consent.reviewed = true;
    consent.countries = vec!["US".into()];
    consent
}

fn notice() -> u32 {
    Notice::committed().unwrap().version
}

fn random(seed: u8) -> [u8; 32] {
    std::array::from_fn(|i| seed.wrapping_add(u8::try_from(i).unwrap()).wrapping_mul(7))
}

const RANDOM: [u8; 32] = [3; 32];

fn req<'a>(sub: &'a str, method: &'a str, body: &'a str, random: &'a [u8; 32]) -> Request<'a> {
    Request {
        sub,
        verified: true,
        method,
        body,
        now: NOW,
        country: Some("US"),
        random,
    }
}

fn post(db: &Sqlite, sub: &str, body: &str) -> (u16, String) {
    post_with(db, &open(), sub, body, &RANDOM)
}

fn post_with(
    db: &Sqlite,
    consent: &Consent,
    sub: &str,
    body: &str,
    random: &[u8; 32],
) -> (u16, String) {
    let answer = run(handle(db, consent, req(sub, "POST", body, random)));
    (answer.status, answer.body)
}

fn get(db: &Sqlite, sub: &str) -> GuardianPage {
    let answer = run(handle(db, &open(), req(sub, "GET", "", &RANDOM)));
    assert_eq!(answer.status, 200, "{}", answer.body);
    serde_json::from_str(&answer.body).unwrap()
}

fn confirm(db: &Sqlite, sub: &str, role: &str, year: u16) -> (u16, String) {
    post(
        db,
        sub,
        &format!(
            r#"{{"action":"confirm_adult","role":"{role}","birth_year":{year},"notice":{}}}"#,
            notice()
        ),
    )
}

fn guardian_with_learner(db: &Sqlite, sub: &str) -> String {
    assert_eq!(confirm(db, sub, "guardian", 1980).0, 200);
    let (status, body) = post(
        db,
        sub,
        r#"{"action":"add_learner","nickname":" Robin ","avatar":"otter"}"#,
    );
    assert_eq!(status, 200, "{body}");
    let page: GuardianPage = serde_json::from_str(&body).unwrap();
    page.learners[0].id.clone()
}

fn code_of(body: &str) -> String {
    let page: GuardianPage = serde_json::from_str(body).unwrap();
    page.code.unwrap().code
}

fn key_hash() -> String {
    crate::learners::check::learner_id(Some(&format!("Learner {KEY}"))).unwrap()
}

fn pair(db: &Sqlite, code: &str) -> (u16, String) {
    let body = format!(r#"{{"code":"{code}"}}"#);
    let answer = run(device(db, &key_hash(), "POST", &body, NOW));
    (answer.status, answer.body)
}

#[test]
fn the_committed_migration_is_the_tables() {
    assert_eq!(
        include_str!("../../migrations/0004_blue_eel_guardians.sql"),
        tables::migration().unwrap(),
        "regenerate migrations/0004_blue_eel_guardians.sql from guardians::tables::migration()"
    );
}

#[test]
fn the_notice_names_every_column_the_worker_keeps_about_learners() {
    let notice = Notice::committed().unwrap();
    let mut tables: Vec<&product_db::Table> = tables::ALL.to_vec();
    tables.extend([
        &crate::learners::tables::GRANTS,
        &crate::learners::tables::LETTERS,
        &crate::learners::tables::TRACINGS,
        &crate::learners::tables::HISTORY,
    ]);
    for table in tables {
        for column in table.names() {
            assert!(
                notice.names(table.name, column),
                "learner-notice.toml doesn't name {}.{column}",
                table.name
            );
        }
    }
    for item in &notice.item {
        assert!(item.says.len() > 20, "{}", item.table);
    }
}

#[test]
fn consent_opens_nothing_until_the_review_says_so() {
    let committed = Consent::committed().unwrap();
    assert!(
        !committed.reviewed,
        "only a needs-human PR naming HUM-EQXE sets reviewed"
    );
    assert!(!committed.open_in(Some("US")));
    assert!(!committed.allows(1, "email-plus"));
    assert!(committed.allows(0, ""));
    let mut reviewed = open();
    assert!(reviewed.open_in(Some("US")));
    assert!(!reviewed.open_in(Some("GB")) && !reviewed.open_in(None));
    reviewed.level[1].methods = vec!["email-plus".into()];
    reviewed.level[2].methods = vec!["card".into()];
    assert!(reviewed.allows(1, "email-plus"));
    // Level 2 needs a method every level up to it lists.
    assert!(!reviewed.allows(2, "email-plus"));
    assert!(!reviewed.allows(2, "card"));
    reviewed.level[1].methods.push("card".into());
    assert!(reviewed.allows(2, "card"));
    assert!(!reviewed.allows(3, "card"));
}

#[test]
fn the_adult_question_never_keeps_the_year() {
    assert_eq!(check::year(NOW), 2026);
    assert_eq!(check::year(0), 1970);
    assert_eq!(check::answer(2007, NOW), Answer::Adult);
    assert_eq!(check::answer(2008, NOW), Answer::Unsure);
    assert_eq!(check::answer(2009, NOW), Answer::Child);
    assert_eq!(check::answer(2026, NOW), Answer::Child);
    assert_eq!(check::answer(2030, NOW), Answer::Unsure);
    assert_eq!(check::answer(1800, NOW), Answer::Unsure);

    let db = Sqlite::new();
    let (status, body) = confirm(&db, PAT, "guardian", 1985);
    assert_eq!(status, 200, "{body}");
    assert!(!body.contains("1985"));
    assert!(!db.dump("blue_eel_adults").contains("1985"));
    assert!(!db.dump("blue_eel_learner_history").contains("1985"));
    let page = get(&db, PAT);
    assert!(page.adult.as_ref().unwrap().guardian);
    assert!(!page.adult.unwrap().educator);
}

#[test]
fn an_unsure_answer_keeps_nothing_and_a_child_is_blocked_for_good() {
    let db = Sqlite::new();
    let (status, body) = confirm(&db, PAT, "guardian", 2008);
    assert_eq!(status, 403);
    assert!(body.contains(NOT_CONFIRMED));
    assert_eq!(db.count("blue_eel_adults"), 0);
    assert_eq!(confirm(&db, PAT, "guardian", 1990).0, 200);

    let (status, child) = confirm(&db, SAM, "guardian", 2012);
    assert_eq!(status, 403);
    // The same words as an unsure answer: no hint which year passes.
    assert_eq!(child, body);
    assert_eq!(confirm(&db, SAM, "guardian", 1980).0, 403);
    assert_eq!(confirm(&db, SAM, "educator", 1980).0, 403);
    assert!(get(&db, SAM).adult.is_none());
    let (status, _) = post(
        &db,
        SAM,
        r#"{"action":"add_learner","nickname":"Robin","avatar":"otter"}"#,
    );
    assert_eq!(status, 403);
}

#[test]
fn an_educator_is_not_a_guardian() {
    let db = Sqlite::new();
    assert_eq!(confirm(&db, PAT, "educator", 1980).0, 200);
    let (status, body) = post(
        &db,
        PAT,
        r#"{"action":"add_learner","nickname":"Robin","avatar":"otter"}"#,
    );
    assert_eq!(status, 403);
    assert!(body.contains("as a guardian"));
    assert_eq!(confirm(&db, PAT, "guardian", 1980).0, 200);
    let adult = get(&db, PAT).adult.unwrap();
    assert!(adult.guardian && adult.educator);
}

#[test]
fn sign_up_needs_a_verified_email_the_review_and_an_open_country() {
    let db = Sqlite::new();
    let body = format!(
        r#"{{"action":"confirm_adult","role":"guardian","birth_year":1980,"notice":{}}}"#,
        notice()
    );
    let unverified = run(handle(
        &db,
        &open(),
        Request {
            verified: false,
            ..req(PAT, "POST", &body, &RANDOM)
        },
    ));
    assert_eq!(unverified.status, 403);
    assert!(unverified.body.contains("verified"));
    let committed = Consent::committed().unwrap();
    let (status, words) = post_with(&db, &committed, PAT, &body, &RANDOM);
    assert_eq!(status, 403);
    assert!(words.contains(NOT_OPEN_HERE));
    let abroad = run(handle(
        &db,
        &open(),
        Request {
            country: Some("FR"),
            ..req(PAT, "POST", &body, &RANDOM)
        },
    ));
    assert_eq!(abroad.status, 403);
    assert_eq!(db.count("blue_eel_adults"), 0);
    let stale = r#"{"action":"confirm_adult","role":"guardian","birth_year":1980,"notice":0}"#;
    assert_eq!(post(&db, PAT, stale).0, 409);
}

#[test]
fn a_guardian_adds_learners_and_sees_only_their_own() {
    let db = Sqlite::new();
    let robin = guardian_with_learner(&db, PAT);
    let page = get(&db, PAT);
    assert_eq!(page.learners.len(), 1);
    let learner = &page.learners[0];
    assert_eq!(learner.nickname, "Robin");
    assert_eq!(learner.avatar, "otter");
    assert_eq!((learner.consent_level, learner.guardians), (0, 1));
    assert_eq!(robin.len(), 32);
    assert_eq!(confirm(&db, SAM, "guardian", 1980).0, 200);
    assert_eq!(get(&db, SAM).learners, []);
    // Sam can't pair, invite or unpair Pat's learner: the same 404 as none.
    for action in [
        format!(r#"{{"action":"pair_device","learner":"{robin}","device":"Tablet"}}"#),
        format!(r#"{{"action":"invite_guardian","learner":"{robin}"}}"#),
        format!(r#"{{"action":"unpair","learner":"{robin}","device":"abcd1234"}}"#),
    ] {
        let (status, body) = post(&db, SAM, &action);
        assert_eq!(status, 404, "{action}");
        assert!(!body.contains("Robin"));
    }
    for bad in [
        r#"{"action":"add_learner","nickname":"","avatar":"otter"}"#,
        r#"{"action":"add_learner","nickname":"Robin Alexander Featherstonehaugh","avatar":"otter"}"#,
        r#"{"action":"add_learner","nickname":"Robin1","avatar":"otter"}"#,
        r#"{"action":"add_learner","nickname":"Robin","avatar":"selfie"}"#,
        r#"{"action":"add_learner","nickname":"Robin","avatar":"otter","birthday":"2019-01-01"}"#,
        "not json",
    ] {
        let (status, _) = post(&db, PAT, bad);
        assert_eq!(status, 400, "{bad}");
    }
}

#[test]
fn a_guardian_has_at_most_ten_learners() {
    let db = Sqlite::new();
    assert_eq!(confirm(&db, PAT, "guardian", 1980).0, 200);
    for seed in 0..10 {
        let (status, body) = post_with(
            &db,
            &open(),
            PAT,
            r#"{"action":"add_learner","nickname":"Robin","avatar":"owl"}"#,
            &random(seed),
        );
        assert_eq!(status, 200, "{body}");
    }
    let (status, body) = post_with(
        &db,
        &open(),
        PAT,
        r#"{"action":"add_learner","nickname":"Robin","avatar":"owl"}"#,
        &random(99),
    );
    assert_eq!(status, 400);
    assert!(body.contains("up to 10"));
}

#[test]
fn a_device_pairs_with_a_code_once_and_the_guardian_unpairs_it() {
    let db = Sqlite::new();
    let robin = guardian_with_learner(&db, PAT);
    let (status, body) = post(
        &db,
        PAT,
        &format!(r#"{{"action":"pair_device","learner":"{robin}","device":"Kitchen tablet"}}"#),
    );
    assert_eq!(status, 200, "{body}");
    let code = code_of(&body);
    assert_eq!(code.len(), check::CODE_LENGTH);
    assert!(!db.dump("blue_eel_learner_codes").contains(&code));

    // Not paired yet.
    assert_eq!(run(device(&db, &key_hash(), "GET", "", NOW)).status, 404);
    assert_eq!(pair(&db, "WRONGCODE2").0, 404);
    let typed = format!("{}-{}", &code[..5], code[5..].to_lowercase());
    let (status, body) = pair(&db, &typed);
    assert_eq!(status, 200, "{body}");
    let paired: Paired = serde_json::from_str(&body).unwrap();
    assert_eq!(paired.nickname, "Robin");
    // A used code is gone.
    assert_eq!(db.count("blue_eel_learner_codes"), 0);
    assert_eq!(pair(&db, &code).0, 404);
    let seen = run(device(&db, &key_hash(), "GET", "", NOW + 3 * 86_400));
    assert_eq!(seen.status, 200);

    let page = get(&db, PAT);
    let devices = &page.learners[0].devices;
    assert_eq!(devices.len(), 1);
    assert_eq!(devices[0].name, "Kitchen tablet");
    assert_eq!(devices[0].last_seen_day, (NOW + 3 * 86_400) / 86_400);
    assert!(!db.dump("blue_eel_learner_devices").contains(KEY));

    let id = devices[0].id.clone();
    let (status, body) = post(
        &db,
        PAT,
        &format!(r#"{{"action":"unpair","learner":"{robin}","device":"{id}"}}"#),
    );
    assert_eq!(status, 200, "{body}");
    assert_eq!(run(device(&db, &key_hash(), "GET", "", NOW)).status, 404);
    assert_eq!(
        db.events(),
        [
            "adult_confirmed",
            "learner_created",
            "pair_code_made",
            "device_paired",
            "device_unpaired"
        ]
    );
}

#[test]
fn a_pairing_code_expires_and_a_paired_device_cant_move_learners() {
    let db = Sqlite::new();
    let robin = guardian_with_learner(&db, PAT);
    let make = |random: &[u8; 32]| {
        let (status, body) = post_with(
            &db,
            &open(),
            PAT,
            &format!(r#"{{"action":"pair_device","learner":"{robin}","device":"Tablet"}}"#),
            random,
        );
        assert_eq!(status, 200, "{body}");
        code_of(&body)
    };
    let late = make(&random(1));
    let body = format!(r#"{{"code":"{late}"}}"#);
    let expired = run(device(
        &db,
        &key_hash(),
        "POST",
        &body,
        NOW + PAIR_SECONDS + 1,
    ));
    assert_eq!(expired.status, 404);

    assert_eq!(pair(&db, &late).0, 200);
    // A second learner's code can't take the device over.
    let (status, body) = post_with(
        &db,
        &open(),
        PAT,
        r#"{"action":"add_learner","nickname":"Kit","avatar":"fox"}"#,
        &random(2),
    );
    assert_eq!(status, 200, "{body}");
    let kit = get(&db, PAT)
        .learners
        .into_iter()
        .find(|l| l.nickname == "Kit")
        .unwrap()
        .id;
    let (status, body) = post_with(
        &db,
        &open(),
        PAT,
        &format!(r#"{{"action":"pair_device","learner":"{kit}","device":"Tablet"}}"#),
        &random(3),
    );
    assert_eq!(status, 200);
    assert_eq!(pair(&db, &code_of(&body)).0, 409);
}

#[test]
fn a_second_guardian_joins_by_invite_and_a_third_cant() {
    let db = Sqlite::new();
    let robin = guardian_with_learner(&db, PAT);
    let (status, body) = post(
        &db,
        PAT,
        &format!(r#"{{"action":"invite_guardian","learner":"{robin}"}}"#),
    );
    assert_eq!(status, 200, "{body}");
    let code = code_of(&body);
    let accept = format!(r#"{{"action":"accept_invite","code":"{code}"}}"#);
    // Only a confirmed guardian can accept.
    assert_eq!(post(&db, SAM, &accept).0, 403);
    assert_eq!(confirm(&db, SAM, "guardian", 1979).0, 200);
    let (status, body) = post(&db, SAM, &accept);
    assert_eq!(status, 200, "{body}");
    let sams = get(&db, SAM);
    assert_eq!(sams.learners.len(), 1);
    assert_eq!(sams.learners[0].guardians, 2);
    // Sam has equal rights: they can pair a device.
    let (status, _) = post(
        &db,
        SAM,
        &format!(r#"{{"action":"pair_device","learner":"{robin}","device":"Phone"}}"#),
    );
    assert_eq!(status, 200);
    let (status, body) = post(
        &db,
        PAT,
        &format!(r#"{{"action":"invite_guardian","learner":"{robin}"}}"#),
    );
    assert_eq!(status, 400);
    assert!(body.contains("up to 2"));
    assert_eq!(post(&db, SAM, &accept).0, 404);
}

#[test]
fn the_history_is_append_only_for_three_years() {
    let db = Sqlite::new();
    guardian_with_learner(&db, PAT);
    assert!(
        db.raw("UPDATE blue_eel_learner_history SET event = 'x'")
            .is_err()
    );
    assert!(db.raw("DELETE FROM blue_eel_learner_history").is_err());
    let history = db.dump("blue_eel_learner_history");
    assert!(!history.contains("Robin") && !history.contains("otter"));
    // A row older than three years may go (phase 4's retention).
    db.raw(
        "INSERT INTO blue_eel_learner_history (id, at, learner_id, actor, event, detail) \
         VALUES ('old', 1, '', 'auth0|pat', 'adult_confirmed', '')",
    )
    .unwrap();
    assert_eq!(
        db.raw("DELETE FROM blue_eel_learner_history WHERE id = 'old'")
            .unwrap(),
        1
    );
}

/// What the management app and Blue Eel send and read, in
/// `tests/guardians-wire.json`; the app's test reads the same file.
#[test]
fn the_wire_file_is_what_the_worker_reads_and_writes() {
    #[derive(serde::Deserialize)]
    struct Wire {
        page: GuardianPage,
        actions: Vec<GuardianAction>,
        pair: PairRequest,
        paired: Paired,
        avatars: Vec<String>,
    }
    let wire: Wire = serde_json::from_str(include_str!("../../tests/guardians-wire.json")).unwrap();
    assert_eq!(wire.page.learners[0].devices[0].id.len(), 8);
    assert_eq!(wire.actions.len(), 6, "one of each action");
    assert!(check::typed_code(&wire.pair.code).is_some());
    assert!(matches!(
        &wire.actions[5],
        GuardianAction::AcceptInvite { code } if check::typed_code(code).is_some()
    ));
    assert!(check::avatar(&wire.paired.avatar).is_ok());
    assert_eq!(wire.avatars, check::AVATARS, "the pictures Blue Eel draws");
    // The page the Worker answers carries the committed notice's words.
    let db = Sqlite::new();
    let page = get(&db, PAT);
    let notice = Notice::committed().unwrap();
    assert_eq!(page.notice, notice.version);
    assert_eq!(page.notice_items.len(), notice.item.len());
    assert_eq!(page.notice_items[0].says, notice.item[0].says);
    // Blue Eel's JavaScript pairs at this route with the learner's key.
    let pairing = include_str!("../../../blue_eel/src/pairing.rs");
    assert!(pairing.contains(r#""/api/learner/pair""#));
    assert!(pairing.contains("'Learner ' + saved.key"));
}
