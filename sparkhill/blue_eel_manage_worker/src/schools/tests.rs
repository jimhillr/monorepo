//! Schools on `SQLite` (the engine D1 runs), through the same
//! `product_db` statements the Worker sends.

use super::wire::{ClaimCode, SchoolsAction, SchoolsPage};
use super::*;
use crate::access::tests::{NOW, run};
use crate::feedback::tests::Sqlite;
use crate::guardians::consent::{Consent, Notice as LearnerNotice};
use crate::guardians::wire::{GuardianPage, Invitation, InvitationKind};
use crate::guardians::{self};
use crate::programs::wire::{ProgramsAction, ProgramsPage, Via};
use crate::sessions::wire::SessionAction;

pub(super) const TEA: &str = "auth0|tea";
pub(super) const OTHER: &str = "auth0|other-teacher";
pub(super) const PAT: &str = "auth0|pat";
const DAY: u64 = 86_400;

pub(super) fn guardian_post(db: &Sqlite, sub: &str, body: &str, seed: u8) -> (u16, String) {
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

pub(super) fn confirm(db: &Sqlite, sub: &str, role: &str) {
    let body = format!(
        r#"{{"action":"confirm_adult","role":"{role}","birth_year":1980,"notice":{}}}"#,
        LearnerNotice::committed().unwrap().version
    );
    assert_eq!(guardian_post(db, sub, &body, 1).0, 200);
}

pub(super) fn send(
    db: &Sqlite,
    sub: &str,
    action: Option<&SchoolsAction>,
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

pub(super) fn post(db: &Sqlite, sub: &str, action: &SchoolsAction, seed: u8) -> SchoolsPage {
    let (status, body) = send(db, sub, Some(action), NOW, seed);
    assert_eq!(status, 200, "{body}");
    serde_json::from_str(&body).unwrap()
}

pub(super) fn version() -> u32 {
    super::Notice::committed().unwrap().version
}

/// Tea, a teacher, with a school, a class of 2026-27 and Robin in it: the school's, class's and Robin's IDs.
pub(super) fn a_class(db: &Sqlite) -> (String, String, String) {
    confirm(db, TEA, "educator");
    let page = post(
        db,
        TEA,
        &SchoolsAction::AddSchool {
            name: "Hill School".into(),
            notice: version(),
        },
        2,
    );
    let school = page.schools[0].id.clone();
    let page = post(
        db,
        TEA,
        &SchoolsAction::AddClass {
            school: school.clone(),
            name: "Room 4".into(),
            year: "2026-27".into(),
        },
        3,
    );
    let class = page.schools[0].classes[0].id.clone();
    let page = post(
        db,
        TEA,
        &SchoolsAction::AddLearner {
            class: class.clone(),
            nickname: "Robin".into(),
            avatar: "otter".into(),
        },
        4,
    );
    let robin = page.schools[0].classes[0].learners[0].id.clone();
    (school, class, robin)
}

pub(super) fn claim_code(db: &Sqlite, robin: &str) -> ClaimCode {
    post(
        db,
        TEA,
        &SchoolsAction::ClaimCode {
            learner: robin.to_owned(),
        },
        6,
    )
    .code
    .unwrap()
}

/// Pat, a guardian, claims Robin with `code`.
pub(super) fn claim(db: &Sqlite, code: &str) -> GuardianPage {
    confirm(db, PAT, "guardian");
    let (status, body) = guardian_post(
        db,
        PAT,
        &format!(r#"{{"action":"accept_invite","code":"{code}"}}"#),
        7,
    );
    assert_eq!(status, 200, "{body}");
    serde_json::from_str(&body).unwrap()
}

#[test]
fn the_committed_migration_is_the_practice_tables() {
    assert_eq!(
        include_str!("../../migrations/0022_blue_eel_class_practice.sql"),
        tables::practice_migration().unwrap(),
        "regenerate migrations/0022_blue_eel_class_practice.sql from schools::tables::practice_migration()"
    );
}

#[test]
fn the_school_notice_says_what_is_shared_and_what_never_is() {
    let notice = super::Notice::committed().unwrap();
    assert!(notice.version >= 1);
    assert!(notice.terms.iter().any(|t| t.contains("authorized")));
    let home = &notice.home;
    assert!(!home.title.is_empty() && !home.shares.is_empty() && !home.who_sees.is_empty());
    // Nothing deletes a class by itself, so the list says who does and
    // promises no day.
    for told in ["deletes the school year", "no set day", "unless you claim"] {
        assert!(home.kept.contains(told), "{told}: {}", home.kept);
    }
    assert!(home.never.iter().any(|n| n.contains("drawings")));
    // A family reads that the class's progress is kept before any is
    // (decision 0002 item 11): the terms are agreed at this version.
    assert!(
        home.shares
            .iter()
            .any(|s| s.contains("tries") && s.contains("passed"))
    );
}

#[test]
fn a_teacher_adds_a_school_a_class_and_a_learner() {
    let db = Sqlite::new();
    let (school, class, robin) = a_class(&db);
    let (status, body) = send(&db, TEA, None, NOW, 1);
    assert_eq!(status, 200, "{body}");
    let page: SchoolsPage = serde_json::from_str(&body).unwrap();
    assert_eq!(page.notice, version());
    assert!(!page.terms.is_empty() && !page.home.shares.is_empty());
    let found = &page.schools[0];
    assert_eq!(
        (found.id.as_str(), found.name.as_str()),
        (school.as_str(), "Hill School")
    );
    let room = &found.classes[0];
    assert_eq!(room.id, class);
    assert_eq!(room.year, "2026-27");
    assert_eq!(room.learners[0].id, robin);
    assert!(!room.learners[0].claimed);
    // A school learner has no guardian, and the history holds IDs only.
    assert_eq!(db.count("blue_eel_guardians"), 0);
    let history = db.dump("blue_eel_learner_history");
    for name in ["Hill School", "Room 4", "Robin"] {
        assert!(!history.contains(name), "{name}: {history}");
    }
    assert!(history.contains(event::SCHOOL_ADDED) && history.contains(event::LEARNER_ADDED));
}

#[test]
fn only_a_confirmed_teacher_with_a_verified_email_gets_in() {
    let db = Sqlite::new();
    // Not yet answered the adult question.
    assert_eq!(send(&db, TEA, None, NOW, 1).0, 403);
    confirm(&db, PAT, "guardian");
    let (status, body) = send(&db, PAT, None, NOW, 1);
    assert_eq!(status, 403);
    assert!(body.contains("teacher"), "{body}");
    confirm(&db, TEA, "educator");
    let unverified = run(handle(
        &db,
        Request {
            sub: TEA,
            verified: false,
            method: "GET",
            body: "",
            now: NOW,
            random: &[1; 32],
        },
    ));
    assert_eq!(unverified.status, 403);
    assert_eq!(send(&db, TEA, None, NOW, 1).0, 200);
}

#[test]
fn the_notice_must_be_the_one_shown_and_names_and_years_are_checked() {
    let db = Sqlite::new();
    confirm(&db, TEA, "educator");
    let stale = SchoolsAction::AddSchool {
        name: "Hill School".into(),
        notice: version() + 1,
    };
    assert_eq!(send(&db, TEA, Some(&stale), NOW, 2).0, 409);
    let bad_name = SchoolsAction::AddSchool {
        name: "<b>".into(),
        notice: version(),
    };
    assert_eq!(send(&db, TEA, Some(&bad_name), NOW, 2).0, 400);
    let page = post(
        &db,
        TEA,
        &SchoolsAction::AddSchool {
            name: "Hill School".into(),
            notice: version(),
        },
        2,
    );
    let school = page.schools[0].id.clone();
    for year in ["", "  ", "<b>", "a school year that is too long"] {
        let class = SchoolsAction::AddClass {
            school: school.clone(),
            name: "Room 4".into(),
            year: year.into(),
        };
        assert_eq!(send(&db, TEA, Some(&class), NOW, 3).0, 400, "{year}");
    }
    assert_eq!(db.count("blue_eel_classes"), 0);
}

#[test]
fn another_teacher_sees_and_changes_nothing() {
    let db = Sqlite::new();
    let (school, class, robin) = a_class(&db);
    confirm(&db, OTHER, "educator");
    let (_, body) = send(&db, OTHER, None, NOW, 1);
    let page: SchoolsPage = serde_json::from_str(&body).unwrap();
    assert_eq!(page.schools.len(), 0);
    for action in [
        SchoolsAction::AddClass {
            school: school.clone(),
            name: "Room 5".into(),
            year: "2026-27".into(),
        },
        SchoolsAction::AddLearner {
            class: class.clone(),
            nickname: "Sam".into(),
            avatar: "fox".into(),
        },
        SchoolsAction::ClaimCode {
            learner: robin.clone(),
        },
        SchoolsAction::RemoveLearner {
            learner: robin.clone(),
        },
        SchoolsAction::DeleteClass {
            class: class.clone(),
        },
        SchoolsAction::EndSchool { school },
    ] {
        let (status, body) = send(&db, OTHER, Some(&action), NOW, 8);
        assert_eq!(status, 404, "{action:?}: {body}");
    }
    assert_eq!(db.count("blue_eel_school_learners"), 1);
    // Nor may they set Robin's program.
    let made = run(crate::programs::handle(
        &db,
        crate::programs::Request {
            sub: OTHER,
            verified: true,
            method: "POST",
            body: &serde_json::to_string(&ProgramsAction::Assign {
                learner: robin,
                program: None,
            })
            .unwrap(),
            now: NOW,
            random: &[9; 32],
        },
    ));
    assert_eq!(made.status, 404, "{}", made.body);
}

fn programs(db: &Sqlite, sub: &str, action: Option<&ProgramsAction>) -> ProgramsPage {
    let body = action.map(|a| serde_json::to_string(a).unwrap());
    let answer = run(crate::programs::handle(
        db,
        crate::programs::Request {
            sub,
            verified: true,
            method: if body.is_some() { "POST" } else { "GET" },
            body: body.as_deref().unwrap_or(""),
            now: NOW,
            random: &[9; 32],
        },
    ));
    assert_eq!(answer.status, 200, "{}", answer.body);
    serde_json::from_str(&answer.body).unwrap()
}

#[test]
fn the_teacher_sets_a_class_learners_program() {
    let db = Sqlite::new();
    let (_, _, robin) = a_class(&db);
    let page = programs(
        &db,
        TEA,
        Some(&ProgramsAction::Make {
            name: "Week 1".into(),
            practice: vec!["a".into(), "b".into()],
            technique: "Tracing".into(),
        }),
    );
    let week = page.programs[0].id.clone();
    assert_eq!(page.learners[0].id, robin);
    assert_eq!(page.learners[0].via, Via::School);
    let page = programs(
        &db,
        TEA,
        Some(&ProgramsAction::Assign {
            learner: robin,
            program: Some(week.clone()),
        }),
    );
    assert_eq!(page.learners[0].program.as_ref().unwrap().id, week);
}

#[test]
fn a_guardian_claims_a_school_learner_with_a_code() {
    let db = Sqlite::new();
    let (_, _, robin) = a_class(&db);
    let code = claim_code(&db, &robin);
    assert_eq!(code.learner, robin);
    assert_eq!(code.expires_at, NOW + wire::CLAIM_SECONDS);
    // Only the code's SHA-256 is kept.
    assert!(!db.dump("blue_eel_learner_codes").contains(&code.code));
    // /join says what it is and nothing more.
    let preview = run(guardians::join::preview(
        Some(&db),
        &format!(r#"{{"code":"{}"}}"#, code.code),
        NOW,
        true,
    ));
    assert_eq!(preview.status, 200, "{}", preview.body);
    let invitation: Invitation = serde_json::from_str(&preview.body).unwrap();
    assert_eq!(invitation.kind, InvitationKind::SchoolLearner);
    assert!(!preview.body.contains("Robin"));
    let page = claim(&db, &code.code);
    assert_eq!(page.learners.len(), 1);
    assert_eq!(page.learners[0].id, robin);
    // The code is used up, and the class shows Robin as claimed.
    assert_eq!(db.count("blue_eel_learner_codes"), 0);
    let (_, body) = send(&db, TEA, None, NOW, 1);
    let school: SchoolsPage = serde_json::from_str(&body).unwrap();
    assert!(school.schools[0].classes[0].learners[0].claimed);
    assert!(db.dump("blue_eel_learner_history").contains(event::CLAIMED));
}

#[test]
fn removing_a_learner_deletes_them_unless_a_guardian_claimed_them() {
    let db = Sqlite::new();
    let (_, class, robin) = a_class(&db);
    let page = post(
        &db,
        TEA,
        &SchoolsAction::AddLearner {
            class,
            nickname: "Sam".into(),
            avatar: "fox".into(),
        },
        5,
    );
    let sam = page.schools[0].classes[0]
        .learners
        .iter()
        .find(|l| l.nickname == "Sam")
        .unwrap()
        .id
        .clone();
    let code = claim_code(&db, &robin);
    claim(&db, &code.code);
    for learner in [&robin, &sam] {
        post(
            &db,
            TEA,
            &SchoolsAction::RemoveLearner {
                learner: learner.clone(),
            },
            9,
        );
    }
    let learners = db.dump("blue_eel_learners");
    assert!(
        learners.contains(&robin) && !learners.contains(&sam),
        "{learners}"
    );
    assert_eq!(db.count("blue_eel_school_learners"), 0);
    // Robin stays with Pat, with every right.
    let (_, body) = guardian_post(
        &db,
        PAT,
        &format!(r#"{{"action":"data","learner":"{robin}"}}"#),
        1,
    );
    assert!(body.contains("Robin"), "{body}");
}

#[test]
fn deleting_a_class_deletes_its_unclaimed_learners_and_no_other_class() {
    let db = Sqlite::new();
    let (school, class, robin) = a_class(&db);
    let add = |class: &str, nickname: &str, seed| {
        let action = SchoolsAction::AddLearner {
            class: class.into(),
            nickname: nickname.into(),
            avatar: "fox".into(),
        };
        post(&db, TEA, &action, seed)
    };
    add(&class, "Sam", 5);
    let next = SchoolsAction::AddClass {
        school,
        name: "Room 5".into(),
        year: "2027-28".into(),
    };
    let page = post(&db, TEA, &next, 10);
    let next = page.schools[0].classes.iter().find(|c| c.id != class);
    let next = next.unwrap().id.clone();
    add(&next, "Kit", 11);
    let codes = |class: &str, seed| {
        let class = class.to_owned();
        post(
            &db,
            TEA,
            &SchoolsAction::PictureCodes { class, on: true },
            seed,
        );
    };
    codes(&class, 12);
    codes(&next, 13);
    let code = claim_code(&db, &robin);
    claim(&db, &code.code);
    let delete = SchoolsAction::DeleteClass {
        class: class.clone(),
    };
    let page = post(&db, TEA, &delete, 14);
    // Only next year's class is left, with its learner and its codes.
    let left = &page.schools[0].classes;
    assert_eq!(left.len(), 1);
    assert_eq!(
        (left[0].id.as_str(), left[0].year.as_str()),
        (&*next, "2027-28")
    );
    assert_eq!(left[0].learners[0].nickname, "Kit");
    assert_eq!(db.count("blue_eel_class_picture_codes"), 1);
    // Sam is gone; Robin stays with Pat, out of the class.
    let learners = db.dump("blue_eel_learners");
    assert!(learners.contains(&robin) && learners.contains("Kit"));
    assert!(!learners.contains("Sam"), "{learners}");
    assert_eq!(db.count("blue_eel_school_learners"), 1);
    let history = db.dump("blue_eel_learner_history");
    assert!(history.contains(event::CLASS_DELETED) && history.contains(event::LINK_ENDED));
    // A second press finds nothing to delete.
    assert_eq!(send(&db, TEA, Some(&delete), NOW, 15).0, 404);
}

#[test]
fn no_class_ends_by_itself() {
    let db = Sqlite::new();
    let (_, class, robin) = a_class(&db);
    let years = NOW + 5 * 365 * DAY;
    run(crate::retention::sweep(&db, years));
    let (status, body) = send(&db, TEA, None, years, 1);
    assert_eq!(status, 200, "{body}");
    let page: SchoolsPage = serde_json::from_str(&body).unwrap();
    let kept = &page.schools[0].classes[0];
    assert_eq!((&kept.id, &kept.learners[0].id), (&class, &robin));
}

/// The Worker live while `0030` runs reads the dates it knew, and its sweep
/// finds no class due.
#[test]
fn the_migration_leaves_the_worker_before_it_working() {
    let db = Sqlite::new();
    let (school, _, _) = a_class(&db);
    db.batch(&format!(
        "INSERT INTO blue_eel_classes (class_id, school_id, name, ends_at, delete_at, made_by, made_at)
         VALUES ('old', '{school}', 'Room 9', 1, 253402214400, '{TEA}', 1);
         CREATE TABLE due AS SELECT class_id FROM blue_eel_classes WHERE delete_at <= 4102444800;"
    ));
    assert_eq!(db.count("due"), 0);
    let (_, body) = send(&db, TEA, None, NOW, 1);
    let page: SchoolsPage = serde_json::from_str(&body).unwrap();
    let old = page.schools[0].classes.iter().find(|c| c.id == "old");
    assert_eq!(old.unwrap().year, "");
}

#[test]
fn ending_the_school_or_the_teachers_account_ends_every_link() {
    for by_account in [false, true] {
        let db = Sqlite::new();
        let (school, _, robin) = a_class(&db);
        if by_account {
            let (status, body) = guardian_post(&db, TEA, r#"{"action":"delete_account"}"#, 1);
            assert_eq!(status, 200, "{body}");
        } else {
            post(&db, TEA, &SchoolsAction::EndSchool { school }, 9);
        }
        for table in [
            "blue_eel_schools",
            "blue_eel_school_educators",
            "blue_eel_classes",
            "blue_eel_school_learners",
            "blue_eel_learners",
        ] {
            assert_eq!(db.count(table), 0, "{table} (by account: {by_account})");
        }
        assert!(!db.dump("blue_eel_learner_programs").contains(&robin));
    }
}

#[test]
fn a_guardian_deleting_a_claimed_learner_ends_the_link_too() {
    let db = Sqlite::new();
    let (_, _, robin) = a_class(&db);
    let code = claim_code(&db, &robin);
    claim(&db, &code.code);
    let (status, body) = guardian_post(
        &db,
        PAT,
        &format!(r#"{{"action":"delete_learner","learner":"{robin}"}}"#),
        1,
    );
    assert_eq!(status, 200, "{body}");
    assert_eq!(db.count("blue_eel_school_learners"), 0);
    assert_eq!(db.count("blue_eel_learners"), 0);
}

#[test]
fn a_changed_notice_stops_new_learners_until_agreed_again() {
    let db = Sqlite::new();
    let (school, class, _) = a_class(&db);
    // As if the school was agreed under an older notice.
    db.write_sql("UPDATE blue_eel_schools SET terms = 0");
    let add = SchoolsAction::AddLearner {
        class,
        nickname: "Sam".into(),
        avatar: "fox".into(),
    };
    assert_eq!(send(&db, TEA, Some(&add), NOW, 5).0, 409);
    post(
        &db,
        TEA,
        &SchoolsAction::AgreeTerms {
            school,
            notice: version(),
        },
        2,
    );
    assert_eq!(send(&db, TEA, Some(&add), NOW, 5).0, 200);
}

/// Blue Eel's pages will read the same file.
#[test]
fn the_schools_wire_file_is_what_the_worker_reads_and_writes() {
    #[derive(serde::Deserialize)]
    struct Wire {
        actions: Vec<SchoolsAction>,
        session_actions: Vec<SessionAction>,
        page: SchoolsPage,
    }
    let wire: Wire = serde_json::from_str(include_str!("../../tests/schools-wire.json")).unwrap();
    assert_eq!(wire.actions.len(), 13);
    assert!(wire.session_actions.iter().all(SessionAction::for_school));
    assert_eq!(wire.page.progress.unwrap().learners[0].letters[0].passes, 3);
    assert_eq!(wire.page.schools[0].educators, 2);
    assert!(wire.page.invite.is_some());
    assert_eq!(wire.page.schools[0].classes[0].learners.len(), 2);
}
