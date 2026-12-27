//! Blue Eel's personas on `SQLite` (the engine D1 runs), through the same
//! routes and `product_db` statements the Worker sends: each persona runs
//! as its sample account on sample rows only, never reaches a real row,
//! never changes consent or sharing, and only narrows what the account may
//! do (`auth_sdk` decision 0007 items 6 to 8).
//!
//! The tests tagged `@persona:<key>` run Blue Eel's API as that persona
//! (rule PER-006).

use auth_sdk_access_ui::wire::flags::PersonasPage;
use auth_sdk_authz::access::MemoryStore;
use auth_sdk_authz::flags::MemoryFlagStore;
use auth_sdk_token_check::User;
use product_db::{Op, Select};

use super::*;
use crate::access::tests::{NOW, run, with_expert};
use crate::api::{ApiResponse, Route};
use crate::feedback::Author;
use crate::feedback::tests::Sqlite;
use crate::guardians::consent::{Consent, Notice};
use crate::guardians::tables::{ADULTS, LEARNERS};
use crate::guardians::wire::GuardianPage;
use crate::schools::wire::SchoolsPage;
use crate::sessions::wire::SessionPage;

const ADMIN: &str = "auth0|owner";
const EXPERT: &str = "auth0|expert";
const PAT: &str = "auth0|pat";

fn flags() -> FlagService<MemoryFlagStore> {
    crate::flags::service(MemoryFlagStore::new()).unwrap()
}

fn user(sub: &str) -> User {
    User {
        sub: sub.to_owned(),
        email: Some(format!("{}@example.com", &sub[6..])),
    }
}

fn open() -> Consent {
    let mut consent = Consent::committed().unwrap();
    consent.reviewed = true;
    consent.countries = vec!["US".into()];
    consent
}

const RANDOM: [u8; 32] = [9; 32];

/// A guardian call by `sub` on `db`.
fn guardian<D: Db>(db: &D, sub: &str, method: &str, body: &str) -> ApiResponse {
    guardian_with(db, sub, method, body, &RANDOM)
}

/// The same, with its own random bytes (a new learner's ID comes from them).
fn guardian_with<D: Db>(
    db: &D,
    sub: &str,
    method: &str,
    body: &str,
    random: &[u8; 32],
) -> ApiResponse {
    run(crate::guardians::handle(
        db,
        db,
        &open(),
        crate::guardians::Request {
            sub,
            verified: true,
            method,
            body,
            now: NOW,
            country: Some("US"),
            random,
        },
    ))
}

fn guardian_page<D: Db>(db: &D, sub: &str) -> GuardianPage {
    let answer = guardian(db, sub, "GET", "");
    assert_eq!(answer.status, 200, "{}", answer.body);
    serde_json::from_str(&answer.body).unwrap()
}

/// A learner session call by `sub` on `db`.
fn session<D: Db>(db: &D, sub: &str, method: &str, body: &str) -> ApiResponse {
    run(crate::sessions::handle(
        db,
        crate::sessions::Request {
            sub,
            verified: true,
            sharing: false,
            schools: false,
            method,
            body,
            now: NOW + 60,
        },
    ))
}

/// Pat, a real guardian with one real learner, Rosa.
fn with_pat(db: &Sqlite) {
    let real = Scoped::new(db, false);
    let notice = Notice::committed().unwrap().version;
    let confirm = format!(
        r#"{{"action":"confirm_adult","role":"guardian","birth_year":1980,"notice":{notice}}}"#
    );
    assert_eq!(guardian(&real, PAT, "POST", &confirm).status, 200);
    let add = r#"{"action":"add_learner","nickname":"Rosa","avatar":"cat"}"#;
    assert_eq!(guardian_with(&real, PAT, "POST", add, &[5; 32]).status, 200);
}

/// `who`'s call to `/api/personas`.
fn personas(
    access: &Access<MemoryStore>,
    flags: &FlagService<MemoryFlagStore>,
    db: &Sqlite,
    who: &str,
    body: &str,
) -> ApiResponse {
    let method = if body.is_empty() { "GET" } else { "POST" };
    run(route::answer(
        access,
        flags,
        Some(db),
        who,
        method,
        body,
        NOW,
    ))
}

fn start(
    access: &Access<MemoryStore>,
    flags: &FlagService<MemoryFlagStore>,
    db: &Sqlite,
    who: &str,
    persona: &str,
) -> PersonasPage {
    let answer = personas(
        access,
        flags,
        db,
        who,
        &format!(r#"{{"action":"start","persona":"{persona}"}}"#),
    );
    assert_eq!(answer.status, 200, "{}", answer.body);
    serde_json::from_str(&answer.body).unwrap()
}

fn acting_as(flags: &FlagService<MemoryFlagStore>, sub: &str) -> Acting {
    run(acting(Some(flags), user(sub), NOW))
}

fn nicknames(page: &GuardianPage) -> Vec<String> {
    page.learners.iter().map(|l| l.nickname.clone()).collect()
}

#[test]
fn the_committed_migration_is_persona_migration() {
    assert_eq!(
        include_str!("../../migrations/0022_blue_eel_personas.sql"),
        migration(),
        "regenerate migrations/0022_blue_eel_personas.sql from persona::migration()"
    );
}

#[test]
fn every_table_a_route_writes_is_pinned_or_left_out_on_purpose() {
    let mut tables: Vec<&str> = Vec::new();
    tables.extend(crate::guardians::tables::ALL.iter().map(|t| t.name));
    tables.extend(crate::grants::tables::ALL.iter().map(|t| t.name));
    tables.extend(crate::programs::tables::ALL.iter().map(|t| t.name));
    tables.extend(crate::retention::tables::ALL.iter().map(|t| t.name));
    tables.extend(crate::schools::tables::ALL.iter().map(|t| t.name));
    tables.push(crate::whats_new::tables::OPENED.name);
    tables.extend(
        [
            &crate::feedback::tables::FEEDBACK,
            &crate::feedback::tables::REPLIES,
            &crate::feedback::tables::HISTORY,
            &crate::tracings::tables::TRACINGS,
            &crate::tracings::tables::HISTORY,
            &crate::scorecard::tables::SCORES,
            &crate::asks::tables::ASKS,
            &crate::questions::tables::ANSWERS,
            &crate::questions::tables::REPLIES,
            &crate::questions::tables::OUTCOMES,
        ]
        .iter()
        .map(|t| t.name),
    );
    for table in &tables {
        assert!(
            SAMPLE_TABLES.contains(table) ^ OUTSIDE.contains(table),
            "{table}: add it to SAMPLE_TABLES (and a migration) or OUTSIDE"
        );
    }
    for table in SAMPLE_TABLES {
        assert!(tables.contains(table), "{table} is no route's table");
    }
    // The migration's columns are really there.
    let db = Sqlite::with_personas();
    for table in SAMPLE_TABLES {
        assert!(db.columns(table).contains(&"sample".to_owned()), "{table}");
    }
}

#[test]
fn blue_eel_declares_four_personas_on_the_sample_family() {
    let declared = declared();
    let keys: Vec<&str> = declared.personas().iter().map(|p| p.key.as_str()).collect();
    assert_eq!(keys, [GUARDIAN, LEARNER, DOMAIN_EXPERT, EDUCATOR]);
    for persona in declared.personas() {
        assert_eq!(
            persona.sample.as_deref(),
            Some(SAMPLE_FAMILY),
            "{}",
            persona.key
        );
    }
    assert_eq!(
        declared.get(DOMAIN_EXPERT).and_then(|p| p.level.as_deref()),
        Some("domain_expert")
    );
    // The flags service carries them, so the Personas page lists them.
    assert_eq!(flags().personas().personas().len(), 4);
}

#[test]
fn a_sample_account_is_the_testers_own_and_never_a_real_one() {
    let a = sample_sub(ADMIN);
    assert!(is_sample_sub(&a));
    assert_eq!(a, sample_sub(ADMIN));
    assert_ne!(a, sample_sub(EXPERT));
    assert!(!is_sample_sub(ADMIN));
    assert!(!a.contains("owner"));
}

// @persona:guardian
#[test]
fn the_guardian_persona_sees_only_the_sample_family() {
    let db = Sqlite::with_personas();
    with_pat(&db);
    let access = with_expert();
    let flags = flags();
    let page = start(&access, &flags, &db, ADMIN, GUARDIAN);
    assert_eq!(page.active.unwrap().key, GUARDIAN);
    let acting = acting_as(&flags, ADMIN);
    assert!(acting.is_persona());
    let me = acting.user();
    assert!(is_sample_sub(&me.sub));
    let mine = guardian_page(&acting.db(&db), &me.sub);
    assert_eq!(nicknames(&mine), ["Sample Ava", "Sample Ben"]);
    assert!(mine.learners.iter().all(|l| l.consent_level == 0));
    assert!(mine.adult.unwrap().guardian);
    // Pat's real page never shows the sample family, and Pat's learner
    // can't be reached from the persona, even by its ID.
    let pats = guardian_page(&Scoped::new(&db, false), PAT);
    assert_eq!(nicknames(&pats), ["Rosa"]);
    let rosa = &pats.learners[0].id;
    let data = format!(r#"{{"action":"data","learner":"{rosa}"}}"#);
    assert_eq!(
        guardian(&acting.db(&db), &me.sub, "POST", &data).status,
        404
    );
    let rows: Vec<serde_json::Value> = run(acting.db(&db).all(&Select::all(&LEARNERS))).unwrap();
    assert_eq!(rows.len(), 2);
    // The persona can add a learner; it is a sample one.
    let add = r#"{"action":"add_learner","nickname":"Try","avatar":"bee"}"#;
    let added = guardian(&acting.db(&db), &me.sub, "POST", add);
    assert_eq!(added.status, 200, "{}", added.body);
    assert_eq!(
        db.query_i64("SELECT COUNT(*) FROM blue_eel_learners WHERE sample = 1"),
        3
    );
    assert_eq!(
        db.query_i64("SELECT COUNT(*) FROM blue_eel_learners WHERE sample = 0"),
        1
    );
}

#[test]
fn starting_again_loads_the_sample_family_afresh() {
    let db = Sqlite::with_personas();
    let access = with_expert();
    let flags = flags();
    start(&access, &flags, &db, ADMIN, GUARDIAN);
    let me = acting_as(&flags, ADMIN).user();
    let add = r#"{"action":"add_learner","nickname":"Try","avatar":"bee"}"#;
    assert_eq!(
        guardian(&Scoped::new(&db, true), &me.sub, "POST", add).status,
        200
    );
    start(&access, &flags, &db, ADMIN, GUARDIAN);
    let again = guardian_page(&Scoped::new(&db, true), &me.sub);
    // Try stays as the tester's own, but the family is whole again.
    assert!(nicknames(&again).starts_with(&["Sample Ava".to_owned(), "Sample Ben".to_owned()]));
}

/// `sub`'s call to `/api/schools` on `db`.
fn schools<D: Db>(db: &D, sub: &str, method: &str, body: &str) -> SchoolsPage {
    let answer = run(crate::schools::handle(
        db,
        crate::schools::Request {
            sub,
            verified: true,
            method,
            body,
            now: NOW,
            random: &RANDOM,
        },
    ));
    assert_eq!(answer.status, 200, "{}", answer.body);
    serde_json::from_str(&answer.body).unwrap()
}

#[test]
fn what_a_persona_looks_at_is_the_same_after_any_other_persona_or_tester() {
    let db = Sqlite::with_personas();
    let access = with_expert();
    let flags = flags();
    run(access.appoint(ADMIN, PAT, "tester", "pat@example.com", "tries", NOW)).unwrap();
    // Twice each in the same second, and beside another tester's.
    for persona in [EDUCATOR, DOMAIN_EXPERT, GUARDIAN, EDUCATOR, DOMAIN_EXPERT] {
        for who in [ADMIN, PAT, ADMIN] {
            start(&access, &flags, &db, who, persona);
        }
    }
    let notes = |sub: &str| {
        let sub = sample_sub(sub);
        db.query_i64(&format!(
            "SELECT COUNT(*) FROM blue_eel_feedback WHERE author_sub = '{sub}'"
        ))
    };
    assert_eq!((notes(ADMIN), notes(PAT)), (3, 3));
    assert_eq!(db.count("blue_eel_tracings"), 6);
    assert_eq!(db.count("blue_eel_tracing_scores"), 6);
    // Only an educator has a class.
    for table in ["schools", "classes", "school_learners", "class_letters"] {
        assert_eq!(db.count(&format!("blue_eel_{table}")), 0, "{table}");
    }
}

#[test]
fn a_sample_class_another_tester_took_over_starts_afresh() {
    let db = Sqlite::with_personas();
    let access = with_expert();
    let flags = flags();
    let me = sample_sub(ADMIN);
    let sample = Scoped::new(&db, true);
    start(&access, &flags, &db, ADMIN, EDUCATOR);
    let first = schools(&sample, &me, "GET", "");
    let learner = &first.schools[0].classes[0].learners[0].id;
    // Another tester joined the school, and one claimed a learner.
    db.write_sql(&format!(
        "INSERT INTO blue_eel_school_educators (school_id, educator_sub, since, sample)
           SELECT school_id, 'sample|other', since, 1 FROM blue_eel_school_educators;
         INSERT INTO blue_eel_guardians (learner_id, guardian_sub, since, sample)
           VALUES ('{learner}', 'sample|other', 5, 1);
         UPDATE blue_eel_school_learners SET claimed = 1 WHERE learner_id = '{learner}';"
    ));
    start(&access, &flags, &db, ADMIN, EDUCATOR);
    assert_eq!(schools(&sample, &me, "GET", "").schools, first.schools);
}

// @persona:learner
#[test]
fn the_learner_persona_is_a_timed_session_that_stop_ends() {
    let db = Sqlite::with_personas();
    let access = with_expert();
    let flags = flags();
    start(&access, &flags, &db, ADMIN, LEARNER);
    let acting = acting_as(&flags, ADMIN);
    let me = acting.user();
    let page: SessionPage =
        serde_json::from_str(&session(&acting.db(&db), &me.sub, "GET", "").body).unwrap();
    assert_eq!(page.running.len(), 1);
    let ava = &sample::learner_ids(&me.sub)[0];
    assert_eq!(&page.running[0].learner, ava);
    let stopped = personas(&access, &flags, &db, ADMIN, r#"{"action":"stop"}"#);
    assert_eq!(stopped.status, 200, "{}", stopped.body);
    assert!(!acting_as(&flags, ADMIN).is_persona());
    let page: SessionPage =
        serde_json::from_str(&session(&Scoped::new(&db, true), &me.sub, "GET", "").body).unwrap();
    assert!(
        page.running.is_empty(),
        "stopping the persona ends its session"
    );
}

#[test]
fn no_persona_starts_inside_a_real_learner_session() {
    let db = Sqlite::with_personas();
    let access = with_expert();
    let flags = flags();
    // The admin is also a real guardian, running a session with Rosa.
    let real = Scoped::new(&db, false);
    let notice = Notice::committed().unwrap().version;
    let confirm = format!(
        r#"{{"action":"confirm_adult","role":"guardian","birth_year":1980,"notice":{notice}}}"#
    );
    assert_eq!(guardian(&real, ADMIN, "POST", &confirm).status, 200);
    let add = r#"{"action":"add_learner","nickname":"Rosa","avatar":"cat"}"#;
    assert_eq!(guardian(&real, ADMIN, "POST", add).status, 200);
    let rosa = guardian_page(&real, ADMIN).learners[0].id.clone();
    let begin = format!(r#"{{"action":"start","learner":"{rosa}","minutes":15}}"#);
    assert_eq!(session(&real, ADMIN, "POST", &begin).status, 200);
    let answer = personas(
        &access,
        &flags,
        &db,
        ADMIN,
        r#"{"action":"start","persona":"guardian"}"#,
    );
    assert_eq!(answer.status, 409, "{}", answer.body);
    assert!(answer.body.contains(route::IN_A_SESSION));
    assert!(!acting_as(&flags, ADMIN).is_persona());
}

// @persona:domain_expert
#[test]
fn the_domain_expert_persona_narrows_the_admin_to_an_expert() {
    let db = Sqlite::with_personas();
    let access = with_expert();
    let flags = flags();
    start(&access, &flags, &db, ADMIN, DOMAIN_EXPERT);
    let acting = acting_as(&flags, ADMIN);
    let stand_in = run(stand_in(&access, &acting, NOW)).unwrap();
    let me = acting.user();
    let can = run(crate::access::permissions(&stand_in, &me.sub));
    assert!(can.tune, "an expert's views");
    assert!(!can.appoint, "never the admin's");
    // Who the experts' pages see: the expert's role only, and the
    // agreement to read first, on the sample account.
    let answer = run(crate::account::answer(
        &me,
        &stand_in,
        Some(&acting.db(&db)),
        NOW,
    ));
    assert_eq!(answer.status, 200, "{}", answer.body);
    assert!(
        answer.body.contains(r#""roles":["expert"]"#),
        "{}",
        answer.body
    );
    assert!(
        answer.body.contains(r#""expert_agreement":true"#),
        "{}",
        answer.body
    );
    let expert = Author {
        sub: &me.sub,
        admin: false,
    };
    let notes = run(crate::feedback::handle(
        &acting.db(&db),
        expert,
        "GET",
        "",
        NOW,
    ));
    let notes: serde_json::Value = serde_json::from_str(&notes.body).unwrap();
    assert_eq!(notes["notes"].as_array().unwrap().len(), 3);
    assert_eq!(notes["notes"][1]["replies"].as_array().unwrap().len(), 1);
    // The labels agree with what Blue Eel's curves check says.
    let card = run(crate::scorecard::handle(&acting.db(&db)));
    let card: serde_json::Value = serde_json::from_str(&card.body).unwrap();
    let rows = card["rows"].as_array().unwrap();
    assert_eq!(rows.len(), 3, "{card}");
    assert!(rows.iter().all(|r| r["curves"]["agreed"] == 1), "{card}");
    // Appointing anyone through the stand-in is refused.
    let appointed = run(stand_in.appoint(&me.sub, PAT, "domain_expert", "", "try", NOW));
    assert!(appointed.is_err());
}

#[test]
fn a_persona_never_adds_a_permission() {
    let access = with_expert();
    // A tester with no expert level: the expert persona gives them nothing.
    run(access.appoint(
        ADMIN,
        PAT,
        auth_sdk_authz::levels::TESTER,
        "pat@example.com",
        "tries personas",
        NOW,
    ))
    .unwrap();
    let flags = flags();
    let db = Sqlite::with_personas();
    start(&access, &flags, &db, PAT, DOMAIN_EXPERT);
    let acting = acting_as(&flags, PAT);
    let stand_in = run(stand_in(&access, &acting, NOW)).unwrap();
    let can = run(crate::access::permissions(&stand_in, &acting.user().sub));
    assert_eq!(can, crate::access::Permissions::default());
    // And an expert who is no tester can't start one at all.
    let refused = personas(
        &access,
        &flags,
        &db,
        EXPERT,
        r#"{"action":"start","persona":"guardian"}"#,
    );
    assert_eq!(refused.status, 403, "{}", refused.body);
}

// @persona:educator
#[test]
fn the_educator_persona_starts_on_my_class_with_a_class_and_no_programs() {
    let db = Sqlite::with_personas();
    let access = with_expert();
    let flags = flags();
    start(&access, &flags, &db, ADMIN, EDUCATOR);
    let acting = acting_as(&flags, ADMIN);
    let me = acting.user();
    let adults: Vec<serde_json::Value> =
        run(acting
            .db(&db)
            .all(&Select::all(&ADULTS).filter("sub", Op::Eq, me.sub.as_str())))
        .unwrap();
    assert_eq!(adults[0]["educator"], 1);
    assert_eq!(adults[0]["guardian"], 0);
    let class = &schools(&acting.db(&db), &me.sub, "GET", "").schools[0].classes[0];
    let open = format!(r#"{{"action":"class_progress","class":"{}"}}"#, class.id);
    let progress = schools(&acting.db(&db), &me.sub, "POST", &open).progress;
    assert_eq!(class.learners.len(), 3);
    assert_eq!(progress.unwrap().learners.len(), 2);
    // Schools are on for the persona alone, not for the tester.
    assert!(run(crate::flags::schools_on(Some(&flags), ADMIN, NOW)));
    let _ = run(flags.stop_persona(ADMIN, NOW));
    assert!(!run(crate::flags::schools_on(Some(&flags), ADMIN, NOW)));
    let answer = run(crate::programs::handle(
        &acting.db(&db),
        crate::programs::Request {
            sub: &me.sub,
            verified: true,
            method: "GET",
            body: "",
            now: NOW,
            random: &RANDOM,
        },
    ));
    assert_eq!(answer.status, 200, "{}", answer.body);
    let make = r#"{"action":"make","name":"Week one","practice":"letters","technique":"assisted"}"#;
    let program = run(crate::programs::handle(
        &acting.db(&db),
        crate::programs::Request {
            sub: &me.sub,
            verified: true,
            method: "POST",
            body: make,
            now: NOW,
            random: &RANDOM,
        },
    ));
    // Whatever the program route answers, a program a persona makes is a
    // sample row and the real side never sees it.
    if program.status == 200 {
        assert_eq!(
            db.query_i64("SELECT COUNT(*) FROM blue_eel_programs WHERE sample = 0"),
            0
        );
    }
}

#[test]
fn a_persona_never_gives_consent_or_shares() {
    let flags = flags();
    let db = Sqlite::with_personas();
    start(&with_expert(), &flags, &db, ADMIN, GUARDIAN);
    let acting = acting_as(&flags, ADMIN);
    for (route, body) in [
        (Route::Grants, r#"{"action":"share"}"#),
        (Route::Grants, "anything"),
        (
            Route::Guardian,
            r#"{"action":"confirm_adult","role":"guardian","birth_year":1980,"notice":1}"#,
        ),
        (Route::Guardian, r#"{"action":"delete_account"}"#),
    ] {
        assert_eq!(
            refusal(&acting, route, "POST", body),
            Some(NOT_AS_PERSONA),
            "{body}"
        );
    }
    assert_eq!(refusal(&acting, Route::Grants, "GET", ""), None);
    assert_eq!(
        refusal(
            &acting,
            Route::Guardian,
            "POST",
            r#"{"action":"add_learner"}"#
        ),
        None
    );
    // Without a persona nothing is refused here.
    let real = Acting::real(user(ADMIN));
    assert_eq!(refusal(&real, Route::Grants, "POST", "{}"), None);
}

#[test]
fn me_names_the_persona_and_the_switcher() {
    let flags = flags();
    let db = Sqlite::with_personas();
    start(&with_expert(), &flags, &db, ADMIN, GUARDIAN);
    let acting = acting_as(&flags, ADMIN);
    let answer = route::me(
        ApiResponse::json(200, &serde_json::json!({"sub": "x"})),
        &acting,
        true,
    );
    let body: serde_json::Value = serde_json::from_str(&answer.body).unwrap();
    assert_eq!(body["persona"]["key"], GUARDIAN);
    assert_eq!(body["persona"]["name"], "Guardian");
    assert_eq!(body["personas"], true);
    let plain = route::me(
        ApiResponse::json(200, &serde_json::json!({"sub": "x"})),
        &Acting::real(user(EXPERT)),
        false,
    );
    assert_eq!(plain.body, r#"{"sub":"x"}"#);
    let refused = ApiResponse::error(503, "down");
    assert_eq!(route::me(refused.clone(), &acting, true), refused);
}

#[test]
fn a_real_session_never_sees_a_sample_row_through_the_join_page_or_the_sweep() {
    let db = Sqlite::with_personas();
    let flags = flags();
    start(&with_expert(), &flags, &db, ADMIN, GUARDIAN);
    let me = acting_as(&flags, ADMIN).user();
    let ava = sample::learner_ids(&me.sub)[0].clone();
    // An invite made as the persona opens nothing on the real side.
    let invite = format!(r#"{{"action":"invite_guardian","learner":"{ava}"}}"#);
    let made = guardian(&Scoped::new(&db, true), &me.sub, "POST", &invite);
    assert_eq!(made.status, 200, "{}", made.body);
    let code: serde_json::Value = serde_json::from_str(&made.body).unwrap();
    let code = code["code"]["code"].as_str().unwrap().to_owned();
    let accept = format!(r#"{{"action":"accept_invite","code":"{code}"}}"#);
    with_pat(&db);
    let taken = guardian(&Scoped::new(&db, false), PAT, "POST", &accept);
    assert_ne!(taken.status, 200, "{}", taken.body);
    assert_eq!(
        nicknames(&guardian_page(&Scoped::new(&db, false), PAT)),
        ["Rosa"]
    );
}

/// Everything `tester`'s sample account can leave: the family a persona
/// loads and what each one lets them write, which no route here needs to
/// make one by one.
fn use_every_persona(db: &Sqlite, tester: &str) -> String {
    let sub = sample_sub(tester);
    let sample = Scoped::new(db, true);
    run(sample::load(&sample, &sub, GUARDIAN, NOW)).unwrap();
    let add = r#"{"action":"add_learner","nickname":"Cleo","avatar":"cat"}"#;
    let random = if tester == ADMIN { [3; 32] } else { [4; 32] };
    let added = guardian_with(&sample, &sub, "POST", add, &random);
    assert_eq!(added.status, 200, "{}", added.body);
    // A fresh start drops Cleo's guardian link, and leaves her row.
    run(sample::load(&sample, &sub, EDUCATOR, NOW + 1)).unwrap();
    db.batch(&format!(
        "INSERT INTO blue_eel_programs (program_id, owner_sub, name, practice, technique, made_at, changed_at, sample)
           VALUES ('p-{sub}', '{sub}', 'Vowels', 'a,e', '', 5, 5, 1);
         INSERT INTO blue_eel_schools (school_id, name, made_by, made_at, terms, agreed_at, sample)
           VALUES ('s-{sub}', 'Sample School', '{sub}', 5, 1, 5, 1);
         INSERT INTO blue_eel_school_educators (school_id, educator_sub, since, sample)
           VALUES ('s-{sub}', '{sub}', 5, 1);
         INSERT INTO blue_eel_adult_seen (sub, email, seen_at, warned_at, sample)
           VALUES ('{sub}', 'tester@example.com', 5, 0, 1);
         INSERT INTO blue_eel_expert_asks (sub, asked_at, agreed_at, sample) VALUES ('{sub}', 5, 6, 1);
         INSERT INTO blue_eel_feedback (id, version, aligned, letter, tags, body, author_sub, author_name, at, state, keep_out_of_repo, sample)
           VALUES ('n-{sub}', 'v2', 0, 'a', 'size', 'Too short', '{sub}', 'Tester', 5, 'open', 0, 1);
         INSERT INTO blue_eel_feedback_replies (id, feedback_id, body, author_sub, author_name, at, sample)
           VALUES ('r-{sub}', 'n-{sub}', 'Agreed', '{sub}', 'Tester', 6, 1);
         INSERT INTO blue_eel_tracings (id, version, aligned, expression, technique, label, file, uploaded_by, at, state, sample)
           VALUES ('t-{sub}', 'v2', 0, 'a', 'Tracing', 'right', '{{}}', '{sub}', 5, 'new', 1);
         INSERT INTO blue_eel_tracing_scores (tracing_id, checks, points, curves) VALUES ('t-{sub}', '1', 1, 0);
         INSERT INTO blue_eel_question_answers (id, question_id, choice, body, author_sub, author_name, at, sample)
           VALUES ('a-{sub}', 'q', NULL, 'Curves', '{sub}', 'Tester', 5, 1);
         INSERT INTO blue_eel_question_replies (id, answer_id, body, author_sub, author_name, at, sample)
           VALUES ('q-{sub}', 'a-{sub}', 'Agreed', '{sub}', 'Tester', 6, 1);
         INSERT INTO blue_eel_expert_opened (sub, view, opened_at, since) VALUES ('{sub}', 'feedback', 6, 5);"
    ));
    sub
}

/// Each table but the append-only histories that still names `sub`.
fn left_by(db: &Sqlite, sub: &str) -> Vec<String> {
    db.tables()
        .into_iter()
        .filter(|t| !t.ends_with("_history") && db.dump(t).contains(sub))
        .collect()
}

fn erase_account(db: &Sqlite, sub: &str, now: u64) {
    use auth_sdk_account::product::Handler;
    let record = format!("record-{now}");
    run(crate::closing::Closing::new(db, &record, now).erase(sub)).unwrap();
}

#[test]
fn erasing_an_account_takes_what_it_left_as_a_persona() {
    let db = Sqlite::with_personas();
    with_pat(&db);
    let mine = use_every_persona(&db, ADMIN);
    let others = use_every_persona(&db, EXPERT);
    let others_before = left_by(&db, &others);
    assert_eq!(left_by(&db, &mine), others_before);
    assert_eq!(others_before.len(), 16, "{others_before:?}");

    erase_account(&db, ADMIN, NOW + 60);
    assert_eq!(left_by(&db, &mine), Vec::<String>::new());
    // Another tester's sample rows and a real family stay.
    assert_eq!(left_by(&db, &others), others_before);
    assert_eq!(db.count("blue_eel_tracing_scores"), 1);
    let learners = db.dump("blue_eel_learners");
    assert_eq!(learners.matches("Cleo").count(), 1);
    assert_eq!(learners.matches("Sample Ava").count(), 1);
    assert_eq!(
        nicknames(&guardian_page(&Scoped::new(&db, false), PAT)),
        ["Rosa"]
    );
    // The account service may ask twice.
    erase_account(&db, ADMIN, NOW + 120);
    assert_eq!(left_by(&db, &mine), Vec::<String>::new());
}

/// `sub` presses **Delete only my Blue Eel data**, through the route's own
/// gates and views of the database.
fn delete_blue_eel_data(db: &Sqlite, sub: &str, now: u64) -> ApiResponse {
    let consent = open();
    let call = crate::api::Call {
        route: Route::Guardian,
        method: "POST",
        body: r#"{"action":"delete_account"}"#,
        now,
    };
    let context = crate::guardians::route::Context {
        on: true,
        country: Some("US"),
        random: &RANDOM,
    };
    run(crate::guardians::route::answer_guardian(
        call,
        Ok(user(sub)),
        Some(&consent),
        Some(&Scoped::new(db, false)),
        context,
    ))
}

#[test]
fn deleting_only_blue_eel_data_takes_what_it_left_as_a_persona() {
    let db = Sqlite::with_personas();
    with_pat(&db);
    let mine = use_every_persona(&db, ADMIN);
    let others = use_every_persona(&db, EXPERT);
    let others_before = left_by(&db, &others);
    assert_eq!(left_by(&db, &mine), others_before);

    let deleted = delete_blue_eel_data(&db, ADMIN, NOW + 60);
    assert_eq!(deleted.status, 200, "{}", deleted.body);
    assert_eq!(left_by(&db, &mine), Vec::<String>::new());
    // Another tester's sample rows and a real family stay.
    assert_eq!(left_by(&db, &others), others_before);
    let pats = || nicknames(&guardian_page(&Scoped::new(&db, false), PAT));
    assert_eq!(pats(), ["Rosa"]);

    // They keep their account, so they may start a persona, and delete, again.
    let sample = Scoped::new(&db, true);
    run(sample::load(&sample, &mine, GUARDIAN, NOW + 120)).unwrap();
    let family = guardian_page(&sample, &mine);
    assert_eq!(nicknames(&family), ["Sample Ava", "Sample Ben"]);
    let deleted = delete_blue_eel_data(&db, ADMIN, NOW + 180);
    assert_eq!(deleted.status, 200, "{}", deleted.body);
    assert_eq!(left_by(&db, &mine), Vec::<String>::new());

    // Someone who never used a persona gets no sample history.
    let deleted = delete_blue_eel_data(&db, PAT, NOW + 240);
    assert_eq!(deleted.status, 200, "{}", deleted.body);
    assert_eq!(pats(), Vec::<String>::new());
    assert!(
        !db.dump("blue_eel_learner_history")
            .contains(&sample_sub(PAT))
    );
}

#[test]
fn if_the_sample_rows_cannot_be_deleted_the_real_ones_stay_to_ask_again() {
    let db = Sqlite::with_personas();
    with_pat(&db);
    let mine = use_every_persona(&db, PAT);
    db.batch(
        "CREATE TRIGGER stuck BEFORE DELETE ON blue_eel_learners WHEN OLD.sample = 1
           BEGIN SELECT RAISE(ABORT, 'stuck'); END;",
    );
    let refused = delete_blue_eel_data(&db, PAT, NOW + 60);
    assert_eq!(refused.status, 503, "{}", refused.body);
    assert_eq!(
        nicknames(&guardian_page(&Scoped::new(&db, false), PAT)),
        ["Rosa"]
    );
    db.batch("DROP TRIGGER stuck;");
    assert_eq!(delete_blue_eel_data(&db, PAT, NOW + 120).status, 200);
    assert_eq!(left_by(&db, &mine), Vec::<String>::new());
    assert_eq!(left_by(&db, PAT), Vec::<String>::new());
}

#[test]
fn a_restore_erases_the_sample_rows_again() {
    let db = Sqlite::with_personas();
    let mine = use_every_persona(&db, ADMIN);
    erase_account(&db, ADMIN, NOW + 60);
    let restored = Sqlite::with_personas();
    use_every_persona(&restored, ADMIN);
    for table in ["blue_eel_learner_history", "product_db_deletions"] {
        restored.copy(table, &db);
    }
    restored.batch(include_str!("../../restore/replay-deletes.sql"));
    assert_eq!(left_by(&restored, &mine), Vec::<String>::new());
}

#[test]
fn erasing_an_account_that_never_used_a_persona_leaves_no_sample_history() {
    let db = Sqlite::with_personas();
    with_pat(&db);
    erase_account(&db, PAT, NOW + 60);
    assert!(
        !db.dump("blue_eel_learner_history")
            .contains(&sample_sub(PAT))
    );
}

#[test]
fn only_a_sample_account_is_erased_as_one() {
    let db = Sqlite::with_personas();
    with_pat(&db);
    assert_eq!(
        run(sample::erase(&Scoped::new(&db, true), PAT, NOW)),
        Err(sample::Refused::NotSample)
    );
    assert_eq!(db.count("blue_eel_learners"), 1);
}
