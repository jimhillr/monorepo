//! Programs on `SQLite` (the engine D1 runs), through the same
//! `product_db` statements the Worker sends.

use super::wire::{Program, ProgramsAction, ProgramsPage, Via};
use super::*;
use crate::access::tests::{NOW, run};
use crate::feedback::tests::Sqlite;
use crate::guardians::consent::{Consent, Notice};
use crate::guardians::wire::{DataPage, GuardianPage};
use crate::guardians::{self};

const PAT: &str = "auth0|pat";
const TEA: &str = "auth0|tea";
const SAM: &str = "auth0|sam";
const DAY: u64 = 86_400;

fn guardian_post(db: &Sqlite, sub: &str, body: &str, seed: u8) -> (u16, String) {
    let random = [seed; 32];
    let answer = run(guardians::handle(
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

fn confirm(db: &Sqlite, sub: &str, role: &str) {
    let body = format!(
        r#"{{"action":"confirm_adult","role":"{role}","birth_year":1980,"notice":{}}}"#,
        Notice::committed().unwrap().version
    );
    assert_eq!(guardian_post(db, sub, &body, 1).0, 200);
}

/// `sub` as a guardian with a learner named `name`; the learner's ID.
fn learner(db: &Sqlite, sub: &str, name: &str, seed: u8) -> String {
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
    db.batch(&format!(
        "INSERT INTO blue_eel_access_grants VALUES ('g-{learner}', '{learner}', '{TEA}', 'tea@example.com', 'educator', '{scopes}', '{PAT}', {NOW}, {expires}, {});",
        Notice::committed().unwrap().version
    ));
}

fn data(db: &Sqlite, sub: &str, learner: &str) -> DataPage {
    let body = format!(r#"{{"action":"data","learner":"{learner}"}}"#);
    let (status, body) = guardian_post(db, sub, &body, 1);
    assert_eq!(status, 200, "{body}");
    serde_json::from_str(&body).unwrap()
}

#[test]
fn the_committed_migration_is_the_tables() {
    assert_eq!(
        include_str!("../../migrations/0012_blue_eel_programs.sql"),
        tables::migration().unwrap(),
        "regenerate migrations/0012_blue_eel_programs.sql from programs::tables::migration()"
    );
    let db = Sqlite::new();
    for table in tables::ALL {
        let named: Vec<&str> = table.columns.iter().map(|c| c.name).collect();
        assert_eq!(db.columns(table.name), named, "{}", table.name);
    }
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
    let unknown = r#"{"action":"make","name":"a","practice":["a"],"technique":"","learner":"x"}"#;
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
    let on_data = data(&db, PAT, &robin).program.unwrap();
    assert_eq!(
        (on_data.name.as_str(), on_data.set_by.as_str()),
        ("At home", "you")
    );
    assert_eq!(post(&db, PAT, &assign(&robin, None)).0, 200);
    assert!(page(&db, PAT, NOW).learners[0].program.is_none());
    assert!(data(&db, PAT, &robin).program.is_none());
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
    let class = made(&db, TEA, "Class 2", 1);
    // No grant: the learner is not theirs, as one that doesn't exist.
    assert_eq!(post(&db, TEA, &assign(&robin, Some(&class.id))).0, 404);
    // A grant without `programs` doesn't let them.
    grant(&db, &kit, "progress", NOW + DAY);
    assert_eq!(post(&db, TEA, &assign(&kit, Some(&class.id))).0, 404);
    grant(&db, &robin, "progress,programs", NOW + DAY);
    let seen = page(&db, TEA, NOW);
    assert_eq!(
        seen.learners.len(),
        1,
        "only the learner shared for programs"
    );
    assert_eq!(seen.learners[0].via, Via::Grant);
    assert_eq!(post(&db, TEA, &assign(&robin, Some(&class.id))).0, 200);
    // The guardian sees it, not as theirs, and can take it off.
    let theirs = page(&db, PAT, NOW);
    let robin_seen = theirs.learners.iter().find(|l| l.id == robin).unwrap();
    let program = robin_seen.program.as_ref().unwrap();
    assert_eq!(program.name, "Class 2");
    assert!(!program.mine);
    assert_eq!(
        data(&db, PAT, &robin).program.unwrap().set_by,
        "an educator"
    );
    // The guardian can't assign the educator's program, only their own.
    assert_eq!(post(&db, PAT, &assign(&kit, Some(&class.id))).0, 404);
    // Once the grant ends, the educator can't change it and doesn't see Robin.
    let later = NOW + 2 * DAY;
    assert_eq!(page(&db, TEA, later).learners, Vec::new());
    let (status, _) = send(&db, TEA, Some(&assign(&robin, None)), later, 5);
    assert_eq!(status, 404);
    // Removing the program takes it off Robin.
    assert_eq!(
        post(&db, TEA, &ProgramsAction::Remove { program: class.id }).0,
        200
    );
    assert!(data(&db, PAT, &robin).program.is_none());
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
    let class = made(&db, TEA, "Class 2", 2);
    grant(&db, &kit, "programs", NOW + DAY);
    assert_eq!(post(&db, PAT, &assign(&robin, Some(&home.id))).0, 200);
    assert_eq!(post(&db, TEA, &assign(&kit, Some(&class.id))).0, 200);
    let delete = format!(r#"{{"action":"delete_learner","learner":"{robin}"}}"#);
    assert_eq!(guardian_post(&db, PAT, &delete, 1).0, 200);
    assert_eq!(db.count("blue_eel_learner_programs"), 1);
    // The educator deletes their account: their program leaves Kit.
    assert_eq!(
        guardian_post(&db, TEA, r#"{"action":"delete_account"}"#, 1).0,
        200
    );
    assert_eq!(db.count("blue_eel_learner_programs"), 0);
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
    let class = made(&db, TEA, "Class 2", 3);
    assert_eq!(
        guardian_post(&db, TEA, r#"{"action":"delete_account"}"#, 1).0,
        200
    );
    // The restore brings back the rows from before.
    db.batch(&format!(
        "INSERT INTO blue_eel_learner_programs VALUES ('{robin}', '{}', '{PAT}', {NOW});
         INSERT INTO blue_eel_learner_programs VALUES ('{kit}', '{}', '{TEA}', {NOW});
         INSERT INTO blue_eel_programs VALUES ('{}', '{PAT}', 'Gone', 'a', '', {NOW}, {NOW});
         INSERT INTO blue_eel_programs VALUES ('{}', '{TEA}', 'Class 2', 'a', '', {NOW}, {NOW});",
        home.id, class.id, gone.id, class.id
    ));
    db.batch(include_str!("../../restore/replay-deletes.sql"));
    assert_eq!(db.count("blue_eel_learner_programs"), 0);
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
    assert_eq!(wire.actions.len(), 4);
    assert_eq!(wire.page.learners[1].via, Via::Grant);
    assert!(wire.page.learners[0].program.as_ref().unwrap().mine);
}
