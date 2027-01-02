//! Closing, keeping and erasing an adult's account on `SQLite` (the
//! engine D1 runs), and the restore replay in `../../restore/`.

use auth_sdk_account::product::Handler;

use super::tables::{ACCESS_REQUESTS, APPOINTMENTS, FLAG_USERS, OWNED, PARKED};
use super::*;
use crate::access::tests::{NOW, run};
use crate::feedback::tests::Sqlite;

pub(super) const PAT: &str = "auth0|pat";
const SAM: &str = "auth0|sam";
pub(super) const TEA: &str = "auth0|tea";
const EIGHT_DAYS: u64 = 8 * 86_400;

fn at(db: &Sqlite, now: u64) -> Closing<'_, Sqlite> {
    let record_id = if now == NOW { "record-1" } else { "record-2" };
    Closing::new(db, record_id, now)
}

fn close(db: &Sqlite, sub: &str) {
    run(at(db, NOW).close(sub)).unwrap();
}

fn open(db: &Sqlite, sub: &str) {
    run(at(db, NOW + EIGHT_DAYS).open(sub)).unwrap();
}

fn erase(db: &Sqlite, sub: &str) {
    run(at(db, NOW + EIGHT_DAYS).erase(sub)).unwrap();
}

fn is_closed(db: &Sqlite, sub: &str) -> bool {
    run(closed(db, sub)).unwrap()
}

/// Every table that names a person, but the append-only histories and the
/// deletion records.
fn everything(db: &Sqlite) -> Vec<(&'static str, String)> {
    let mut tables: Vec<&'static Table> = Vec::new();
    tables.extend(crate::guardians::tables::ALL);
    tables.extend(crate::grants::tables::ALL);
    tables.extend(crate::programs::tables::ALL);
    tables.extend(crate::retention::tables::ALL);
    tables.extend(OWNED);
    tables.extend([
        &PARKED,
        &APPOINTMENTS,
        &ACCESS_REQUESTS,
        &FLAG_USERS,
        &OPENED,
    ]);
    tables
        .iter()
        .filter(|t| t.name != "blue_eel_learner_history")
        .map(|t| (t.name, db.dump(t.name)))
        .collect()
}

fn names(db: &Sqlite, sub: &str) -> Vec<&'static str> {
    everything(db)
        .into_iter()
        .filter(|(_, rows)| rows.contains(sub))
        .map(|(name, _)| name)
        .collect()
}

/// Two guardians, a teacher and everything each can have: Robin with Pat
/// and Sam, Kit with Pat alone, a program Robin practices, a share each
/// way, Lou, who is Sam's, shared with Pat as their educator, with a program
/// of Pat's, and Pat's work as an expert.
pub(super) fn a_full_house() -> Sqlite {
    let db = Sqlite::with_personas();
    let end = NOW + 1_000_000;
    db.batch(&format!(
        "INSERT INTO blue_eel_adults (sub, guardian, educator, blocked, notice, confirmed_at, consent_method, consent_at)
           VALUES ('{PAT}', 1, 1, 0, 1, 5, '', 0), ('{SAM}', 1, 0, 0, 1, 5, '', 0), ('{TEA}', 0, 1, 0, 1, 5, '', 0);
         INSERT INTO blue_eel_learners (learner_id, nickname, avatar, consent_level, created_by, created_at, paused)
           VALUES ('robin', 'Robin', 'otter', 0, '{SAM}', 5, 0), ('kit', 'Kit', 'fox', 0, '{PAT}', 5, 0),
                  ('lou', 'Lou', 'owl', 2, '{SAM}', 5, 0);
         INSERT INTO blue_eel_guardians (learner_id, guardian_sub, since)
           VALUES ('robin', '{PAT}', 5), ('robin', '{SAM}', 5), ('kit', '{PAT}', 5), ('lou', '{SAM}', 5);
         INSERT INTO blue_eel_programs (program_id, owner_sub, name, practice, technique, made_at, changed_at)
           VALUES ('p1', '{PAT}', 'Vowels', 'a,e', '', 5, 5);
         INSERT INTO blue_eel_learner_programs (learner_id, program_id, set_by, set_at) VALUES ('robin', 'p1', '{PAT}', 5);
         INSERT INTO blue_eel_access_grants (grant_id, learner_id, grantee_sub, email, kind, scopes, approved_by, approved_at, expires_at, notice)
           VALUES ('g-pat', 'robin', '{TEA}', 'tea@example.com', 'educator', 'progress', '{PAT}', 5, {end}, 1),
                  ('g-sam', 'robin', '{PAT}', 'pat@example.com', 'expert', 'progress', '{SAM}', 5, {end}, 1),
                  ('g-tea', 'robin', '{TEA}', 'tea@example.com', 'educator', 'progress', '{SAM}', 5, {end}, 1),
                  ('g-lou', 'lou', '{PAT}', 'pat@example.com', 'educator', 'progress,programs,sessions', '{SAM}', 5, {end}, 1);
         INSERT INTO blue_eel_grant_programs (grant_id, learner_id, grantee_sub, guardian_sub, program_id, set_at)
           VALUES ('g-lou', 'lou', '{PAT}', '{SAM}', 'p1', 5);
         INSERT INTO blue_eel_grant_letters (grant_id, learner_id, grantee_sub, guardian_sub, expression, level, tries, passes, last_at)
           VALUES ('g-lou', 'lou', '{PAT}', '{SAM}', 'a', 'letter', 3, 2, 6);
         INSERT INTO blue_eel_learner_codes (code_hash, kind, learner_id, made_by, expires_at)
           VALUES ('x', 'invite', 'robin', '{PAT}', {end});
         INSERT INTO blue_eel_adult_seen (sub, email, seen_at) VALUES ('{PAT}', 'pat@example.com', 5);
         INSERT INTO blue_eel_mail_outbox (mail_id, to_sub, notice, learner_id, nickname, about, until_at, made_at)
           VALUES ('m1', '{PAT}', 'ending', 'robin', 'Robin', '', 0, 5);",
    ));
    expert(&db);
    db
}

/// Pat's work and appointment as an expert.
fn expert(db: &Sqlite) {
    db.batch(&format!(
        "INSERT INTO blue_eel_expert_asks (sub, asked_at, agreed_at) VALUES ('{PAT}', 5, 6);
         INSERT INTO blue_eel_appointments (sub, relation, email, appointed_by, appointed_at)
           VALUES ('{PAT}', 'domain_expert', '', 'auth0|owner', 5);
         INSERT INTO blue_eel_flag_users (sub, flag, choice, expires_at, set_by, set_at, why)
           VALUES ('{PAT}', 'learner_sharing', 'on', NULL, 'auth0|owner', 5, 'tries it');
         INSERT INTO blue_eel_feedback (id, version, aligned, letter, tags, body, author_sub, author_name, at, state, keep_out_of_repo)
           VALUES ('n1', 'v2', 0, 'a', 'size', 'Too short', '{PAT}', 'Pat', 5, 'open', 0),
                  ('n2', 'v2', 0, 'b', 'size', 'Too tall', 'auth0|ana', 'Ana', 5, 'open', 0);
         INSERT INTO blue_eel_feedback_replies (id, feedback_id, body, author_sub, author_name, at)
           VALUES ('r1', 'n2', 'Agreed', '{PAT}', 'Pat', 6);
         INSERT INTO blue_eel_tracings (id, version, aligned, expression, technique, label, file, uploaded_by, at, state)
           VALUES ('t1', 'v2', 0, 'a', 'Tracing', 'right', '{{}}', '{PAT}', 5, 'new');
         INSERT INTO blue_eel_tracing_scores (tracing_id, checks, points, curves) VALUES ('t1', '1', 1, 0);
         INSERT INTO blue_eel_question_answers (id, question_id, choice, body, author_sub, author_name, at)
           VALUES ('a1', 'q', NULL, 'Curves', '{PAT}', 'Pat', 5),
                  ('a2', 'q', NULL, 'Points', 'auth0|ana', 'Ana', 5);
         INSERT INTO blue_eel_question_replies (id, answer_id, body, author_sub, author_name, at)
           VALUES ('p1', 'a2', 'Agreed', '{PAT}', 'Pat', 6);
         INSERT INTO blue_eel_expert_opened (sub, view, opened_at, since) VALUES ('{PAT}', 'feedback', 6, 5);"
    ));
}

/// The rows of `table` a page would read.
fn shown(db: &Sqlite, table: &'static Table) -> usize {
    run(count(db, Select::all(table))).unwrap()
}

#[test]
fn the_committed_migration_makes_the_educators_programs_product_db_describes() {
    let written = include_str!("../../migrations/0032_blue_eel_one_to_one.sql");
    let tables = product_db::migration(&crate::programs::tables::ALL).unwrap();
    // The usage and deletion tables around them are already there.
    let ours = tables.split(";\n").filter(|s| s.contains("grant_programs"));
    for made in ours {
        assert!(written.contains(made), "write this into 0032:\n{made}");
    }
}

/// Tables that name an adult and are neither hidden nor parked, each for a
/// reason. A new table that names one fails the test below until it is
/// here, in `OWNED` or in `PARKED`'s kinds, so no delete forgets it.
const NOT_THE_ADULTS: [&str; 24] = [
    // A child's: erased at once by `children_rows`, or another adult's.
    "blue_eel_learners",
    "blue_eel_learner_codes",
    "blue_eel_learner_programs",
    "blue_eel_access_grants",
    "blue_eel_grant_requests",
    "blue_eel_consent_forms",
    "blue_eel_grant_letters",
    "blue_eel_grant_drawings",
    "blue_eel_grant_programs",
    // The school tables, empty since `0032`, until a migration drops them
    // (`../../issues/blue-eel-drop-the-school-tables.md`).
    "blue_eel_schools",
    "blue_eel_school_educators",
    "blue_eel_classes",
    "blue_eel_school_learners",
    "blue_eel_class_picture_codes",
    // Mail waiting to be sent: goes at once.
    "blue_eel_mail_outbox",
    // When an expert last opened a view: goes at once.
    "blue_eel_expert_opened",
    // What stays, as the privacy page says.
    "blue_eel_learner_history",
    "blue_eel_access_history",
    "blue_eel_feedback_history",
    "blue_eel_tracings_history",
    "blue_eel_flag_history",
    // The admin's own act (a question's outcome is Blue Eel's answer to
    // its experts), and the record of the delete.
    "blue_eel_question_outcomes",
    "blue_eel_flag_states",
    "product_db_deletions",
];

#[test]
fn every_table_that_names_an_adult_is_accounted_for() {
    let db = Sqlite::new();
    let known: Vec<&str> = OWNED
        .iter()
        .map(|t| t.name)
        .chain([&PARKED, &APPOINTMENTS, &ACCESS_REQUESTS, &FLAG_USERS].map(|t| t.name))
        .chain(NOT_THE_ADULTS)
        .collect();
    for table in db.tables() {
        let names_one = db.columns(&table).iter().any(|c| {
            ["sub", "owner", "actor"].contains(&c.as_str())
                || c.ends_with("_sub")
                || c.ends_with("_by")
        });
        assert_eq!(
            names_one,
            known.contains(&table.as_str()),
            "what does deleting an account do to {table}?"
        );
    }
}

#[test]
fn the_migrations_make_every_table_as_declared() {
    let db = Sqlite::new();
    let experts = [
        &crate::feedback::tables::HISTORY,
        &crate::tracings::tables::HISTORY,
        &crate::questions::tables::OUTCOMES,
        &crate::retention::tables::ACCESS_HISTORY,
        &crate::retention::tables::FLAG_HISTORY,
        &crate::retention::tables::HISTORY_STARTS,
    ];
    let access = [&PARKED, &APPOINTMENTS, &ACCESS_REQUESTS, &FLAG_USERS];
    for table in OWNED
        .into_iter()
        .chain(experts)
        .chain(access)
        .chain(crate::guardians::tables::ALL)
        .chain(crate::programs::tables::ALL)
        .chain(crate::retention::tables::ALL)
    {
        table.check().unwrap();
        let mut columns: Vec<&str> = table.names().collect();
        columns.extend(table.owner().map(|_| product_db::DELETED_AT));
        // A column a later migration added comes after `deleted_at` there;
        // every query names its columns, so only which there are counts.
        columns.sort_unstable();
        let mut made = db.columns(table.name);
        // The personas' rule reads `sample`, which `0032` makes itself.
        let left_over: &[&str] = match table.name {
            "blue_eel_grant_programs" => &["sample"],
            _ => &[],
        };
        made.retain(|c| !left_over.contains(&c.as_str()));
        made.sort_unstable();
        assert_eq!(made, columns, "{}", table.name);
        let mut indexes: Vec<&str> = table.indexes.iter().map(|i| i.name).collect();
        indexes.sort_unstable();
        assert_eq!(db.indexes(table.name), indexes, "{}", table.name);
    }
    // Pairing devices is gone (decision 0006 item 4).
    assert_eq!(db.columns("blue_eel_learner_devices"), Vec::<String>::new());
}

#[test]
fn closing_deletes_what_is_a_childs_and_hides_what_is_the_adults() {
    let db = a_full_house();
    close(&db, PAT);
    assert!(is_closed(&db, PAT) && !is_closed(&db, SAM));
    // Kit is gone for good. Lou stays with Sam, without Pat's
    // program.
    assert_eq!(db.count("blue_eel_learners"), 2);
    assert!(db.dump("blue_eel_learners").contains("Lou"));
    assert_eq!(db.count("blue_eel_grant_programs"), 0);
    // So are the shares Pat approved or held, and their codes and mail.
    assert!(db.dump("blue_eel_access_grants").contains("g-tea"));
    for table in [
        "blue_eel_learner_codes",
        "blue_eel_mail_outbox",
        "blue_eel_grant_letters",
    ] {
        assert_eq!(db.count(table), 0, "{table}");
    }
    assert_eq!(db.count("blue_eel_access_grants"), 1);
    // Nobody sees the rest: not the other guardian, the other teacher, the
    // experts nor the admin.
    for (table, left) in [
        (&crate::guardians::tables::ADULTS, 2),
        (&GUARDIANS, 2),
        (&PROGRAMS, 0),
        (&crate::retention::tables::SEEN, 0),
        (&crate::asks::tables::ASKS, 0),
        (&FEEDBACK, 1),
        (&REPLIES, 0),
        (&TRACINGS, 0),
        (&APPOINTMENTS, 0),
        (&FLAG_USERS, 0),
        (&OPENED, 0),
    ] {
        assert_eq!(shown(&db, table), left, "{}", table.name);
    }
    // Asked twice, it does nothing more.
    let before = everything(&db);
    run(at(&db, NOW + 60).close(PAT)).unwrap();
    assert_eq!(everything(&db), before);
}

#[test]
fn keeping_the_account_brings_the_adults_own_things_back() {
    let db = a_full_house();
    let appointed = db.dump("blue_eel_appointments");
    let flags = db.dump("blue_eel_flag_users");
    close(&db, PAT);
    open(&db, PAT);
    assert!(!is_closed(&db, PAT));
    assert_eq!(db.dump("blue_eel_appointments"), appointed);
    assert_eq!(db.dump("blue_eel_flag_users"), flags);
    assert_eq!(db.count("blue_eel_parked_access"), 0);
    for (table, all) in [
        (&crate::guardians::tables::ADULTS, 3),
        (&GUARDIANS, 3),
        (&PROGRAMS, 1),
        (&FEEDBACK, 2),
        (&REPLIES, 1),
        (&TRACINGS, 1),
    ] {
        assert_eq!(shown(&db, table), all, "{}", table.name);
    }
    let events = db.events();
    let last: Vec<&str> = events.iter().rev().take(1).map(String::as_str).collect();
    assert_eq!(last, [event::KEPT]);
    // An account that was never closed is left alone.
    let before = everything(&db);
    open(&db, SAM);
    assert_eq!(everything(&db), before);
}

#[test]
fn a_learner_never_gets_a_third_guardian_back() {
    let db = a_full_house();
    close(&db, PAT);
    db.batch(
        "INSERT INTO blue_eel_guardians (learner_id, guardian_sub, since) VALUES ('robin', 'auth0|lee', 7);",
    );
    open(&db, PAT);
    let guardians = db.dump("blue_eel_guardians");
    assert_eq!(db.count("blue_eel_guardians"), 3);
    assert!(!guardians.contains(PAT), "{guardians}");
}

#[test]
fn an_appointment_the_admin_made_meanwhile_stays() {
    let db = a_full_house();
    close(&db, PAT);
    db.batch(&format!(
        "INSERT INTO blue_eel_appointments (sub, relation, email, appointed_by, appointed_at)
           VALUES ('{PAT}', 'domain_expert', 'new@example.com', 'auth0|owner', 9);"
    ));
    open(&db, PAT);
    let kept = db.dump("blue_eel_appointments");
    assert!(kept.contains("new@example.com") && !kept.contains("pat@example.com"));
}

#[test]
fn erasing_leaves_nothing_but_the_history_and_a_hash() {
    let db = a_full_house();
    close(&db, PAT);
    erase(&db, PAT);
    assert!(!is_closed(&db, PAT));
    assert_eq!(names(&db, PAT), Vec::<&str>::new());
    assert_eq!(db.count("blue_eel_learner_programs"), 0);
    // A tracing takes what the checks said of it along.
    assert_eq!(db.count("blue_eel_tracing_scores"), 0);
    let records = db.dump("product_db_deletions");
    assert!(!records.contains(PAT) && records.contains(&deletion::owner_hash(PAT)));
    for e in [
        event::CLOSED,
        rights::event::GUARDIAN_LEFT,
        rights::event::ACCOUNT_DELETED,
    ] {
        assert!(db.events().contains(&e.to_owned()), "{e}");
    }
    // Robin and Lou stay with Sam, with the share Sam approved.
    assert_eq!(db.count("blue_eel_learners"), 2);
    assert_eq!(db.count("blue_eel_access_grants"), 1);
    // The account service may ask twice.
    let mut again = at(&db, NOW + 2 * EIGHT_DAYS);
    again.record_id = "record-3";
    run(again.erase(PAT)).unwrap();
    assert!(!is_closed(&db, PAT));
}

#[test]
fn an_account_never_closed_is_erased_all_the_same() {
    let db = a_full_house();
    erase(&db, PAT);
    assert_eq!(names(&db, PAT), Vec::<&str>::new());
    assert!(!is_closed(&db, PAT));
}

#[test]
fn an_account_with_only_its_own_learners_goes_at_once() {
    let db = Sqlite::with_personas();
    db.batch(&format!(
        "INSERT INTO blue_eel_adults (sub, guardian, educator, blocked, notice, confirmed_at, consent_method, consent_at)
           VALUES ('{PAT}', 1, 0, 0, 1, 5, '', 0);
         INSERT INTO blue_eel_adult_seen (sub, email, seen_at) VALUES ('{PAT}', 'pat@example.com', 5);
         INSERT INTO blue_eel_learners (learner_id, nickname, avatar, consent_level, created_by, created_at, paused)
           VALUES ('kit', 'Kit', 'fox', 0, '{PAT}', 5, 0);
         INSERT INTO blue_eel_guardians (learner_id, guardian_sub, since) VALUES ('kit', '{PAT}', 5);"
    ));
    close(&db, PAT);
    assert_eq!(names(&db, PAT), Vec::<&str>::new());
    // Still refused until they keep the account, which is then empty here.
    assert!(is_closed(&db, PAT));
    open(&db, PAT);
    assert!(!is_closed(&db, PAT));
    assert_eq!(names(&db, PAT), Vec::<&str>::new());
}

#[test]
fn deleting_only_the_blue_eel_data_takes_an_experts_work_too() {
    let db = Sqlite::with_personas();
    expert(&db);
    run(db.write(&expert_rows(PAT))).unwrap();
    assert_eq!(names(&db, PAT), Vec::<&str>::new());
    assert_eq!(db.count("blue_eel_feedback"), 1);
    assert_eq!(db.count("blue_eel_question_answers"), 1);
}

/// Sam's account is closed, with a deletion record of its own.
fn close_sam(db: &Sqlite) {
    run(Closing::new(db, "record-sam", NOW).close(SAM)).unwrap();
}

/// `subs` are Blue Eel's admins.
fn admins(db: &Sqlite, subs: &[&str]) {
    for sub in subs {
        db.batch(&format!(
            "INSERT OR REPLACE INTO blue_eel_appointments (sub, relation, email, appointed_by, appointed_at)
             VALUES ('{sub}', 'admin', '', '{sub}', 5)"
        ));
    }
}

/// The appointments, in the same order whichever was put back last.
fn appointments(db: &Sqlite) -> String {
    let rows = db.dump("blue_eel_appointments");
    let mut rows: Vec<&str> = rows.lines().collect();
    rows.sort_unstable();
    rows.join("\n")
}

#[test]
fn the_only_admin_stays_one_while_their_account_is_closed() {
    let db = a_full_house();
    admins(&db, &[PAT]);
    let before = appointments(&db);
    close(&db, PAT);
    assert!(is_closed(&db, PAT));
    assert_eq!(appointments(&db), before);
    open(&db, PAT);
    assert_eq!(appointments(&db), before);
}

#[test]
fn the_only_admins_erased_account_leaves_a_row_that_names_nobody() {
    for closed_first in [true, false] {
        let db = a_full_house();
        admins(&db, &[PAT]);
        if closed_first {
            close(&db, PAT);
        }
        erase(&db, PAT);
        assert_eq!(names(&db, PAT), Vec::<&str>::new());
        assert_eq!(db.count("blue_eel_appointments"), 1);
        assert!(appointments(&db).contains(NOBODY));
        // Someone who becomes an admin later goes like anyone else.
        admins(&db, &[SAM]);
        close_sam(&db);
        erase(&db, SAM);
        assert_eq!(names(&db, SAM), Vec::<&str>::new());
        assert_eq!(db.count("blue_eel_appointments"), 1);
    }
}

#[test]
fn an_admin_beside_another_goes_like_an_expert() {
    let db = a_full_house();
    admins(&db, &[PAT, SAM]);
    let before = appointments(&db);
    close(&db, PAT);
    assert!(!appointments(&db).contains(PAT));
    // Sam is the only one now, so Sam's row stays.
    close_sam(&db);
    assert!(appointments(&db).contains(SAM));
    open(&db, PAT);
    assert_eq!(appointments(&db), before);
}

#[test]
fn an_admin_who_deletes_only_their_blue_eel_data_is_still_an_admin() {
    for all in [&[PAT][..], &[PAT, SAM][..]] {
        let db = a_full_house();
        admins(&db, all);
        run(db.write(&expert_rows(PAT))).unwrap();
        assert_eq!(appointments(&db).lines().count(), all.len());
        assert!(!appointments(&db).contains("pat@example.com"));
        assert!(!appointments(&db).contains(&format!("{PAT}@example.com")));
    }
}

/// What a restore from before puts back, and what the replay makes of it:
/// the same admins as there are now, and never none.
#[test]
fn a_restore_ends_with_the_same_admins() {
    type Then = fn(&Sqlite);
    let cases: [(&str, Then); 6] = [
        ("the only one closed", |db| {
            run(db.write(&[Delete::rows(&APPOINTMENTS)
                .filter("sub", Op::Eq, SAM)
                .into()]))
            .unwrap();
            close(db, PAT);
        }),
        ("one of two closed", |db| close(db, PAT)),
        ("one of two erased", |db| erase(db, PAT)),
        ("both erased", |db| {
            erase(db, PAT);
            close_sam(db);
            erase(db, SAM);
        }),
        ("one closed, then the other", |db| {
            close_sam(db);
            run(at(db, NOW + 60).close(PAT)).unwrap();
        }),
        ("one closed and kept", |db| {
            close(db, PAT);
            open(db, PAT);
        }),
    ];
    for (what, then) in cases {
        let now = a_full_house();
        admins(&now, &[PAT, SAM]);
        then(&now);
        let restored = a_full_house();
        admins(&restored, &[PAT, SAM]);
        if what == "the only one closed" {
            restored.batch(&format!(
                "DELETE FROM blue_eel_appointments WHERE sub = '{SAM}'"
            ));
        }
        restore(&restored, &now);
        assert_eq!(appointments(&restored), appointments(&now), "{what}");
        assert_eq!(
            restored.count("blue_eel_parked_access"),
            now.count("blue_eel_parked_access"),
            "{what}"
        );
    }
}

#[test]
fn a_restore_keeps_an_admin_who_deleted_only_their_blue_eel_data() {
    let now = a_full_house();
    admins(&now, &[PAT, SAM]);
    now.batch(&format!(
        "INSERT INTO blue_eel_learner_history (id, at, learner_id, actor, event, detail)
         VALUES ('h', {NOW}, '', '{PAT}', 'account_deleted', '')"
    ));
    let restored = a_full_house();
    admins(&restored, &[PAT, SAM]);
    restore(&restored, &now);
    assert_eq!(restored.count("blue_eel_appointments"), 2);
    assert!(!appointments(&restored).contains(&format!("{PAT}@example.com")));
}

/// What `restore/README.md` does: the newer history and the deletion
/// records are put back into the restored database, then the replay runs.
fn restore(before: &Sqlite, now: &Sqlite) {
    for table in ["blue_eel_learner_history", "product_db_deletions"] {
        before.copy(table, now);
    }
    let replay = include_str!("../../restore/replay-deletes.sql");
    before.batch(replay);
    let once = everything(before);
    before.batch(replay);
    assert_eq!(everything(before), once, "running it twice changes nothing");
}

#[test]
fn a_restore_hides_a_deleted_account_again() {
    let now = a_full_house();
    close(&now, PAT);
    let restored = a_full_house();
    restore(&restored, &now);
    assert!(is_closed(&restored, PAT));
    for table in OWNED {
        assert_eq!(
            shown(&restored, table),
            shown(&now, table),
            "{}",
            table.name
        );
    }
    for table in [
        "blue_eel_learners",
        "blue_eel_access_grants",
        "blue_eel_learner_codes",
        "blue_eel_mail_outbox",
        "blue_eel_grant_programs",
        "blue_eel_grant_letters",
        "blue_eel_appointments",
        "blue_eel_flag_users",
        "blue_eel_parked_access",
        "blue_eel_expert_opened",
    ] {
        assert_eq!(restored.count(table), now.count(table), "{table}");
    }
    // And it can still be kept.
    open(&restored, PAT);
    assert_eq!(restored.count("blue_eel_appointments"), 1);
    assert_eq!(shown(&restored, &PROGRAMS), 1);
}

#[test]
fn a_restore_erases_an_erased_account_again() {
    let now = a_full_house();
    close(&now, PAT);
    let hidden = a_full_house();
    close(&hidden, PAT);
    erase(&now, PAT);
    for restored in [a_full_house(), hidden] {
        restore(&restored, &now);
        assert_eq!(names(&restored, PAT), Vec::<&str>::new());
        assert!(!is_closed(&restored, PAT));
    }
}

#[test]
fn a_restore_shows_an_account_kept_since_again() {
    let now = a_full_house();
    close(&now, PAT);
    let restored = a_full_house();
    close(&restored, PAT);
    open(&now, PAT);
    restore(&restored, &now);
    assert!(!is_closed(&restored, PAT));
    for table in OWNED {
        assert_eq!(
            shown(&restored, table),
            shown(&now, table),
            "{}",
            table.name
        );
    }
    assert_eq!(
        restored.dump("blue_eel_appointments"),
        now.dump("blue_eel_appointments")
    );
}

#[test]
fn the_account_service_lists_blue_eel_by_the_name_it_calls_with() {
    let config = include_str!("../../../../auth_sdk/account_worker/wrangler.toml");
    assert!(config.contains(&format!(r#""name":"{PRODUCT}""#)));
    let own = include_str!("../../wrangler.toml");
    assert!(own.contains("binding = \"ACCOUNT\""));
    let audience = own
        .lines()
        .find_map(|l| l.strip_prefix("AUTH0_AUDIENCE = \"")?.strip_suffix('"'))
        .unwrap();
    assert!(config.contains(&format!(r#""audience":"{audience}""#)));
}

#[test]
fn answers_alone_are_enough_to_keep_an_undo() {
    let db = Sqlite::with_personas();
    db.batch(&format!(
        "INSERT INTO blue_eel_adults (sub, guardian, educator, blocked, notice, confirmed_at, consent_method, consent_at)
           VALUES ('{SAM}', 1, 0, 0, 1, 5, '', 0);
         INSERT INTO blue_eel_learners (learner_id, nickname, avatar, consent_level, created_by, created_at, paused)
           VALUES ('robin', 'Robin', 'otter', 0, '{SAM}', 5, 0);
         INSERT INTO blue_eel_guardians (learner_id, guardian_sub, since) VALUES ('robin', '{SAM}', 5);
         INSERT INTO blue_eel_question_answers (id, question_id, choice, body, author_sub, author_name, at)
           VALUES ('a1', 'q', NULL, 'Curves', '{SAM}', 'Sam', 5);"
    ));
    close(&db, SAM);
    assert_eq!(db.count("blue_eel_learners"), 0);
    assert_eq!(shown(&db, &crate::questions::tables::ANSWERS), 0);
    open(&db, SAM);
    assert_eq!(shown(&db, &crate::questions::tables::ANSWERS), 1);
}

/// `0032` on a database the school pages wrote to: what they kept goes, and
/// a learner a guardian claimed stays with them (Jim, 2026-12-30).
#[test]
fn the_migration_deletes_what_schools_kept_and_no_guardians_learner() {
    let db = Sqlite::before_one_to_one();
    db.batch(&format!(
        "INSERT INTO blue_eel_learners (learner_id, nickname, avatar, consent_level, created_by, created_at, paused)
           VALUES ('typed', 'Lou', 'owl', 0, '{TEA}', 5, 0), ('claimed', 'Robin', 'otter', 0, '{TEA}', 5, 0),
                  ('home', 'Kit', 'fox', 0, '{PAT}', 5, 0);
         INSERT INTO blue_eel_guardians (learner_id, guardian_sub, since) VALUES ('claimed', '{PAT}', 5), ('home', '{PAT}', 5);
         INSERT INTO blue_eel_programs (program_id, owner_sub, name, practice, technique, made_at, changed_at)
           VALUES ('p1', '{TEA}', 'Vowels', 'a,e', '', 5, 5);
         INSERT INTO blue_eel_learner_programs (learner_id, program_id, set_by, set_at)
           VALUES ('typed', 'p1', '{TEA}', 5), ('home', 'p1', '{PAT}', 5), ('claimed', 'p1', '{TEA}', 5);
         INSERT INTO blue_eel_access_grants (grant_id, learner_id, grantee_sub, email, kind, scopes, approved_by, approved_at, expires_at, notice)
           VALUES ('g1', 'claimed', '{TEA}', 'tea@example.com', 'educator', 'progress,programs', '{PAT}', 5, 99, 1);
         INSERT INTO blue_eel_schools (school_id, name, made_by, made_at, terms, agreed_at) VALUES ('s1', 'Hill School', '{TEA}', 5, 1, 5);
         INSERT INTO blue_eel_school_educators (school_id, educator_sub, since) VALUES ('s1', '{TEA}', 5);
         INSERT INTO blue_eel_classes (class_id, school_id, name, school_year, made_by, made_at) VALUES ('c1', 's1', 'Room 4', '2026-27', '{TEA}', 5);
         INSERT INTO blue_eel_school_learners (learner_id, class_id, school_id, educator_sub, since, claimed)
           VALUES ('typed', 'c1', 's1', '{TEA}', 5, 0), ('claimed', 'c1', 's1', '{TEA}', 5, 1);
         INSERT INTO blue_eel_class_letters (learner_id, class_id, expression, level, tries, passes, last_at) VALUES ('typed', 'c1', 'a', 'letter', 3, 2, 6);
         INSERT INTO blue_eel_class_picture_codes (class_id, school_id, seed, set_by, set_at) VALUES ('c1', 's1', 'x', '{TEA}', 5);
         INSERT INTO blue_eel_learner_codes (code_hash, kind, learner_id, made_by, expires_at)
           VALUES ('x', 'invite', 'home', '{PAT}', 9), ('y', 'educator', 's1', '{TEA}', 9), ('z', 'claim', 'typed', '{TEA}', 9);
         INSERT INTO blue_eel_flag_states (flag, state, set_by, set_at) VALUES ('school_accounts', 'on', 'auth0|owner', 5), ('learner_sharing', 'on', 'auth0|owner', 5);
         INSERT INTO blue_eel_flag_users (sub, flag, choice, expires_at, set_by, set_at, why)
           VALUES ('{TEA}', 'school_accounts', 'on', NULL, 'auth0|owner', 5, ''), ('{TEA}', 'learner_sharing', 'on', NULL, 'auth0|owner', 5, '');"
    ));
    db.batch(crate::feedback::tests::ONE_TO_ONE);
    for table in [
        "schools",
        "school_educators",
        "classes",
        "school_learners",
        "class_letters",
        "class_picture_codes",
    ] {
        assert_eq!(db.count(&format!("blue_eel_{table}")), 0, "{table}");
    }
    let learners = db.dump("blue_eel_learners");
    assert!(!learners.contains("typed"), "{learners}");
    assert!(learners.contains("claimed") && learners.contains("home"));
    assert_eq!(db.count("blue_eel_guardians"), 2);
    assert_eq!(db.count("blue_eel_programs"), 1, "a teacher's own stay");
    for table in [
        "learner_programs",
        "grant_programs",
        "learner_codes",
        "flag_states",
        "flag_users",
    ] {
        assert_eq!(db.count(&format!("blue_eel_{table}")), 1, "{table}");
    }
    assert_eq!(db.events(), ["learner_deleted", "school_link_ended"]);
}

/// The label an admin gave comes back with the account, without an email.
/// An open request closed with the account, so it and its note don't
/// (standards decision 0056).
#[test]
fn a_label_comes_back_with_the_account_and_a_request_does_not() {
    let db = Sqlite::with_personas();
    db.batch(&format!(
        "INSERT INTO blue_eel_appointments (sub, relation, email, appointed_by, appointed_at, label)
           VALUES ('{PAT}', 'domain_expert', 'pat@example.com', 'auth0|owner', 5, 'Pat, therapist');
         INSERT INTO blue_eel_access_requests (sub, email, requested_at, name)
           VALUES ('{TEA}', 'tea@example.com', {NOW}, 'Ms. Rivera');
         INSERT INTO blue_eel_expert_asks (sub, note, asked_at) VALUES ('{TEA}', 'I teach', {NOW});"
    ));
    let tables = ["blue_eel_appointments", "blue_eel_access_requests"];
    let close_one = |sub: &str, record: &str| {
        run(Closing::new(&db, record, NOW).close(sub)).unwrap();
    };
    close_one(PAT, "record-pat");
    close_one(TEA, "record-tea");
    assert_eq!(tables.map(|t| db.count(t)), [0, 0]);
    let everywhere = || -> String { everything(&db).into_iter().map(|(_, rows)| rows).collect() };
    for gone in ["Ms. Rivera", "I teach", "@example.com"] {
        assert!(!everywhere().contains(gone), "{gone}");
    }
    open(&db, PAT);
    open(&db, TEA);
    assert_eq!(tables.map(|t| db.count(t)), [1, 0]);
    assert!(db.dump("blue_eel_appointments").contains("Pat, therapist"));
    assert!(!everywhere().contains("@example.com"));

    run(db.write(&expert_rows(PAT))).unwrap();
    run(db.write(&expert_rows(TEA))).unwrap();
    assert!(!everywhere().contains("Pat, therapist"));
}

/// What earlier versions set aside may have no label, an email or a request.
/// The appointment comes back without the email, and the request doesn't.
#[test]
fn rows_an_earlier_version_set_aside_come_back_without_an_email() {
    let db = Sqlite::with_personas();
    close(&db, PAT);
    db.batch(&format!(
        r#"INSERT INTO blue_eel_parked_access (id, sub, row) VALUES ('old', '{PAT}',
           '{{"kind":"appointment","relation":"domain_expert","email":"pat@example.com","appointed_by":"auth0|owner","appointed_at":5}}'),
           ('asked', '{PAT}', '{{"kind":"request","name":"Pat","email":"pat@example.com","requested_at":5}}');"#
    ));
    open(&db, PAT);
    assert!(db.dump("blue_eel_appointments").contains("domain_expert"));
    assert_eq!(db.count("blue_eel_access_requests"), 0);
    let left: String = everything(&db).into_iter().map(|(_, rows)| rows).collect();
    assert!(!left.contains("@example.com"), "{left}");
}

/// Zero downtime: until every server runs this version, one from before
/// still reads what it sets aside, and needs an `email` there.
#[test]
fn the_version_before_reads_what_is_set_aside() {
    let db = a_full_house();
    close(&db, PAT);
    let kept = "SELECT COUNT(*) FROM blue_eel_parked_access
        WHERE row ->> 'kind' = 'appointment' AND row ->> 'email' = ''";
    assert_eq!(db.query_i64(kept), 1);
}
