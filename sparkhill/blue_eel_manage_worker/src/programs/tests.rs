//! Programs on `SQLite` (the engine D1 runs), through the same
//! `product_db` statements the Worker sends.

use super::wire::{Program, ProgramsAction, ProgramsPage, Via};
use super::*;
use crate::access::tests::{NOW, run};
use crate::feedback::tests::Sqlite;
use crate::guardians::consent::{Consent, Notice};
use crate::guardians::wire::{DataPage, GuardianPage};
use crate::guardians::{self};

pub(crate) const PAT: &str = "auth0|pat";
pub(crate) const TEA: &str = "auth0|tea";
pub(crate) const SAM: &str = "auth0|sam";
pub(crate) const DAY: u64 = 86_400;

pub(crate) fn guardian_post(db: &Sqlite, sub: &str, body: &str, seed: u8) -> (u16, String) {
    let random = [seed; 32];
    let answer = run(guardians::handle(
        db,
        db,
        &Consent::committed().unwrap(),
        guardians::Request {
            sub,
            verified: true,
            method: "POST",
            body,
            now: NOW,
            country: Some("US"),
            random: &random,
        },
    ));
    (answer.status, answer.body)
}

pub(crate) fn confirm(db: &Sqlite, sub: &str, role: &str) {
    let body = format!(
        r#"{{"action":"confirm_adult","role":"{role}","birth_year":1980,"notice":{}}}"#,
        Notice::committed().unwrap().version
    );
    assert_eq!(guardian_post(db, sub, &body, 1).0, 200);
}

/// `sub` as a guardian with a learner named `name`; the learner's ID.
pub(crate) fn learner(db: &Sqlite, sub: &str, name: &str, seed: u8) -> String {
    if !db.dump("blue_eel_adults").contains(sub) {
        confirm(db, sub, "guardian");
    }
    let body = format!(r#"{{"action":"add_learner","nickname":"{name}","avatar":"otter"}}"#);
    let (status, body) = guardian_post(db, sub, &body, seed);
    assert_eq!(status, 200, "{body}");
    let page: GuardianPage = serde_json::from_str(&body).unwrap();
    page.learners
        .iter()
        .find(|l| l.nickname == name)
        .unwrap()
        .id
        .clone()
}

fn send(
    db: &Sqlite,
    sub: &str,
    action: Option<&ProgramsAction>,
    now: u64,
    seed: u8,
) -> (u16, String) {
    let body = action.map(|a| serde_json::to_string(a).unwrap());
    let random = [seed; 32];
    let answer = run(handle(
        db,
        Request {
            sub,
            verified: true,
            method: if body.is_some() { "POST" } else { "GET" },
            body: body.as_deref().unwrap_or(""),
            now,
            random: &random,
        },
    ));
    (answer.status, answer.body)
}

fn post(db: &Sqlite, sub: &str, action: &ProgramsAction) -> (u16, String) {
    send(db, sub, Some(action), NOW, 5)
}

fn page(db: &Sqlite, sub: &str, now: u64) -> ProgramsPage {
    let (status, body) = send(db, sub, None, now, 5);
    assert_eq!(status, 200, "{body}");
    serde_json::from_str(&body).unwrap()
}

fn make(name: &str, practice: &[&str], technique: &str) -> ProgramsAction {
    ProgramsAction::Make {
        name: name.into(),
        practice: practice.iter().map(|w| (*w).to_owned()).collect(),
        technique: technique.into(),
        learner: None,
    }
}

/// `sub` makes a program; its ID.
fn made(db: &Sqlite, sub: &str, name: &str, seed: u8) -> Program {
    let (status, body) = send(
        db,
        sub,
        Some(&make(name, &["b", "d", "bed"], "Freeform")),
        NOW,
        seed,
    );
    assert_eq!(status, 200, "{body}");
    let page: ProgramsPage = serde_json::from_str(&body).unwrap();
    page.programs.into_iter().find(|p| p.name == name).unwrap()
}

fn assign(learner: &str, program: Option<&str>) -> ProgramsAction {
    ProgramsAction::Assign {
        learner: learner.into(),
        program: program.map(str::to_owned),
    }
}

/// A live educator grant on `learner` for `TEA` with `scopes`, as a
/// guardian's approval and the signed form leave it, until `expires`.
fn grant(db: &Sqlite, learner: &str, scopes: &str, expires: u64) {
    grant_to(db, TEA, learner, scopes, expires);
}

pub(crate) fn grant_to(db: &Sqlite, sub: &str, learner: &str, scopes: &str, expires: u64) {
    let id = crate::grants::grant_id(learner, sub);
    db.batch(&format!(
        "INSERT INTO blue_eel_access_grants (grant_id, learner_id, grantee_sub, email, kind, scopes, approved_by, approved_at, expires_at, notice) VALUES ('{id}', '{learner}', '{sub}', '{sub}@example.com', 'educator', '{scopes}', '{PAT}', {NOW}, {expires}, {});",
        Notice::committed().unwrap().version
    ));
}

pub(crate) fn data(db: &Sqlite, sub: &str, learner: &str) -> DataPage {
    let body = format!(r#"{{"action":"data","learner":"{learner}"}}"#);
    let (status, body) = guardian_post(db, sub, &body, 1);
    assert_eq!(status, 200, "{body}");
    serde_json::from_str(&body).unwrap()
}

#[test]
fn an_educator_makes_changes_and_removes_programs_before_any_family() {
    let db = Sqlite::new();
    confirm(&db, TEA, "educator");
    let week = made(&db, TEA, "Week 1", 1);
    assert_eq!(week.practice, ["b", "d", "bed"]);
    assert_eq!(week.technique, "Freeform");
    assert!(week.mine);
    let change = ProgramsAction::Change {
        program: week.id.clone(),
        name: "Week 1 letters".into(),
        practice: vec!["p".into(), "q".into()],
        technique: String::new(),
    };
    let (status, body) = post(&db, TEA, &change);
    assert_eq!(status, 200, "{body}");
    let after = page(&db, TEA, NOW);
    assert_eq!(after.programs[0].name, "Week 1 letters");
    assert_eq!(after.programs[0].practice, ["p", "q"]);
    assert_eq!(after.programs[0].technique, "");
    assert!(after.learners.is_empty(), "no family linked yet");
    // Nobody else sees, changes or removes it.
    assert_eq!(page(&db, TEA, NOW).programs.len(), 1);
    confirm(&db, SAM, "educator");
    assert_eq!(page(&db, SAM, NOW).programs, Vec::<Program>::new());
    let remove = ProgramsAction::Remove {
        program: week.id.clone(),
    };
    assert_eq!(post(&db, SAM, &remove).0, 404);
    assert_eq!(post(&db, SAM, &change).0, 404);
    assert_eq!(post(&db, TEA, &remove).0, 200);
    assert_eq!(page(&db, TEA, NOW).programs, Vec::<Program>::new());
    assert!(db.events().contains(&event::MADE.to_owned()));
    assert!(db.events().contains(&event::REMOVED.to_owned()));
    // The history names the program by ID, never its name.
    assert!(!db.dump("blue_eel_learner_history").contains("Week 1"));
}

#[test]
fn only_a_confirmed_adult_with_a_verified_email_and_plain_fields() {
    let db = Sqlite::new();
    assert_eq!(send(&db, TEA, None, NOW, 1).0, 403);
    confirm(&db, TEA, "educator");
    let random = [1; 32];
    let unverified = run(handle(
        &db,
        Request {
            sub: TEA,
            verified: false,
            method: "GET",
            body: "",
            now: NOW,
            random: &random,
        },
    ));
    assert_eq!(unverified.status, 403);
    for bad in [
        make("", &["a"], ""),
        make("Week 1", &[], ""),
        make("Week 1", &["é"], ""),
        make("Week 1", &["a"], "Scribble"),
    ] {
        assert_eq!(post(&db, TEA, &bad).0, 400, "{bad:?}");
    }
    assert_eq!(
        post(
            &db,
            TEA,
            &ProgramsAction::Remove {
                program: "x".into()
            }
        )
        .0,
        404
    );
    let unknown = r#"{"action":"make","name":"a","practice":["a"],"technique":"","who":"x"}"#;
    let answer = run(handle(
        &db,
        Request {
            sub: TEA,
            verified: true,
            method: "POST",
            body: unknown,
            now: NOW,
            random: &random,
        },
    ));
    assert_eq!(answer.status, 400);
    for i in 0..MAX_PROGRAMS {
        let seed = u8::try_from(i + 10).unwrap();
        made(&db, TEA, &format!("Week {i}"), seed);
    }
    assert_eq!(
        send(&db, TEA, Some(&make("One more", &["a"], "")), NOW, 99).0,
        400
    );
}

#[test]
fn a_guardian_sets_their_own_learners_program_and_takes_it_off() {
    let db = Sqlite::new();
    let robin = learner(&db, PAT, "Robin", 3);
    let home = made(&db, PAT, "At home", 1);
    assert_eq!(post(&db, PAT, &assign(&robin, Some(&home.id))).0, 200);
    let seen = page(&db, PAT, NOW);
    assert_eq!(seen.learners.len(), 1);
    assert_eq!(seen.learners[0].via, Via::Guardian);
    assert_eq!(seen.learners[0].program.as_ref().unwrap().id, home.id);
    let on_data = &data(&db, PAT, &robin).programs[0];
    assert_eq!(
        (on_data.name.as_str(), on_data.set_by.as_str()),
        ("At home", "you")
    );
    assert_eq!(post(&db, PAT, &assign(&robin, None)).0, 200);
    assert!(page(&db, PAT, NOW).learners[0].program.is_none());
    assert!(data(&db, PAT, &robin).programs.is_empty());
    let events = db.events();
    assert!(events.contains(&event::SET.to_owned()));
    assert!(events.contains(&event::CLEARED.to_owned()));
}

#[test]
fn an_educator_sets_a_program_only_while_a_live_grant_with_programs_names_them() {
    let db = Sqlite::new();
    let robin = learner(&db, PAT, "Robin", 3);
    let kit = learner(&db, PAT, "Kit", 4);
    confirm(&db, TEA, "educator");
    let week = made(&db, TEA, "With Tea", 1);
    // No grant: the learner is not theirs, as one that doesn't exist.
    assert_eq!(post(&db, TEA, &assign(&robin, Some(&week.id))).0, 404);
    // A grant without `programs` doesn't let them.
    grant(&db, &kit, "progress", NOW + DAY);
    assert_eq!(post(&db, TEA, &assign(&kit, Some(&week.id))).0, 404);
    grant(&db, &robin, "progress,programs", NOW + DAY);
    let seen = page(&db, TEA, NOW);
    assert_eq!(
        seen.learners.len(),
        1,
        "only the learner shared for programs"
    );
    assert_eq!(seen.learners[0].via, Via::Grant);
    assert_eq!(post(&db, TEA, &assign(&robin, Some(&week.id))).0, 200);
    // The guardian sees it beside their own, and who set it.
    let theirs = page(&db, PAT, NOW);
    let robin_seen = theirs.learners.iter().find(|l| l.id == robin).unwrap();
    assert_eq!(robin_seen.program, None);
    let theirs = &robin_seen.from_educators[0];
    assert_eq!(theirs.program.name, "With Tea");
    assert!(!theirs.program.mine);
    assert_eq!((theirs.label.as_deref(), theirs.email.as_str()), (None, ""));
    assert_eq!(data(&db, PAT, &robin).programs[0].set_by, "an educator");
    // The guardian can't assign the educator's program, only their own.
    assert_eq!(post(&db, PAT, &assign(&kit, Some(&week.id))).0, 404);
    // Once the grant ends, the educator can't change it and doesn't see Robin.
    let later = NOW + 2 * DAY;
    assert_eq!(page(&db, TEA, later).learners, Vec::new());
    let (status, _) = send(&db, TEA, Some(&assign(&robin, None)), later, 5);
    assert_eq!(status, 404);
    // Removing the program takes it off Robin.
    assert_eq!(
        post(&db, TEA, &ProgramsAction::Remove { program: week.id }).0,
        200
    );
    assert!(data(&db, PAT, &robin).programs.is_empty());
}

/// A student can have many educators, each with a program of their own for
/// them (Jim, 2026-12-30).
#[test]
fn each_educators_program_for_a_learner_is_their_own() {
    let db = Sqlite::new();
    let robin = learner(&db, PAT, "Robin", 3);
    let home = made(&db, PAT, "At home", 1);
    assert_eq!(post(&db, PAT, &assign(&robin, Some(&home.id))).0, 200);
    for (sub, name, seed) in [(TEA, "With Tea", 2), (SAM, "With Sam", 3)] {
        confirm(&db, sub, "educator");
        grant_to(&db, sub, &robin, "programs", NOW + DAY);
        // Made and set in one step.
        let one_step = ProgramsAction::Make {
            name: name.into(),
            practice: vec!["b".into()],
            technique: String::new(),
            learner: Some(robin.clone()),
        };
        assert_eq!(send(&db, sub, Some(&one_step), NOW, seed).0, 200);
    }
    let names = |sub: &str| {
        let seen = page(&db, sub, NOW).learners.remove(0);
        let others = seen.from_educators.iter().map(|o| o.program.name.clone());
        let mut others: Vec<String> = others.collect();
        others.sort();
        (seen.program.map(|p| p.name).unwrap_or_default(), others)
    };
    // Each sees their own alone; the guardian sees every one.
    assert_eq!(names(TEA), ("With Tea".to_owned(), Vec::new()));
    assert_eq!(names(SAM), ("With Sam".to_owned(), Vec::new()));
    let all = vec!["With Sam".to_owned(), "With Tea".to_owned()];
    assert_eq!(names(PAT), ("At home".to_owned(), all));
    assert_eq!(data(&db, PAT, &robin).programs.len(), 3);
    // Taking one off, or ending its share, leaves the others.
    assert_eq!(post(&db, TEA, &assign(&robin, None)).0, 200);
    assert_eq!(names(TEA).0, "");
    assert_eq!(names(SAM).0, "With Sam");
    assert_eq!(names(PAT).0, "At home");
    assert_eq!(post(&db, PAT, &assign(&robin, None)).0, 200);
    assert_eq!(names(SAM).0, "With Sam");
    let access = crate::access::tests::with_expert();
    let end = format!(
        r#"{{"action":"revoke","grant":"{}"}}"#,
        crate::grants::grant_id(&robin, SAM)
    );
    let ended = run(crate::grants::handle(
        &access,
        &db,
        &crate::lookup::tests::Accounts::default(),
        &Consent::committed().unwrap(),
        crate::grants::Request {
            sub: PAT,
            email: Some("pat@example.com"),
            method: "POST",
            body: &end,
            now: NOW,
            random: &[9; 32],
        },
    ));
    assert_eq!(ended.status, 200, "{}", ended.body);
    assert_eq!(db.count("blue_eel_grant_programs"), 0);
    assert_eq!(
        page(&db, SAM, NOW).programs.len(),
        1,
        "Sam keeps the program"
    );
}

#[test]
fn a_paused_learners_program_does_not_change() {
    let db = Sqlite::new();
    let robin = learner(&db, PAT, "Robin", 3);
    let home = made(&db, PAT, "At home", 1);
    let pause = format!(r#"{{"action":"pause","learner":"{robin}"}}"#);
    assert_eq!(guardian_post(&db, PAT, &pause, 1).0, 200);
    assert_eq!(post(&db, PAT, &assign(&robin, Some(&home.id))).0, 409);
}

#[test]
fn deleting_a_learner_or_an_account_takes_programs_with_it() {
    let db = Sqlite::new();
    let robin = learner(&db, PAT, "Robin", 3);
    let kit = learner(&db, PAT, "Kit", 4);
    let home = made(&db, PAT, "At home", 1);
    confirm(&db, TEA, "educator");
    let week = made(&db, TEA, "With Tea", 2);
    grant(&db, &kit, "programs", NOW + DAY);
    assert_eq!(post(&db, PAT, &assign(&robin, Some(&home.id))).0, 200);
    assert_eq!(post(&db, TEA, &assign(&kit, Some(&week.id))).0, 200);
    let delete = format!(r#"{{"action":"delete_learner","learner":"{robin}"}}"#);
    assert_eq!(guardian_post(&db, PAT, &delete, 1).0, 200);
    assert_eq!(db.count("blue_eel_learner_programs"), 0);
    assert_eq!(db.count("blue_eel_grant_programs"), 1);
    // The educator deletes their account: their program leaves Kit.
    assert_eq!(
        guardian_post(&db, TEA, r#"{"action":"delete_account"}"#, 1).0,
        200
    );
    assert_eq!(db.count("blue_eel_grant_programs"), 0);
    assert!(!db.dump("blue_eel_programs").contains(TEA));
    assert!(db.dump("blue_eel_programs").contains(PAT));
}

#[test]
fn a_restore_replays_removed_programs_cleared_learners_and_deleted_accounts() {
    let db = Sqlite::new();
    let robin = learner(&db, PAT, "Robin", 3);
    let kit = learner(&db, PAT, "Kit", 4);
    let home = made(&db, PAT, "At home", 1);
    let gone = made(&db, PAT, "Gone", 2);
    assert_eq!(post(&db, PAT, &assign(&robin, Some(&home.id))).0, 200);
    assert_eq!(
        send(&db, PAT, Some(&assign(&robin, None)), NOW + 1, 5).0,
        200
    );
    assert_eq!(
        post(
            &db,
            PAT,
            &ProgramsAction::Remove {
                program: gone.id.clone()
            }
        )
        .0,
        200
    );
    confirm(&db, TEA, "educator");
    let week = made(&db, TEA, "With Tea", 3);
    assert_eq!(
        guardian_post(&db, TEA, r#"{"action":"delete_account"}"#, 1).0,
        200
    );
    // The restore brings back the rows from before.
    db.batch(&format!(
        "INSERT INTO blue_eel_learner_programs VALUES ('{robin}', '{}', '{PAT}', {NOW});
         INSERT INTO blue_eel_grant_programs VALUES ('g-kit', '{kit}', '{TEA}', '{PAT}', '{}', {NOW}, 0);
         INSERT INTO blue_eel_programs (program_id, owner_sub, name, practice, technique, made_at, changed_at) VALUES ('{}', '{PAT}', 'Gone', 'a', '', {NOW}, {NOW});
         INSERT INTO blue_eel_programs (program_id, owner_sub, name, practice, technique, made_at, changed_at) VALUES ('{}', '{TEA}', 'With Tea', 'a', '', {NOW}, {NOW});",
        home.id, week.id, gone.id, week.id
    ));
    db.batch(include_str!("../../restore/replay-deletes.sql"));
    assert_eq!(db.count("blue_eel_learner_programs"), 0);
    assert_eq!(db.count("blue_eel_grant_programs"), 0);
    assert_eq!(db.count("blue_eel_programs"), 1, "only At home stays");
    // Set again after the clear, a program stays through a replay.
    assert_eq!(
        send(&db, PAT, Some(&assign(&kit, Some(&home.id))), NOW + 5, 5).0,
        200
    );
    db.batch(include_str!("../../restore/replay-deletes.sql"));
    assert_eq!(db.count("blue_eel_learner_programs"), 1);
}

#[test]
fn the_programs_wire_file_is_what_the_worker_reads_and_writes() {
    #[derive(serde::Deserialize)]
    struct Wire {
        actions: Vec<ProgramsAction>,
        page: ProgramsPage,
    }
    let wire: Wire = serde_json::from_str(include_str!("../../tests/programs-wire.json")).unwrap();
    assert_eq!(wire.actions.len(), 5);
    assert_eq!(wire.page.learners[1].via, Via::Grant);
    assert!(wire.page.learners[0].program.as_ref().unwrap().mine);
    assert!(!wire.page.learners[0].from_educators[0].program.mine);
}
