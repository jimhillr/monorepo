//! The copy an adult saves before a delete, on `SQLite`, through the
//! guardian route: it holds everything of theirs the delete takes.

use base64::Engine;
use product_db::Column;

use super::*;
use crate::access::tests::{NOW, run};
use crate::closing::expert_rows;
use crate::closing::tables::OWNED;
use crate::closing::tests::{PAT, TEA, a_full_house};
use crate::feedback::tests::Sqlite;
use crate::guardians::consent::Consent;
use crate::guardians::tables::{ADULTS, GUARDIANS};
use crate::guardians::wire::ExportFile;
use crate::guardians::{Request, handle};

/// The text of the zip `sub` saves of everything, stored uncompressed.
fn saved(db: &Sqlite, sub: &str) -> String {
    let consent = Consent::committed().unwrap();
    let request = Request {
        sub,
        verified: true,
        method: "POST",
        body: r#"{"action":"export"}"#,
        now: NOW,
        country: Some("US"),
        random: &[5; 32],
    };
    let answer = run(handle(db, db, &consent, request));
    assert_eq!(answer.status, 200, "{}", answer.body);
    let file: ExportFile = serde_json::from_str(&answer.body).unwrap();
    let zip = base64::engine::general_purpose::STANDARD
        .decode(file.zip_base64)
        .unwrap();
    String::from_utf8_lossy(&zip).into_owned()
}

#[test]
fn an_adults_copy_holds_everything_of_theirs_a_delete_takes() {
    let db = a_full_house();
    let (lists, files) = run(of(&db, PAT)).unwrap();
    // No list is empty for somebody who has one of everything, but the
    // requests: the full house has none waiting.
    for part in &PARTS {
        let empty = lists[part.name].as_array().is_none_or(Vec::is_empty);
        let none_there = [
            "blue_eel_access_requests",
            "blue_eel_grant_requests",
            "blue_eel_consent_forms",
        ];
        assert_eq!(
            empty,
            none_there.contains(&part.table.name),
            "{}",
            part.name
        );
    }
    assert_eq!(files.len(), 1);
    assert_eq!(files[0].0, "tracings/a-t1.json");
    let text = saved(&db, PAT);
    for words in [
        "Vowels",
        "Too short",
        "Curves",
        "domain_expert",
        "tries it",
        "Kit",
    ] {
        assert!(text.contains(words), "{words} is missing");
    }
    // Neither what others wrote, a shared learner, nor who others are.
    for words in [
        "Too tall",
        "Points",
        "Ana",
        "Lou",
        TEA,
        "auth0|owner",
        "auth0|sam",
    ] {
        assert!(!text.contains(words), "{words} is in it");
    }
}

/// A new table that keeps something of an adult's own fails here until the
/// copy has it.
#[test]
fn every_table_a_delete_takes_from_an_adult_is_in_their_copy() {
    // In `account.json` as `adult`, and as each learner's own file.
    let elsewhere = [ADULTS.name, GUARDIANS.name];
    let copied: Vec<&str> = PARTS
        .iter()
        .map(|p| p.table.name)
        .chain(elsewhere)
        .collect();
    for table in OWNED {
        assert!(copied.contains(&table.name), "{} isn't copied", table.name);
    }
    for write in expert_rows(PAT) {
        let sql = format!("{write:?}");
        assert!(copied.iter().any(|t| sql.contains(t)), "not copied: {sql}");
    }
}

/// Every column of an adult's own tables is in the copy, or here because it
/// is an ID that says nothing to them or somebody else's account.
#[test]
fn a_column_is_left_out_only_for_a_reason() {
    const IDS: [&str; 6] = [
        "learner_id",
        "grant_id",
        "request_id",
        "program_id",
        "form_id",
        "mail_id",
    ];
    // The guardians are other adults, the file is its own entry in the zip
    // (a form's is the guardian's), and a notice's version is in `adult`.
    const OTHERS: [&str; 7] = [
        "appointed_by",
        "approved_by",
        "guardian_sub",
        "set_by",
        "file",
        "form",
        "notice",
    ];
    // The replies' own IDs name nothing else.
    const REPLIES: [&str; 2] = ["blue_eel_feedback_replies", "blue_eel_question_replies"];
    // Never read any more, and empty in every new row (standards decision
    // 0056). An older row holds the email they sign in with until
    // `sparkhill/issues/blue-eel-emails-3-remove.md` drops the column.
    const NO_EMAIL: [&str; 3] = [
        "blue_eel_appointments",
        "blue_eel_access_grants",
        "blue_eel_adult_seen",
    ];
    for part in &PARTS {
        let unread = |c: &Column| c.name == "email" && NO_EMAIL.contains(&part.table.name);
        let left_out = |c: &&Column| {
            !part.columns.contains(&c.name)
                && !["sub", "grantee_sub", "asked_by", "to_sub"].contains(&c.name)
                && c.name != part.owner
                && !IDS.contains(&c.name)
                && !OTHERS.contains(&c.name)
                && !unread(c)
                && !(c.name == "id" && REPLIES.contains(&part.table.name))
        };
        let forgotten: Vec<&str> = part
            .table
            .columns
            .iter()
            .filter(left_out)
            .map(|c| c.name)
            .collect();
        assert_eq!(forgotten, Vec::<&str>::new(), "{}", part.name);
    }
}

#[test]
fn an_educator_and_somebody_new_save_a_copy_but_only_a_guardian_a_learners() {
    let db = a_full_house();
    let text = saved(&db, TEA);
    assert!(text.contains("shares_with_you"));
    // What the grant's row held from before isn't read.
    assert!(!text.contains("tea@example.com"));
    // The shared learner's practice is their guardian's to save.
    assert!(!text.contains("Robin") && !text.contains("learners/robin"));
    // An expert may never have answered the adult question.
    assert!(saved(&db, "auth0|new").contains("\"adult\": null"));
    let consent = Consent::committed().unwrap();
    let request = Request {
        sub: TEA,
        verified: true,
        method: "POST",
        body: r#"{"action":"export","learner":"robin"}"#,
        now: NOW,
        country: Some("US"),
        random: &[5; 32],
    };
    assert_eq!(run(handle(&db, &db, &consent, request)).status, 403);
}

#[test]
fn a_copy_too_big_for_the_worker_says_what_it_left_out() {
    let db = a_full_house();
    let file = "x".repeat(64 * 1024);
    for n in 0..130 {
        db.batch(&format!(
            "INSERT INTO blue_eel_tracings (id, version, aligned, expression, technique, label, file, uploaded_by, at, state)
               VALUES ('big{n:03}', 'v2', 0, 'b', 'Tracing', 'right', '{file}', '{PAT}', 9, 'new');"
        ));
    }
    let (lists, files) = run(of(&db, PAT)).unwrap();
    assert_eq!(lists["tracings"].as_array().map(Vec::len), Some(131));
    let left_out = lists["tracings_without_their_file"].as_u64().unwrap();
    assert_eq!(files.len() + usize::try_from(left_out).unwrap(), 131);
    assert!(left_out > 0);
}
