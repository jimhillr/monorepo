//! Each document's version moves with its words, and nobody on an older
//! one keeps or shares anything new.

use auth_sdk_access_ui::wire::REQUEST_PATH;
use auth_sdk_authz::access::MemoryStore;
use auth_sdk_token_check::User;

use super::*;
use crate::access::load;
use crate::access::tests::{ADMIN, NOW, run, with_expert};
use crate::feedback::tests::Sqlite;
use crate::guardians::check::hash;
use crate::guardians::consent::Consent;
use crate::guardians::wire::GuardianPage;
use crate::guardians::{Request, handle};

const PAT: &str = "auth0|pat";

/// The committed expert agreement's version.
pub(crate) fn expert() -> u32 {
    ExpertAgreement::committed().unwrap().version
}

/// What an expert's app sends to accept it.
pub(crate) fn agree() -> &'static str {
    format!(r#"{{"action":"agree","version":{}}}"#, expert()).leak()
}

/// `sub` accepted it as it is now.
pub(crate) fn accepted(db: &Sqlite, sub: &str) {
    db.write_sql(&format!(
        "INSERT INTO blue_eel_expert_asks (sub, agreed_at, agreement) VALUES ('{sub}', {NOW}, {})",
        expert()
    ));
}

/// Every document an adult agrees to: its name, its version and a
/// fingerprint of the words they agree to. A change to the words fails here.
/// If it changes what someone agrees to, raise the file's `version`, say
/// what changed in `changed`, and write both here. If it only fixes a typo,
/// write the new fingerprint alone (standards AGR-103).
const WORDS: [(&str, u32, &str); 4] = [
    (
        "learner-notice.toml",
        14,
        "d66036cf575e400a8f9840e43068fb2f56b82a2ccc8f0990062e9e0845060a07",
    ),
    (
        "expert-agreement.toml",
        2,
        "2d551e979ec12148f5c555bd136423df76b6311efba377fd6809a2cbcb3a2b58",
    ),
    (
        "school-notice.toml",
        3,
        "27aab43d0e2a9868a1296724bdcaac26c9e26421c6600c7a359824e1c3d687fd",
    ),
    (
        "consent-form.txt",
        2,
        "704a0519c9117bf8482a0ead2174b10ebb2675f8f11fd26f71dbef35129e4d21",
    ),
];

#[test]
fn a_change_to_the_words_is_a_new_version_on_purpose() {
    let notice = Notice::committed().unwrap();
    let items: Vec<String> = notice
        .item
        .iter()
        .map(|i| format!("{} {}", i.level, i.says))
        .collect();
    let expert = ExpertAgreement::committed().unwrap();
    let school = crate::schools::Notice::committed().unwrap();
    let home = &school.home;
    let mut taught = school.terms.clone();
    taught.push(home.title.clone());
    taught.extend(home.shares.clone());
    taught.extend(home.who_sees.clone());
    taught.push(home.kept.clone());
    taught.extend(home.never.clone());
    let now = [
        (notice.version, items.join("\n")),
        (expert.version, expert.terms.join("\n")),
        (school.version, taught.join("\n")),
        (
            crate::grants::forms::wording(),
            crate::grants::forms::TEMPLATE.to_owned(),
        ),
    ];
    for ((name, version, words), (committed, text)) in WORDS.into_iter().zip(now) {
        assert_eq!(
            (committed, hash(&text).as_str()),
            (version, words),
            "{name}'s words or version changed: see WORDS"
        );
    }
    for changed in [&notice.changed, &expert.changed, &school.changed] {
        assert_ne!(changed.trim(), "");
    }
}

fn consent() -> Consent {
    Consent::committed().unwrap()
}

fn post(db: &Sqlite, country: &str, body: &str) -> (u16, String) {
    let answer = run(handle(
        db,
        db,
        &consent(),
        Request {
            sub: PAT,
            verified: true,
            method: "POST",
            body,
            now: NOW,
            country: Some(country),
            random: &[u8::try_from(body.len()).unwrap(); 32],
        },
    ));
    (answer.status, answer.body)
}

fn page(body: &str) -> GuardianPage {
    serde_json::from_str(body).unwrap()
}

/// Pat, a guardian and a teacher looking after Robin, who agreed to the
/// notice before this one.
fn on_the_last_notice() -> (Sqlite, String) {
    let db = Sqlite::new();
    let notice = Notice::committed().unwrap().version;
    for role in ["guardian", "educator"] {
        let confirm = format!(
            r#"{{"action":"confirm_adult","role":"{role}","birth_year":1980,"notice":{notice}}}"#
        );
        assert_eq!(post(&db, "US", &confirm).0, 200);
    }
    let add = r#"{"action":"add_learner","nickname":"Robin","avatar":"otter"}"#;
    let (status, body) = post(&db, "US", add);
    assert_eq!(status, 200, "{body}");
    assert_eq!(page(&body).agree_again, None);
    db.write_sql(&format!(
        "UPDATE blue_eel_adults SET notice = {}",
        notice - 1
    ));
    (db, page(&body).learners[0].id.clone())
}

#[test]
fn an_older_notice_keeps_nothing_new_and_never_stops_a_right() {
    let (db, robin) = on_the_last_notice();
    let act = |action: &str| {
        post(
            &db,
            "US",
            &format!(r#"{{"action":"{action}","learner":"{robin}"}}"#),
        )
    };
    for (action, body) in [
        ("add_learner", r#","nickname":"Sam","avatar":"fox""#),
        ("accept_invite", r#","code":"AAAAA-AAAAA""#),
    ] {
        let (status, answer) = post(&db, "US", &format!(r#"{{"action":"{action}"{body}}}"#));
        assert_eq!(status, 409, "{action}: {answer}");
        assert!(answer.contains(NOTICE_FIRST), "{answer}");
    }
    assert_eq!(act("invite_guardian").0, 409);
    assert_eq!(act("resume").0, 409);
    let start = format!(r#"{{"action":"start","learner":"{robin}","minutes":15}}"#);
    let session = |method, body| {
        run(crate::sessions::handle(
            &db,
            crate::sessions::Request {
                sub: PAT,
                verified: true,
                sharing: true,
                schools: true,
                method,
                body,
                now: NOW,
            },
        ))
        .status
    };
    assert_eq!(session("POST", &start), 409);
    assert_eq!(session("GET", ""), 200);
    // Their rights: see, save, correct, pause and delete.
    assert_eq!(act("data").0, 200);
    assert_eq!(act("export").0, 200);
    let correct =
        format!(r#"{{"action":"correct","learner":"{robin}","nickname":"Rob","avatar":"owl"}}"#);
    assert_eq!(post(&db, "US", &correct).0, 200);
    assert_eq!(act("pause").0, 200);
    assert_eq!(act("delete_learner").0, 200);
}

#[test]
fn programs_and_schools_wait_for_the_notice_too() {
    let (db, _) = on_the_last_notice();
    let programs = |body| {
        run(crate::programs::handle(
            &db,
            crate::programs::Request {
                sub: PAT,
                verified: true,
                method: "POST",
                body,
                now: NOW,
                random: &[4; 32],
            },
        ))
    };
    let made = programs(r#"{"action":"make","name":"Week 1","practice":["a"],"technique":""}"#);
    assert_eq!(made.status, 409, "{}", made.body);
    // Removing isn't refused for the notice: this one isn't theirs.
    assert_eq!(programs(r#"{"action":"remove","program":"x"}"#).status, 404);
    let schools = |body| {
        run(crate::schools::handle(
            &db,
            crate::schools::Request {
                sub: PAT,
                verified: true,
                method: "POST",
                body,
                now: NOW,
                random: &[5; 32],
            },
        ))
    };
    let added = schools(r#"{"action":"add_school","name":"Hill School","notice":2}"#);
    assert_eq!(added.status, 409, "{}", added.body);
    assert!(added.body.contains(NOTICE_FIRST));
    assert_eq!(
        schools(r#"{"action":"end_school","school":"x"}"#).status,
        404
    );
}

#[test]
fn agreeing_again_needs_the_newest_version_and_no_birth_year() {
    let (db, _) = on_the_last_notice();
    let notice = Notice::committed().unwrap();
    let agree = |version| format!(r#"{{"action":"agree_notice","notice":{version}}}"#);
    let old = post(&db, "US", &agree(notice.version - 1));
    assert_eq!(old.0, 409, "{}", old.1);
    let read = run(handle(
        &db,
        &db,
        &consent(),
        Request {
            sub: PAT,
            verified: true,
            method: "GET",
            body: "",
            now: NOW,
            country: Some("US"),
            random: &[3; 32],
        },
    ));
    assert_eq!(page(&read.body).agree_again, Some(notice.changed));
    // Even where sign-up isn't open, so nobody is left on an old one.
    let (status, body) = post(&db, "FR", &agree(notice.version));
    assert_eq!(status, 200, "{body}");
    let after = page(&body);
    assert_eq!(after.agree_again, None);
    let adult = after.adult.unwrap();
    assert!(adult.guardian && adult.educator);
    assert!(db.events().contains(&NOTICE_AGREED.to_owned()));
    let add = r#"{"action":"add_learner","nickname":"Sam","avatar":"fox"}"#;
    let (status, body) = post(&db, "US", add);
    assert_eq!(status, 200, "{body}");
}

#[test]
fn someone_who_never_answered_the_adult_question_has_nothing_to_agree_again() {
    let db = Sqlite::new();
    let version = Notice::committed().unwrap().version;
    let agree = format!(r#"{{"action":"agree_notice","notice":{version}}}"#);
    assert_eq!(post(&db, "US", &agree).0, 403);
    assert_eq!(db.count("blue_eel_adults"), 0);
}

fn user(sub: &str) -> User {
    User {
        sub: sub.into(),
        email: Some("ana@example.com".into()),
    }
}

/// What `sub`'s call to `route` answers.
fn call(db: &Sqlite, sub: &str, route: crate::api::Route, method: &str, body: &str) -> ApiResponse {
    let access = if sub == "auth0|expert" {
        with_expert()
    } else {
        load(ADMIN, MemoryStore::with_emails()).unwrap()
    };
    run(crate::api::answer(
        crate::api::Call {
            route,
            method,
            body,
            now: NOW,
        },
        Ok(user(sub)),
        Some(&access),
        Some(db),
    ))
}

#[test]
fn an_expert_on_an_older_agreement_is_asked_again_and_writes_nothing_until_then() {
    use crate::api::Route;
    let expert_sub = "auth0|expert";
    let db = Sqlite::new();
    // As every acceptance from before versions were kept.
    db.write_sql("INSERT INTO blue_eel_expert_asks (sub, agreed_at) VALUES ('auth0|expert', 5)");
    let me = call(&db, expert_sub, Route::Me, "GET", "").body;
    assert!(
        me.contains(r#""expert_agreement":true,"expert_agreement_changed":true"#),
        "{me}"
    );
    let note = r#"{"action":"add","version":"v2","aligned":true,"letter":"b","tags":[],"text":"Low.","name":"Ana"}"#;
    let refused = call(&db, expert_sub, Route::Feedback, "POST", note);
    assert_eq!(refused.status, 403, "{}", refused.body);
    assert!(refused.body.contains(crate::asks::AGREE_FIRST));
    for route in [Route::Questions, Route::Tracings] {
        assert_eq!(call(&db, expert_sub, route, "POST", "{}").status, 403);
    }
    // Reading goes on, and the admin set the terms.
    assert_eq!(
        call(&db, expert_sub, Route::Feedback, "GET", "").status,
        200
    );
    assert_eq!(
        call(&db, "auth0|owner", Route::Feedback, "POST", note).status,
        200
    );

    let request = crate::api::route("POST", REQUEST_PATH);
    let agree = |version| format!(r#"{{"action":"agree","version":{version}}}"#);
    // An older version, or an app from before versions.
    for body in [agree(expert() - 1), r#"{"action":"agree"}"#.to_owned()] {
        assert_eq!(call(&db, expert_sub, request, "POST", &body).status, 409);
    }
    let agreed = call(&db, expert_sub, request, "POST", &agree(expert()));
    assert_eq!(agreed.status, 200, "{}", agreed.body);
    assert!(
        db.dump("blue_eel_expert_asks")
            .contains(&expert().to_string())
    );
    let me = call(&db, expert_sub, Route::Me, "GET", "").body;
    assert!(!me.contains("expert_agreement"), "{me}");
    assert_eq!(
        call(&db, expert_sub, Route::Feedback, "POST", note).status,
        200
    );
}

/// The load evals measure an expert and a guardian who may act, not a
/// refusal that they haven't agreed to the newest version.
#[test]
fn the_load_evals_people_agreed_to_the_newest_documents() {
    let seed = include_str!("../../perf/seed.sql");
    let notice = Notice::committed().unwrap().version;
    for row in [
        format!("('test|guardian', 1, 0, 0, {notice}, "),
        format!("1797033700, {})", expert()),
    ] {
        assert!(seed.contains(&row), "put {row} in perf/seed.sql");
    }
}
