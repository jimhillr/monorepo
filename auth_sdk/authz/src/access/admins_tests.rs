//! Admins in the app (decision 0006): only an admin makes one, the first
//! comes from the bootstrap, there is never none, and an outage means no.

use super::sql::Sql;
use super::tests::{ANN, BOB, JIM, LEVELS, NOW, SCHEMA, SqliteStore, run};
use super::*;
use crate::levels::Levels;
use crate::{Relationship, Schema};

const JIM_EMAIL: &str = "jim@example.com";
const ANN_EMAIL: &str = "ann@example.com";

fn in_app<S: AccessStore>(store: S) -> Access<S> {
    let schema = Schema::parse(SCHEMA).unwrap();
    let levels = Levels::parse(LEVELS, &schema).unwrap();
    Access::in_app(schema, levels, store).unwrap()
}

/// An app Jim has bootstrapped.
fn started<S: AccessStore>(store: S) -> Access<S> {
    let a = in_app(store);
    assert_eq!(
        run(a.bootstrap(JIM_EMAIL, JIM, Some(JIM_EMAIL), NOW)),
        Ok(Bootstrap::Made)
    );
    a
}

fn sqlite() -> SqliteStore {
    let store = SqliteStore::new();
    let sql = Sql::new("blue_eel").unwrap().admin_migration();
    store.db.execute_batch(&sql).unwrap();
    store.db.execute_batch(&sql).unwrap(); // Twice is fine.
    store
}

fn sealed(sub: &str) -> Vec<Relationship> {
    Relationship::parse_lines(&format!("blue_eel:main#admin@user:{sub}")).unwrap()
}

/// The same story on any store: a second admin, then the first one goes.
fn handing_over<S: AccessStore>(store: S) -> Access<S> {
    let a = started(store);
    run(async {
        for permission in ["appoint", "tune", "review"] {
            assert!(a.check(JIM, permission).await.unwrap(), "{permission}");
        }
        assert!(a.is_admin(JIM).await);

        a.ask(ANN, ANN_EMAIL, NOW).await.unwrap();
        a.appoint(JIM, ANN, "admin", ANN_EMAIL, "made them an admin", NOW + 1)
            .await
            .unwrap();
        assert!(a.check(ANN, "appoint").await.unwrap());
        assert_eq!(a.requests(JIM).await.unwrap().len(), 0);

        // Any admin can take away any other, while one stays.
        a.remove(ANN, JIM, "left", NOW + 2).await.unwrap();
        assert!(!a.check(JIM, "appoint").await.unwrap(), "at once");
        assert_eq!(
            a.appoint(JIM, BOB, "reviewer", "", "", NOW + 3).await,
            Err(AccessError::Forbidden)
        );
        assert_eq!(a.verify_history().await.unwrap(), Ok(()));
    });
    a
}

#[test]
fn admins_hand_over_in_the_app() {
    handing_over(MemoryStore::new());
    handing_over(sqlite());
}

fn last_admin_stays<S: AccessStore>(store: S) {
    let a = started(store);
    run(async {
        assert_eq!(
            a.remove(JIM, JIM, "", NOW).await,
            Err(AccessError::LastAdmin)
        );
        assert_eq!(
            a.change_level(JIM, JIM, "reviewer", "", NOW).await,
            Err(AccessError::LastAdmin)
        );
        assert!(a.check(JIM, "appoint").await.unwrap());

        // With a second admin, the first may step down.
        a.ask(ANN, ANN_EMAIL, NOW).await.unwrap();
        a.appoint(JIM, ANN, "reviewer", ANN_EMAIL, "", NOW)
            .await
            .unwrap();
        a.change_level(JIM, ANN, "admin", "", NOW).await.unwrap();
        a.change_level(JIM, JIM, "reviewer", "", NOW).await.unwrap();
        assert!(!a.check(JIM, "appoint").await.unwrap());
        assert_eq!(
            a.remove(ANN, ANN, "", NOW).await,
            Err(AccessError::LastAdmin)
        );
    });
}

#[test]
fn an_app_never_ends_up_with_no_admin() {
    last_admin_stays(MemoryStore::new());
    last_admin_stays(sqlite());
}

#[test]
fn a_store_refuses_to_lose_the_last_admin_even_past_the_logic() {
    let a = started(MemoryStore::new());
    run(async {
        let mut entry = a.store().last_entry().await.unwrap().unwrap();
        entry.id += 1;
        for change in [
            Change::Remove {
                sub: JIM.to_owned(),
            },
            Change::ChangeLevel {
                sub: JIM.to_owned(),
                relation: "reviewer".to_owned(),
            },
        ] {
            assert!(a.store().commit(&change, &entry).await.is_err());
        }
        assert!(a.check(JIM, "appoint").await.unwrap());
    });
}

#[test]
fn a_raw_query_cant_drop_the_last_admin() {
    let a = started(sqlite());
    run(a.ask(ANN, ANN_EMAIL, NOW)).unwrap();
    run(a.appoint(JIM, ANN, "reviewer", ANN_EMAIL, "", NOW)).unwrap();
    let db = &a.store().db;
    let row = "(sub, relation, email, appointed_by, appointed_at)";
    let values = |sub, relation| format!("VALUES ('{sub}', '{relation}', '', '', 0)");
    for statement in [
        "DELETE FROM blue_eel_appointments".to_owned(),
        "DELETE FROM blue_eel_appointments WHERE relation = 'admin'".to_owned(),
        "UPDATE blue_eel_appointments SET relation = 'reviewer'".to_owned(),
        format!("UPDATE blue_eel_appointments SET relation = 'Admin' WHERE sub = '{JIM}'"),
        // Replacing deletes the old row without its delete triggers.
        format!(
            "INSERT OR REPLACE INTO blue_eel_appointments {row} {}",
            values(JIM, "reviewer")
        ),
        format!(
            "REPLACE INTO blue_eel_appointments {row} {}",
            values(JIM, "tester")
        ),
        format!("UPDATE OR REPLACE blue_eel_appointments SET sub = '{JIM}' WHERE sub = '{ANN}'"),
    ] {
        let e = db.execute(&statement, []).unwrap_err();
        assert!(
            e.to_string().contains("an app always has an admin"),
            "{statement}: {e}"
        );
        assert!(run(a.check(JIM, "appoint")).unwrap(), "{statement}");
    }
    // Everything else still works.
    for statement in [
        format!("UPDATE blue_eel_appointments SET email = 'new@example.com' WHERE sub = '{JIM}'"),
        format!("UPDATE blue_eel_appointments SET relation = 'tester' WHERE sub = '{ANN}'"),
        format!(
            "INSERT INTO blue_eel_appointments {row} {}",
            values(BOB, "reviewer")
        ),
        format!("DELETE FROM blue_eel_appointments WHERE sub = '{ANN}'"),
    ] {
        db.execute(&statement, []).unwrap();
    }
}

#[test]
fn only_an_admin_makes_an_admin_and_only_of_someone_already_there() {
    let a = started(MemoryStore::new());
    run(async {
        // A stranger, or a request with another email, or a stale one.
        assert_eq!(
            a.appoint(JIM, ANN, "admin", ANN_EMAIL, "", NOW).await,
            Err(AccessError::NoRequest)
        );
        a.ask(ANN, ANN_EMAIL, NOW).await.unwrap();
        assert_eq!(
            a.appoint(JIM, ANN, "admin", "other@example.com", "", NOW)
                .await,
            Err(AccessError::NoRequest)
        );
        let late = NOW + STALE_REQUEST_SECS + 1;
        assert_eq!(
            a.appoint(JIM, ANN, "admin", ANN_EMAIL, "", late).await,
            Err(AccessError::NoRequest)
        );

        a.appoint(JIM, ANN, "domain_expert", ANN_EMAIL, "", NOW)
            .await
            .unwrap();
        assert_eq!(
            a.change_level(ANN, ANN, "admin", "", NOW).await,
            Err(AccessError::Forbidden)
        );
        assert_eq!(
            a.remove(ANN, JIM, "", NOW).await,
            Err(AccessError::Forbidden)
        );
        assert_eq!(
            a.change_level(JIM, JIM, "admin", "", NOW).await,
            Err(AccessError::AlreadyAppointed)
        );
        assert_eq!(
            a.ask(JIM, JIM_EMAIL, NOW).await,
            Err(AccessError::AlreadyAppointed)
        );
    });
}

#[test]
fn the_bootstrap_takes_only_the_owners_verified_email() {
    run(async {
        for (expected, email) in [
            (JIM_EMAIL, None),
            (JIM_EMAIL, Some("")),
            (JIM_EMAIL, Some(" ")),
            (JIM_EMAIL, Some(ANN_EMAIL)),
            (JIM_EMAIL, Some("xjim@example.com")),
            (JIM_EMAIL, Some("jim@example.com.evil.example")),
            (JIM_EMAIL, Some("jim@example.com,ann@example.com")),
            ("", Some(JIM_EMAIL)),
            ("", Some("")),
            (" ", Some(" ")),
        ] {
            let a = in_app(MemoryStore::new());
            assert_eq!(
                a.bootstrap(expected, JIM, email, NOW).await,
                Ok(Bootstrap::Nobody),
                "{expected:?} {email:?}"
            );
            assert!(!a.is_admin(JIM).await, "{expected:?} {email:?}");
            assert_eq!(a.store().history().await.unwrap().len(), 0);
        }
        let a = in_app(MemoryStore::new());
        assert_eq!(
            a.bootstrap(" Jim@Example.com\n", JIM, Some(JIM_EMAIL), NOW)
                .await,
            Ok(Bootstrap::Made)
        );
        let entry = a.store().last_entry().await.unwrap().unwrap();
        assert_eq!(entry.reason, BOOTSTRAP_REASON);
        assert_eq!((entry.actor_sub.as_str(), entry.sub.as_str()), (JIM, JIM));
        assert_eq!(a.verify_history().await.unwrap(), Ok(()));
    });
}

#[test]
fn a_secret_without_an_email_names_nobody_and_says_so() {
    run(async {
        let a = in_app(MemoryStore::new());
        for email in [Some(JIM_EMAIL), Some(JIM), None] {
            let done = a.bootstrap(JIM, JIM, email, NOW).await;
            assert_eq!(done, Ok(Bootstrap::NotAnEmail));
            assert!(!a.may_recover(JIM, JIM, email).await.unwrap());
            let problem = done.unwrap().problem().unwrap();
            assert!(!problem.contains(JIM), "never the value: {problem}");
        }
        assert_eq!(a.store().history().await.unwrap().len(), 0);
        assert_eq!(Bootstrap::Made.problem(), None);
        assert_eq!(Bootstrap::Nobody.problem(), None);
    });
}

/// The owner's new account, after losing the one that was the admin.
const JIM_AGAIN: &str = "google-oauth2|jim";

/// The only admin lost their account: the row is there, nobody can use it.
fn the_owner_gets_back_in<S: AccessStore>(store: S) {
    let a = started(store);
    run(async {
        // A visit alone changes nothing; the press does.
        assert_eq!(
            a.bootstrap(JIM_EMAIL, JIM_AGAIN, Some(JIM_EMAIL), NOW + 1)
                .await,
            Ok(Bootstrap::Nobody)
        );
        assert!(!a.is_admin(JIM_AGAIN).await);
        assert!(
            a.may_recover(JIM_EMAIL, JIM_AGAIN, Some(JIM_EMAIL))
                .await
                .unwrap()
        );
        let entry = a
            .recover(JIM_EMAIL, JIM_AGAIN, Some(JIM_EMAIL), NOW + 2)
            .await
            .unwrap();
        assert_eq!(entry.reason, RECOVER_REASON);
        assert!(a.check(JIM_AGAIN, "appoint").await.unwrap());
        assert_eq!(a.verify_history().await.unwrap(), Ok(()));
        let told = a.admin_changes(JIM, NOW + 3).await.unwrap();
        assert_eq!(told[0], entry, "every admin sees it");

        // It took nothing from the old account, which can now be removed.
        assert!(a.is_admin(JIM).await);
        a.remove(JIM_AGAIN, JIM, "lost", NOW + 4).await.unwrap();
        // Pressing it again does nothing.
        assert_eq!(
            a.recover(JIM_EMAIL, JIM_AGAIN, Some(JIM_EMAIL), NOW + 5)
                .await,
            Err(AccessError::Forbidden)
        );
    });
}

#[test]
fn the_owner_gets_back_in_when_no_admin_can_sign_in() {
    the_owner_gets_back_in(MemoryStore::new());
    the_owner_gets_back_in(sqlite());
}

#[test]
fn nobody_but_the_owner_can_recover_an_app() {
    let a = started(MemoryStore::new());
    run(async {
        // Bob has a level, and still can't.
        a.ask(BOB, "bob@example.com", NOW).await.unwrap();
        a.appoint(JIM, BOB, "reviewer", "bob@example.com", "", NOW + 1)
            .await
            .unwrap();
        let before = a.store().history().await.unwrap().len();
        for (expected, sub, email) in [
            (JIM_EMAIL, BOB, Some("bob@example.com")),
            (JIM_EMAIL, ANN, Some(ANN_EMAIL)),
            (JIM_EMAIL, ANN, None),
            ("", ANN, Some("")),
            ("", ANN, Some(JIM_EMAIL)),
        ] {
            assert!(!a.may_recover(expected, sub, email).await.unwrap());
            assert_eq!(
                a.recover(expected, sub, email, NOW + 2).await,
                Err(AccessError::Forbidden),
                "{expected:?} {sub:?} {email:?}"
            );
            assert!(!a.is_admin(sub).await);
        }
        assert_eq!(a.store().history().await.unwrap().len(), before);

        a.store().fail(true);
        assert!(matches!(
            a.recover(JIM_EMAIL, JIM_AGAIN, Some(JIM_EMAIL), NOW).await,
            Err(AccessError::Store(_))
        ));
    });
}

#[test]
fn the_bootstrap_is_ignored_once_there_is_an_admin() {
    let a = handing_over(MemoryStore::new());
    run(async {
        // Ann took over; the secret still names Jim.
        assert_eq!(
            a.bootstrap(JIM_EMAIL, JIM, Some(JIM_EMAIL), NOW).await,
            Ok(Bootstrap::Nobody)
        );
        assert!(!a.check(JIM, "appoint").await.unwrap());
    });
}

#[test]
fn the_bootstrap_raises_someone_who_has_a_level() {
    let a = in_app(sqlite());
    run(async {
        a.store()
            .db
            .execute(
                "INSERT INTO blue_eel_appointments VALUES (?1, 'reviewer', ?2, '', 0)",
                [JIM, JIM_EMAIL],
            )
            .unwrap();
        assert_eq!(
            a.bootstrap(JIM_EMAIL, JIM, Some(JIM_EMAIL), NOW).await,
            Ok(Bootstrap::Made)
        );
        let entry = a.store().last_entry().await.unwrap().unwrap();
        assert_eq!(entry.level_before.as_deref(), Some("reviewer"));
        assert!(a.check(JIM, "appoint").await.unwrap());
    });
}

#[test]
fn the_sealed_admin_seeds_the_first_row_once() {
    let a = in_app(MemoryStore::new());
    run(async {
        assert_eq!(a.seed_from_sealed(&[], NOW).await, Ok(false));
        let expert = Relationship::parse_lines("blue_eel:main#domain_expert@user:x").unwrap();
        assert!(matches!(
            a.seed_from_sealed(&expert, NOW).await,
            Err(AccessError::BadSubject(_))
        ));
        assert_eq!(a.seed_from_sealed(&sealed(JIM), NOW).await, Ok(true));
        assert!(a.check(JIM, "appoint").await.unwrap());
        assert_eq!(a.seed_from_sealed(&sealed(ANN), NOW).await, Ok(false));
        assert!(!a.check(ANN, "appoint").await.unwrap());

        a.signed_in(JIM, JIM_EMAIL).await.unwrap();
        assert_eq!(a.appointments(JIM).await.unwrap()[0].email, JIM_EMAIL);
    });
}

#[test]
fn a_store_error_means_no_for_admins_in_the_app() {
    let a = started(MemoryStore::new());
    run(async {
        a.store().fail(true);
        assert!(!a.check(JIM, "appoint").await.unwrap());
        assert!(!a.check(JIM, "tune").await.unwrap());
        assert!(!a.is_admin(JIM).await);
        assert!(!a.may_use_personas(JIM).await);
        // It says why, rather than telling an admin they aren't one.
        assert!(matches!(
            a.may_appoint(JIM).await,
            Err(AccessError::Store(_))
        ));
        assert!(matches!(
            a.bootstrap(JIM_EMAIL, JIM, Some(JIM_EMAIL), NOW).await,
            Err(AccessError::Store(_))
        ));
        a.store().fail(false);
        assert!(a.check(JIM, "appoint").await.unwrap());
        assert_eq!(a.may_appoint(ANN).await, Err(AccessError::Forbidden));
    });
}

#[test]
fn with_no_admin_yet_nobody_gets_in() {
    let a = in_app(MemoryStore::new());
    run(async {
        assert!(!a.check(JIM, "appoint").await.unwrap());
        assert_eq!(
            a.appoint(JIM, JIM, "admin", "", "", NOW).await,
            Err(AccessError::Forbidden)
        );
    });
}

/// Phase 1 moves no app: one with a sealed admin works as it did.
#[test]
fn a_sealed_admin_app_has_no_admins_in_the_app() {
    let schema = Schema::parse(SCHEMA).unwrap();
    let levels = Levels::parse(LEVELS, &schema).unwrap();
    let a = Access::new(schema, levels, sealed(JIM), MemoryStore::new()).unwrap();
    run(async {
        assert!(!a.admins_in_app());
        assert!(a.is_admin(JIM).await && a.is_sealed_admin(JIM));
        a.ask(ANN, ANN_EMAIL, NOW).await.unwrap();
        assert_eq!(
            a.appoint(JIM, ANN, "admin", ANN_EMAIL, "", NOW).await,
            Err(AccessError::UnknownLevel("admin".to_owned()))
        );
        assert_eq!(
            a.bootstrap(ANN_EMAIL, ANN, Some(ANN_EMAIL), NOW).await,
            Ok(Bootstrap::Nobody)
        );
        assert_eq!(a.seed_from_sealed(&sealed(ANN), NOW).await, Ok(false));
        assert!(!a.is_admin(ANN).await);
        assert_eq!(
            a.recover(ANN_EMAIL, ANN, Some(ANN_EMAIL), NOW).await,
            Err(AccessError::Forbidden)
        );
    });
}

#[test]
fn a_persona_never_views_as_an_admin() {
    let a = started(MemoryStore::new());
    run(async {
        assert!(a.check_as(JIM, "tune", Some("reviewer")).await.is_ok());
        assert!(!a.check_as(JIM, "appoint", Some("admin")).await.unwrap());
        assert!(!a.check_as(JIM, "appoint", Some("reviewer")).await.unwrap());
    });
}

#[test]
fn every_admin_change_is_told_for_two_weeks() {
    let a = handing_over(MemoryStore::new());
    run(async {
        a.ask(BOB, "bob@example.com", NOW).await.unwrap();
        a.appoint(ANN, BOB, "reviewer", "bob@example.com", "", NOW + 3)
            .await
            .unwrap();
        let told = a.admin_changes(ANN, NOW + 4).await.unwrap();
        let ids: Vec<u64> = told.iter().map(|e| e.id).collect();
        assert_eq!(ids, [3, 2, 1], "newest first, and not Bob's level");
        let later = NOW + 2 + ADMIN_NOTICE_SECS;
        assert_eq!(a.admin_changes(ANN, later).await.unwrap().len(), 1);
        assert_eq!(a.admin_changes(ANN, later + 1).await.unwrap().len(), 0);
        assert_eq!(
            a.admin_changes(BOB, NOW + 4).await,
            Err(AccessError::Forbidden)
        );
    });
}

#[test]
fn the_break_glass_removes_every_admin_and_keeps_the_chain() {
    let a = started(sqlite());
    let sql = Sql::new("blue_eel").unwrap();
    let last = run(a.store().last_entry()).unwrap().unwrap();
    let break_glass = |id, hash: &str| sql.remove_every_admin(id, hash, NOW + 9).unwrap();
    assert!(sql.remove_every_admin(1, "'; DROP TABLE x", NOW).is_err());

    // Access changed since the head was read: nothing happens.
    let stale = format!("BEGIN;\n{}COMMIT;", break_glass(0, chain::GENESIS));
    assert!(a.store().db.execute_batch(&stale).is_err());
    a.store().db.execute_batch("ROLLBACK").unwrap();
    assert!(run(a.is_admin(JIM)));

    let migration = break_glass(last.id, &last.hash);
    assert!(!migration.contains(JIM), "it is committed to a public repo");
    a.store().db.execute_batch(&migration).unwrap();
    assert!(!run(a.is_admin(JIM)));
    assert_eq!(run(a.verify_history()).unwrap(), Ok(()));

    // Someone else is now the first admin, and the guard is back.
    assert_eq!(
        run(a.bootstrap(ANN_EMAIL, ANN, Some(ANN_EMAIL), NOW + 10)),
        Ok(Bootstrap::Made)
    );
    let drop = a
        .store()
        .db
        .execute("DELETE FROM blue_eel_appointments", []);
    assert!(
        drop.unwrap_err()
            .to_string()
            .contains("always has an admin")
    );
    assert_eq!(run(a.verify_history()).unwrap(), Ok(()));
}

/// Two admins removing each other at the same moment: the second write
/// carries a taken history id.
#[test]
fn two_admins_cant_remove_each_other_at_once() {
    let a = started(sqlite());
    run(async {
        a.ask(ANN, ANN_EMAIL, NOW).await.unwrap();
        a.appoint(JIM, ANN, "admin", ANN_EMAIL, "", NOW)
            .await
            .unwrap();
        let entry = a.remove(JIM, ANN, "", NOW).await.unwrap();
        let other = Change::Remove {
            sub: JIM.to_owned(),
        };
        assert!(a.store().commit(&other, &entry).await.is_err());
        assert!(a.is_admin(JIM).await);
    });
}
