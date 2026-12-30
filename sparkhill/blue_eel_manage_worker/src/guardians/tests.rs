//! Guardians and their learners on `SQLite` (the engine D1
//! runs), through the same `product_db` statements the Worker sends.

use super::consent::{Consent, Notice};
use super::wire::GuardianPage;
use super::*;
use crate::access::tests::{NOW, run};
use crate::feedback::tests::Sqlite;

mod kept_roles;
mod parent_form;
mod rights;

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
    let answer = run(handle(db, db, consent, req(sub, "POST", body, random)));
    (answer.status, answer.body)
}

fn get(db: &Sqlite, sub: &str) -> GuardianPage {
    let answer = run(handle(db, db, &open(), req(sub, "GET", "", &RANDOM)));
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

/// `role` with no year, as an adult who confirmed the other one sends it.
fn confirm_role(db: &Sqlite, sub: &str, role: &str) -> (u16, String) {
    let notice = notice();
    post(
        db,
        sub,
        &format!(r#"{{"action":"confirm_adult","role":"{role}","notice":{notice}}}"#),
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

#[test]
fn the_notice_names_every_column_the_worker_keeps_about_learners() {
    let notice = Notice::committed().unwrap();
    let mut tables: Vec<&product_db::Table> = tables::ALL.to_vec();
    tables.extend(crate::grants::tables::ALL);
    tables.extend(crate::programs::tables::ALL);
    tables.extend(crate::retention::tables::ALL);
    tables.extend(crate::schools::tables::ALL);
    tables.push(&crate::closing::tables::PARKED);
    // And names no table the Worker no longer keeps (decision 0005's
    // device-keyed sharing, retired 2026-12-22).
    for item in &notice.item {
        assert!(
            tables.iter().any(|t| t.name == item.table),
            "learner-notice.toml names {}, which the Worker doesn't keep",
            item.table
        );
    }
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
fn consent_opens_level_0_and_signed_form_sharing_while_the_review_is_pending() {
    let committed = Consent::committed().unwrap();
    assert!(
        !committed.reviewed,
        "only a needs-human PR naming HUM-EQXE sets reviewed"
    );
    // Jim, 2026-12-14: sign-up opens in the United States before the
    // lawyer review answers, at level 0 only.
    assert!(committed.open_while_review_pending);
    assert!(committed.open_in(Some("US")));
    assert!(!committed.open_in(Some("GB")) && !committed.open_in(None));
    assert!(committed.allows(0, ""));
    assert!(!committed.allows(1, "email-plus"));
    // Jim, 2026-12-21: a signed consent form opens sharing (level 2)
    // while the review is pending; it meets level 1 too, which stays
    // closed on its own.
    assert!(committed.allows(2, "signed-form"));
    assert!(!committed.allows(1, "signed-form"));
    assert!(!committed.allows(2, "email-plus"));
    let mut shut = committed.clone();
    shut.open_while_review_pending = false;
    assert!(!shut.allows(2, "signed-form"));
    // Levels 1 and 2 need the review even when a method is listed.
    let mut pending = committed.clone();
    pending.level[1].methods = vec!["email-plus".into()];
    assert!(!pending.allows(1, "email-plus"));
    pending.open_while_review_pending = false;
    assert!(!pending.open_in(Some("US")));
    let mut reviewed = open();
    reviewed.open_while_review_pending = false;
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
fn an_adult_adds_the_other_role_without_the_year_again() {
    for (first, second) in [("guardian", "educator"), ("educator", "guardian")] {
        let db = Sqlite::new();
        // A first answer needs the year, and leaving it out keeps nothing.
        assert_eq!(confirm_role(&db, PAT, first).0, 400);
        assert_eq!(db.count("blue_eel_adults"), 0);
        assert_eq!(confirm(&db, PAT, first, 1980).0, 200);
        let (status, body) = confirm_role(&db, PAT, second);
        assert_eq!(status, 200, "{body}");
        let adult = get(&db, PAT).adult.unwrap();
        assert!(adult.guardian && adult.educator);
    }
    // Leaving the year out is no way round a block.
    let db = Sqlite::new();
    assert_eq!(confirm(&db, SAM, "guardian", 2012).0, 403);
    assert_eq!(confirm_role(&db, SAM, "educator").0, 403);
    assert!(get(&db, SAM).adult.is_none());
}

/// A page opened before the year was asked only once still sends it.
#[test]
fn a_mistyped_year_never_takes_a_confirmed_role_away() {
    let db = Sqlite::new();
    let robin = guardian_with_learner(&db, PAT);
    for year in [2010, 2008, 2030] {
        let (status, body) = confirm(&db, PAT, "educator", year);
        assert_eq!(status, 403);
        assert!(body.contains(NOT_CONFIRMED));
    }
    let page = get(&db, PAT);
    let adult = page.adult.unwrap();
    assert!(
        adult.guardian && !adult.educator,
        "only the new role is refused"
    );
    assert_eq!(page.learners.len(), 1);
    // Their learner's data is still theirs to see, save, pause and delete.
    for action in ["data", "export", "pause", "delete_learner"] {
        let body = format!(r#"{{"action":"{action}","learner":"{robin}"}}"#);
        let (status, answer) = post(&db, PAT, &body);
        assert_eq!(status, 200, "{action}: {answer}");
    }
    assert_eq!(get(&db, PAT).learners, []);

    // The other order: a teacher keeps teaching.
    assert_eq!(confirm(&db, SAM, "educator", 1980).0, 200);
    assert_eq!(confirm(&db, SAM, "guardian", 2010).0, 403);
    let adult = get(&db, SAM).adult.unwrap();
    assert!(adult.educator && !adult.guardian);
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
        &db,
        &open(),
        Request {
            verified: false,
            ..req(PAT, "POST", &body, &RANDOM)
        },
    ));
    assert_eq!(unverified.status, 403);
    assert!(unverified.body.contains("verified"));
    let mut closed = Consent::committed().unwrap();
    closed.open_while_review_pending = false;
    let (status, words) = post_with(&db, &closed, PAT, &body, &RANDOM);
    assert_eq!(status, 403);
    assert!(words.contains(NOT_OPEN_HERE));
    let abroad = run(handle(
        &db,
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
    // Sam can't invite to Pat's learner: the same 404 as none.
    let invite = format!(r#"{{"action":"invite_guardian","learner":"{robin}"}}"#);
    let (status, body) = post(&db, SAM, &invite);
    assert_eq!(status, 404);
    assert!(!body.contains("Robin"));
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
    assert!(
        db.events().ends_with(&[
            "invite_made".to_owned(),
            "adult_confirmed".to_owned(),
            "guardian_added".to_owned()
        ]),
        "{:?}",
        db.events()
    );
    // No device actions: pairing is gone (decision 0006 item 4).
    let (status, _) = post(
        &db,
        SAM,
        &format!(r#"{{"action":"pair_device","learner":"{robin}","device":"Phone"}}"#),
    );
    assert_eq!(status, 400);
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

/// What the management app sends and reads, in
/// `tests/guardians-wire.json`; the app's test reads the same file.
#[test]
fn the_wire_file_is_what_the_worker_reads_and_writes() {
    #[derive(serde::Deserialize)]
    struct Wire {
        page: GuardianPage,
        actions: Vec<GuardianAction>,
        avatars: Vec<String>,
    }
    let wire: Wire = serde_json::from_str(include_str!("../../tests/guardians-wire.json")).unwrap();
    assert_eq!(wire.page.learners[0].guardians, 1);
    assert_eq!(
        wire.actions.len(),
        14,
        "one of each action, two of them twice"
    );
    assert!(matches!(
        &wire.actions[5],
        GuardianAction::AcceptInvite { code } if check::typed_code(code).is_some()
    ));
    assert_eq!(wire.avatars, check::AVATARS, "the pictures Blue Eel draws");
    // The page the Worker answers carries the committed notice's words.
    let db = Sqlite::new();
    let page = get(&db, PAT);
    let notice = Notice::committed().unwrap();
    assert_eq!(page.notice, notice.version);
    assert_eq!(page.notice_items.len(), notice.item.len());
    assert_eq!(page.notice_items[0].says, notice.item[0].says);
}

#[test]
fn five_wrong_invite_codes_an_hour_then_a_429_even_for_the_right_one() {
    let db = Sqlite::new();
    let robin = guardian_with_learner(&db, PAT);
    let (status, body) = post(
        &db,
        PAT,
        &format!(r#"{{"action":"invite_guardian","learner":"{robin}"}}"#),
    );
    assert_eq!(status, 200, "{body}");
    let right = format!(
        r#"{{"action":"accept_invite","code":"{}"}}"#,
        code_of(&body)
    );
    assert_eq!(confirm(&db, SAM, "guardian", 1979).0, 200);
    let wrong = r#"{"action":"accept_invite","code":"AAAAA-AAAAA"}"#;
    let typo = r#"{"action":"accept_invite","code":"not a code"}"#;
    for body in [wrong, typo, wrong, wrong, wrong] {
        let (status, answer) = post(&db, SAM, body);
        assert_eq!(status, 404, "{answer}");
        assert!(answer.contains("isn't right"), "{answer}");
    }
    let (status, answer) = post(&db, SAM, &right);
    assert_eq!(status, 429, "{answer}");
    assert!(answer.contains("wait an hour"), "{answer}");
    // Another adult's count is their own.
    assert_eq!(confirm(&db, "auth0|lee", "guardian", 1985).0, 200);
    assert_eq!(post(&db, "auth0|lee", wrong).0, 404);
    // The history keeps the tries' numbers, never the codes typed.
    let history = db.dump("blue_eel_learner_history");
    assert!(!history.contains("AAAAA") && !history.contains("not a code"));
    assert_eq!(
        db.events()
            .iter()
            .filter(|e| *e == "invite_code_wrong")
            .count(),
        6
    );
    // An hour later the right code works.
    let later = NOW + WRONG_CODES_WINDOW + 1;
    let answer = run(handle(
        &db,
        &db,
        &open(),
        Request {
            now: later,
            ..req(SAM, "POST", &right, &RANDOM)
        },
    ));
    assert_eq!(answer.status, 200, "{}", answer.body);
    assert_eq!(get(&db, SAM).learners.len(), 1);
}
