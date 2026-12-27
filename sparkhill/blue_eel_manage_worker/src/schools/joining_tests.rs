//! Joining a learner by code on `SQLite` (the engine D1 runs), two people
//! at the same moment included.

use std::cell::Cell;

use product_db::{Error, Select, Write};
use serde::de::DeserializeOwned;

use super::tests::{PAT, TEA, a_class, claim, claim_code, confirm, guardian_post, send};
use super::wire::{SchoolsAction, SchoolsPage};
use crate::access::tests::{NOW, run};
use crate::feedback::store::FeedbackDb as Db;
use crate::feedback::tests::Sqlite;
use crate::guardians::consent::Consent;
use crate::guardians::wire::GuardianPage;
use crate::guardians::{Request, handle};

const SAM: &str = "auth0|sam";
const LEE: &str = "auth0|lee";

/// A database where `other` joins with `code` after the caller's reads and
/// just before their first write.
struct Meanwhile<'a> {
    db: &'a Sqlite,
    other: &'a str,
    code: &'a str,
    joined: Cell<bool>,
}

impl Db for Meanwhile<'_> {
    async fn all<T: DeserializeOwned>(&self, query: &Select) -> Result<Vec<T>, Error> {
        self.db.all(query).await
    }

    async fn write(&self, writes: &[Write]) -> Result<(), Error> {
        if !self.joined.replace(true) {
            let (status, body) = accept_code(self.db, self.other, self.code);
            assert_eq!(status, 200, "{body}");
        }
        self.db.write(writes).await
    }
}

fn act<D: Db>(db: &D, sub: &str, body: &str, seed: u8) -> (u16, String) {
    let request = Request {
        sub,
        verified: true,
        method: "POST",
        body,
        // Each seed its own second, as each code has its own history row.
        now: NOW + u64::from(seed),
        country: Some("US"),
        random: &[seed; 32],
    };
    let answer = run(handle(db, db, &Consent::committed().unwrap(), request));
    (answer.status, answer.body)
}

fn accept_code<D: Db>(db: &D, sub: &str, code: &str) -> (u16, String) {
    let body = format!(r#"{{"action":"accept_invite","code":"{code}"}}"#);
    act(db, sub, &body, 1)
}

/// `sub`'s invite for `learner`, a different code for each `seed`.
fn invite(db: &Sqlite, sub: &str, learner: &str, seed: u8) -> String {
    let body = format!(r#"{{"action":"invite_guardian","learner":"{learner}"}}"#);
    let (status, body) = act(db, sub, &body, seed);
    assert_eq!(status, 200, "{body}");
    let page: GuardianPage = serde_json::from_str(&body).unwrap();
    page.code.unwrap().code
}

/// Another claim code for `learner` than [`claim_code`]'s.
fn second_claim_code(db: &Sqlite, learner: &str) -> String {
    let action = SchoolsAction::ClaimCode {
        learner: learner.to_owned(),
    };
    let (status, body) = send(db, TEA, Some(&action), NOW + 7, 7);
    assert_eq!(status, 200, "{body}");
    let page: SchoolsPage = serde_json::from_str(&body).unwrap();
    page.code.unwrap().code
}

/// `first` and `second` accept at the same moment; `first` is saved first.
fn at_once(db: &Sqlite, first: (&str, &str), second: (&str, &str)) -> (u16, String) {
    let meanwhile = Meanwhile {
        db,
        other: first.0,
        code: first.1,
        joined: Cell::new(false),
    };
    accept_code(&meanwhile, second.0, second.1)
}

fn guardians(db: &Sqlite) -> String {
    db.dump("blue_eel_guardians")
}

#[test]
fn a_learner_with_a_guardian_gets_another_only_by_that_guardians_invite() {
    let db = Sqlite::new();
    let (_, _, robin) = a_class(&db);
    let early = second_claim_code(&db, &robin);
    let page = claim(&db, &claim_code(&db, &robin).code);
    assert_eq!(page.learners[0].id, robin);
    // Every claim code went with the first join, and no new one is made.
    assert_eq!(db.count("blue_eel_learner_codes"), 0);
    let ask = SchoolsAction::ClaimCode {
        learner: robin.clone(),
    };
    let (status, body) = send(&db, TEA, Some(&ask), NOW, 8);
    assert_eq!(status, 400, "{body}");
    assert!(body.contains("only they can invite another"), "{body}");
    confirm(&db, SAM, "guardian");
    assert_eq!(accept_code(&db, SAM, &early).0, 404);
    // Their guardian's invite works.
    let (status, body) = accept_code(&db, SAM, &invite(&db, PAT, &robin, 9));
    assert_eq!(status, 200, "{body}");
    assert_eq!(db.count("blue_eel_guardians"), 2);
}

#[test]
fn a_claim_code_kept_past_the_first_guardian_opens_nothing() {
    let db = Sqlite::new();
    let (_, _, robin) = a_class(&db);
    let code = claim_code(&db, &robin).code;
    // A guardian who got there with the code still in the table.
    db.write_sql(&format!(
        "INSERT INTO blue_eel_guardians (learner_id, guardian_sub, since)
         VALUES ('{robin}', '{PAT}', 1)"
    ));
    let ask = format!(r#"{{"code":"{code}"}}"#);
    let preview = run(crate::guardians::join::preview(Some(&db), &ask, NOW, true));
    assert_eq!(preview.status, 404, "{}", preview.body);
    confirm(&db, SAM, "guardian");
    assert_eq!(accept_code(&db, SAM, &code).0, 404);
    assert!(!guardians(&db).contains(SAM));
}

#[test]
fn an_invite_ends_when_its_maker_no_longer_looks_after_the_learner() {
    let db = Sqlite::new();
    let (_, _, robin) = a_class(&db);
    claim(&db, &claim_code(&db, &robin).code);
    let code = invite(&db, PAT, &robin, 9);
    db.write_sql(&format!(
        "UPDATE blue_eel_guardians SET guardian_sub = '{LEE}' WHERE learner_id = '{robin}'"
    ));
    confirm(&db, SAM, "guardian");
    assert_eq!(accept_code(&db, SAM, &code).0, 404);
}

#[test]
fn one_code_adds_one_guardian_when_two_people_use_it_at_once() {
    for invited in [false, true] {
        let db = Sqlite::new();
        let (_, _, robin) = a_class(&db);
        let mut code = claim_code(&db, &robin).code;
        if invited {
            claim(&db, &code);
            code = invite(&db, PAT, &robin, 9);
        }
        confirm(&db, SAM, "guardian");
        confirm(&db, LEE, "guardian");
        let before = db.count("blue_eel_guardians");
        let (status, body) = at_once(&db, (SAM, &code), (LEE, &code));
        assert_eq!(status, 404, "invited {invited}: {body}");
        assert_eq!(db.count("blue_eel_guardians"), before + 1);
        let now = guardians(&db);
        assert!(now.contains(SAM) && !now.contains(LEE), "{now}");
    }
}

#[test]
fn two_claim_codes_used_at_once_add_one_guardian() {
    let db = Sqlite::new();
    let (_, _, robin) = a_class(&db);
    let (one, two) = (claim_code(&db, &robin).code, second_claim_code(&db, &robin));
    confirm(&db, SAM, "guardian");
    confirm(&db, LEE, "guardian");
    let (status, body) = at_once(&db, (SAM, &one), (LEE, &two));
    assert_eq!(status, 404, "{body}");
    assert_eq!(db.count("blue_eel_guardians"), 1);
}

#[test]
fn two_invites_used_at_once_add_one_guardian() {
    let db = Sqlite::new();
    let (_, _, robin) = a_class(&db);
    claim(&db, &claim_code(&db, &robin).code);
    let (one, two) = (invite(&db, PAT, &robin, 9), invite(&db, PAT, &robin, 10));
    confirm(&db, SAM, "guardian");
    confirm(&db, LEE, "guardian");
    let (status, body) = at_once(&db, (SAM, &one), (LEE, &two));
    assert_eq!(status, 400, "{body}");
    assert!(body.contains("up to 2 guardians"), "{body}");
    assert_eq!(db.count("blue_eel_guardians"), 2);
}

#[test]
fn a_guardian_can_be_invited_again_after_one_leaves() {
    let db = Sqlite::new();
    let (_, _, robin) = a_class(&db);
    claim(&db, &claim_code(&db, &robin).code);
    for (sub, seed) in [(SAM, 9), (LEE, 10)] {
        confirm(&db, sub, "guardian");
        let (status, body) = accept_code(&db, sub, &invite(&db, PAT, &robin, seed));
        assert_eq!(status, 200, "{sub}: {body}");
        assert!(guardians(&db).contains(sub));
        let left = guardian_post(&db, sub, r#"{"action":"delete_account"}"#, 1);
        assert_eq!(left.0, 200, "{}", left.1);
    }
    assert_eq!(db.count("blue_eel_guardians"), 1);
}
