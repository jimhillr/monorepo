//! More than one educator for a school ([`super::educators`]) on
//! `SQLite`, through the same `product_db` statements the Worker sends.

use super::tests::{
    OTHER, PAT, TEA, a_class, claim_code, confirm, guardian_post, post, send, version,
};
use super::wire::{EducatorInvite, MAX_SCHOOL_EDUCATORS, SchoolsAction, SchoolsPage};
use crate::access::tests::NOW;
use crate::feedback::tests::Sqlite;

fn invite(db: &Sqlite, school: &str, seed: u8) -> EducatorInvite {
    post(
        db,
        TEA,
        &SchoolsAction::InviteEducator {
            school: school.to_owned(),
        },
        seed,
    )
    .invite
    .unwrap()
}

fn join(db: &Sqlite, sub: &str, code: &str) -> (u16, String) {
    let action = SchoolsAction::JoinSchool {
        code: code.to_owned(),
        notice: version(),
    };
    send(db, sub, Some(&action), NOW, 11)
}

/// Tea's school with Robin, and Other, a second teacher, acting for it:
/// the school's, class's and Robin's IDs.
fn two_teachers(db: &Sqlite) -> (String, String, String) {
    let (school, class, robin) = a_class(db);
    let made = invite(db, &school, 10);
    confirm(db, OTHER, "educator");
    let (status, body) = join(db, OTHER, &made.code);
    assert_eq!(status, 200, "{body}");
    (school, class, robin)
}

fn page(db: &Sqlite, sub: &str) -> SchoolsPage {
    let (status, body) = send(db, sub, None, NOW, 1);
    assert_eq!(status, 200, "{body}");
    serde_json::from_str(&body).unwrap()
}

#[test]
fn a_teacher_invites_another_who_then_acts_for_the_school() {
    let db = Sqlite::new();
    let (school, class, robin) = a_class(&db);
    let made = invite(&db, &school, 10);
    assert_eq!(made.school, school);
    assert_eq!(made.expires_at, NOW + 14 * 86_400);
    assert_eq!(page(&db, TEA).schools[0].educators, 1);
    // Only the code's fingerprint is kept, and the page doesn't show it
    // again.
    assert!(!db.dump("blue_eel_learner_codes").contains(&made.code));
    assert!(page(&db, TEA).invite.is_none());

    confirm(&db, OTHER, "educator");
    let (status, body) = join(&db, OTHER, &made.code);
    assert_eq!(status, 200, "{body}");
    let theirs: SchoolsPage = serde_json::from_str(&body).unwrap();
    assert_eq!(theirs.schools.len(), 1);
    assert_eq!(theirs.schools[0].educators, 2);
    assert_eq!(theirs.schools[0].classes[0].learners[0].id, robin);
    assert_eq!(page(&db, TEA).schools[0].educators, 2);

    // They add a learner to the class like the first teacher.
    let added = post(
        &db,
        OTHER,
        &SchoolsAction::AddLearner {
            class,
            nickname: "Sam".into(),
            avatar: "fox".into(),
        },
        12,
    );
    assert_eq!(added.schools[0].classes[0].learners.len(), 2);

    // The code works once, and the history names IDs only.
    assert_eq!(join(&db, OTHER, &made.code).0, 404);
    let history = db.dump("blue_eel_learner_history");
    assert!(history.contains("school_educator_invited"));
    assert!(history.contains("school_educator_joined"));
    assert!(!history.contains("Hill School"));
}

#[test]
fn a_teacher_leaves_and_the_school_goes_on_without_them() {
    let db = Sqlite::new();
    let (school, _, robin) = two_teachers(&db);
    let waiting = invite(&db, &school, 13);
    post(
        &db,
        TEA,
        &SchoolsAction::LeaveSchool {
            school: school.clone(),
        },
        14,
    );
    assert_eq!(page(&db, TEA).schools, vec![]);
    let theirs = page(&db, OTHER);
    assert_eq!(theirs.schools[0].educators, 1);
    assert_eq!(theirs.schools[0].classes[0].learners[0].id, robin);
    // The invitation Tea made for it went with them.
    confirm(&db, PAT, "educator");
    assert_eq!(join(&db, PAT, &waiting.code).0, 404);
    assert!(
        db.dump("blue_eel_learner_history")
            .contains("school_educator_left")
    );

    // The only teacher left ends the school instead of leaving it.
    let leave = SchoolsAction::LeaveSchool { school };
    let (status, body) = send(&db, OTHER, Some(&leave), NOW, 15);
    assert_eq!(status, 409, "{body}");
    assert_eq!(db.count("blue_eel_school_learners"), 1);
}

#[test]
fn a_teacher_deleting_their_account_leaves_the_school_to_the_others() {
    let db = Sqlite::new();
    let (_, _, robin) = two_teachers(&db);
    let (status, body) = guardian_post(&db, TEA, r#"{"action":"delete_account"}"#, 1);
    assert_eq!(status, 200, "{body}");
    let theirs = page(&db, OTHER);
    assert_eq!(theirs.schools[0].educators, 1);
    assert_eq!(theirs.schools[0].classes[0].learners[0].id, robin);
    assert_eq!(db.count("blue_eel_learners"), 1);
}

#[test]
fn ending_the_school_ends_it_for_every_teacher_and_its_invitations() {
    let db = Sqlite::new();
    let (school, _, _) = two_teachers(&db);
    invite(&db, &school, 13);
    post(&db, TEA, &SchoolsAction::EndSchool { school }, 14);
    assert_eq!(page(&db, OTHER).schools, vec![]);
    for table in [
        "blue_eel_schools",
        "blue_eel_school_educators",
        "blue_eel_school_learners",
        "blue_eel_learner_codes",
    ] {
        assert_eq!(db.count(table), 0, "{table}");
    }
}

#[test]
fn only_the_schools_teachers_invite_and_only_its_codes_join() {
    let db = Sqlite::new();
    let (school, _, robin) = a_class(&db);
    confirm(&db, OTHER, "educator");
    let action = SchoolsAction::InviteEducator {
        school: school.clone(),
    };
    assert_eq!(send(&db, OTHER, Some(&action), NOW, 10).0, 404);

    // A guardian's claim code doesn't make a teacher, and a teacher's
    // invitation doesn't make a guardian.
    let claim = claim_code(&db, &robin);
    assert_eq!(join(&db, OTHER, &claim.code).0, 404);
    let made = invite(&db, &school, 10);
    confirm(&db, PAT, "guardian");
    let accept = format!(r#"{{"action":"accept_invite","code":"{}"}}"#, made.code);
    assert_eq!(guardian_post(&db, PAT, &accept, 7).0, 404);

    // A notice they weren't shown is refused before the code is spent.
    let stale = SchoolsAction::JoinSchool {
        code: made.code.clone(),
        notice: version() + 1,
    };
    assert_eq!(send(&db, OTHER, Some(&stale), NOW, 11).0, 409);
    assert_eq!(join(&db, OTHER, &made.code).0, 200);
}

#[test]
fn five_wrong_codes_an_hour_stop_the_checking() {
    let db = Sqlite::new();
    let (school, _, _) = a_class(&db);
    let made = invite(&db, &school, 10);
    confirm(&db, OTHER, "educator");
    for _ in 0..5 {
        assert_eq!(join(&db, OTHER, "ZZZZZ33333").0, 404);
    }
    let (status, body) = join(&db, OTHER, &made.code);
    assert_eq!(status, 429, "{body}");
}

#[test]
fn a_school_has_at_most_ten_teachers_counting_invitations() {
    let db = Sqlite::new();
    let (school, _, _) = a_class(&db);
    for seed in 1..u8::try_from(MAX_SCHOOL_EDUCATORS).unwrap() {
        invite(&db, &school, 100 + seed);
    }
    let action = SchoolsAction::InviteEducator { school };
    let (status, body) = send(&db, TEA, Some(&action), NOW, 99);
    assert_eq!(status, 400, "{body}");
}
