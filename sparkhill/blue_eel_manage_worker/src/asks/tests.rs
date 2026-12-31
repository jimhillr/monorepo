//! Asking to join, on the memory access store and SQLite.

use auth_sdk_access_ui::server;
use auth_sdk_authz::access::{Access, MemoryStore};
use auth_sdk_token_check::User;

use auth_sdk_access_ui::wire::AccessPage;

use super::wire::{Action, DECLINED_SECS, MAX_NOTE, MyRequest};
use super::{AGREE_FIRST, EMPTY_NOTE, LONG_NOTE, agreed, answer, note, tables, with_notes};
use crate::access::load;
use crate::access::tests::{ADMIN, NOW, run, with_expert};
use crate::agreements::tests::expert;
use crate::feedback::tests::Sqlite;

fn user(sub: &str) -> User {
    User {
        sub: sub.into(),
        email: Some(format!("{}@example.com", &sub[6..])),
    }
}

fn call(
    access: &Access<MemoryStore>,
    db: &Sqlite,
    who: &User,
    action: Option<&Action>,
    now: u64,
) -> (u16, String) {
    let (method, body) = match action {
        Some(action) => ("POST", serde_json::to_string(action).unwrap()),
        None => ("GET", String::new()),
    };
    let reply = run(answer(who, access, Some(db), method, &body, now));
    (reply.status, reply.body)
}

fn mine(access: &Access<MemoryStore>, db: &Sqlite, sub: &str, now: u64) -> MyRequest {
    let (status, body) = call(access, db, &user(sub), None, now);
    assert_eq!(status, 200, "{body}");
    serde_json::from_str(&body).unwrap()
}

fn ask(note: &str) -> Action {
    Action::Ask {
        note: note.into(),
        name: String::new(),
    }
}

/// The admin presses a button on the access page.
fn admin(access: &Access<MemoryStore>, db: &Sqlite, body: &str, now: u64) {
    let reply = run(server::handle(access, "auth0|owner", "POST", body, now));
    assert_eq!(reply.status, 200, "{}", reply.body);
    run(super::after_admin(Some(db), body, now));
}

/// The admin's access page, with the notes.
fn page(access: &Access<MemoryStore>, db: &Sqlite, actor: &str, now: u64) -> (u16, String) {
    let reply = run(server::handle(access, actor, "GET", "", now));
    let reply = run(with_notes(Some(db), reply));
    (reply.status, reply.body)
}

#[test]
fn someone_who_never_asked_has_no_request() {
    let access = load(ADMIN, MemoryStore::moving()).unwrap();
    let db = Sqlite::new();
    assert_eq!(mine(&access, &db, "auth0|pat", NOW), MyRequest::None);
}

#[test]
fn asking_waits_with_the_note_and_the_admin_reads_it_beside_the_request() {
    let access = load(ADMIN, MemoryStore::moving()).unwrap();
    let db = Sqlite::new();
    let (status, body) = call(
        &access,
        &db,
        &user("auth0|pat"),
        Some(&ask("  I teach phonics to five-year-olds.\u{7}  ")),
        NOW,
    );
    assert_eq!(status, 200, "{body}");
    assert_eq!(
        serde_json::from_str::<MyRequest>(&body).unwrap(),
        MyRequest::Waiting {
            asked_at: NOW,
            note: "I teach phonics to five-year-olds.".into()
        }
    );
    let (status, body) = page(&access, &db, "auth0|owner", NOW + 5);
    assert_eq!(status, 200, "{body}");
    let page_now: AccessPage = serde_json::from_str(&body).unwrap();
    assert_eq!(page_now.requests.len(), 1);
    assert_eq!(page_now.requests[0].email, "pat@example.com");
    assert_eq!(
        page_now.requests[0].note,
        "I teach phonics to five-year-olds."
    );
    // Nobody but the admin sees who is asking, notes or not.
    let (status, body) = page(&access, &db, "auth0|pat", NOW);
    assert_eq!(status, 403);
    assert!(!body.contains("phonics"));
}

#[test]
fn a_decline_says_not_this_time_for_thirty_days_and_drops_the_note() {
    let access = load(ADMIN, MemoryStore::moving()).unwrap();
    let db = Sqlite::new();
    call(&access, &db, &user("auth0|pat"), Some(&ask("Hi")), NOW);
    admin(
        &access,
        &db,
        r#"{"action":"decline","sub":"auth0|pat"}"#,
        NOW + 60,
    );
    assert_eq!(
        mine(&access, &db, "auth0|pat", NOW + 120),
        MyRequest::Declined {
            declined_at: NOW + 60
        }
    );
    assert!(!db.dump(tables::ASKS.name).contains("Hi"));
    // Their next sign-in opens the page that says so.
    let me = run(crate::account::answer(
        &user("auth0|pat"),
        &access,
        Some(&db),
        NOW + 120,
    ));
    assert!(me.body.contains(r#""my_expert_declined":"#), "{}", me.body);
    assert_eq!(
        mine(&access, &db, "auth0|pat", NOW + 61 + DECLINED_SECS),
        MyRequest::None
    );
    // They may ask again, and the request waits once more.
    call(
        &access,
        &db,
        &user("auth0|pat"),
        Some(&ask("Again")),
        NOW + 200,
    );
    assert!(matches!(
        mine(&access, &db, "auth0|pat", NOW + 300),
        MyRequest::Waiting { .. }
    ));
}

#[test]
fn once_approved_the_agreement_comes_before_any_learner() {
    let access = load(ADMIN, MemoryStore::moving()).unwrap();
    let db = Sqlite::new();
    call(
        &access,
        &db,
        &user("auth0|pat"),
        Some(&ask("Reading specialist")),
        NOW,
    );
    admin(
        &access,
        &db,
        r#"{"action":"approve","sub":"auth0|pat","relation":"domain_expert"}"#,
        NOW + 60,
    );
    assert_eq!(
        mine(&access, &db, "auth0|pat", NOW + 120),
        MyRequest::Approved { agreed: false }
    );
    assert!(!db.dump(tables::ASKS.name).contains("Reading specialist"));
    assert!(!run(agreed(&access, &db, "auth0|pat")).unwrap());
    let (status, body) = call(
        &access,
        &db,
        &user("auth0|pat"),
        Some(&Action::Agree { version: expert() }),
        NOW + 180,
    );
    assert_eq!(status, 200, "{body}");
    assert_eq!(
        serde_json::from_str::<MyRequest>(&body).unwrap(),
        MyRequest::Approved { agreed: true }
    );
    assert!(run(agreed(&access, &db, "auth0|pat")).unwrap());
}

#[test]
fn an_expert_appointed_before_notes_still_agrees_first_and_the_admin_never_does() {
    let access = with_expert();
    let db = Sqlite::new();
    assert_eq!(
        mine(&access, &db, "auth0|expert", NOW),
        MyRequest::Approved { agreed: false }
    );
    assert!(!run(agreed(&access, &db, "auth0|expert")).unwrap());
    assert!(run(agreed(&access, &db, "auth0|owner")).unwrap());
    assert_eq!(
        mine(&access, &db, "auth0|owner", NOW),
        MyRequest::Approved { agreed: true }
    );
}

#[test]
fn only_an_expert_can_agree_and_nobody_appointed_asks() {
    let access = with_expert();
    let db = Sqlite::new();
    let (status, body) = call(
        &access,
        &db,
        &user("auth0|pat"),
        Some(&Action::Agree { version: expert() }),
        NOW,
    );
    assert_eq!(status, 403);
    assert!(!body.contains(AGREE_FIRST));
    let (status, body) = call(&access, &db, &user("auth0|expert"), Some(&ask("me")), NOW);
    assert_eq!(status, 409, "{body}");
}

#[test]
fn bad_notes_say_what_to_fix_and_keep_nothing() {
    let access = load(ADMIN, MemoryStore::moving()).unwrap();
    let db = Sqlite::new();
    for (text, says) in [
        ("   ", EMPTY_NOTE),
        (&"a".repeat(MAX_NOTE + 1)[..], LONG_NOTE),
    ] {
        let (status, body) = call(&access, &db, &user("auth0|pat"), Some(&ask(text)), NOW);
        assert_eq!(status, 400);
        assert!(body.contains(says), "{body}");
    }
    assert_eq!(mine(&access, &db, "auth0|pat", NOW), MyRequest::None);
    assert_eq!(db.count(tables::ASKS.name), 0);
    assert_eq!(note("line one\nline two").unwrap(), "line one\nline two");
}

#[test]
fn without_a_verified_email_nothing_is_asked() {
    let access = load(ADMIN, MemoryStore::moving()).unwrap();
    let db = Sqlite::new();
    let nobody = User {
        sub: "auth0|anon".into(),
        email: None,
    };
    let (status, body) = call(&access, &db, &nobody, Some(&ask("Hi")), NOW);
    assert_eq!(status, 400);
    assert!(body.contains("verified email"), "{body}");
    assert_eq!(db.count(tables::ASKS.name), 0);
}

#[test]
fn old_requests_are_deleted_with_the_next_one() {
    let access = load(ADMIN, MemoryStore::moving()).unwrap();
    let db = Sqlite::new();
    call(&access, &db, &user("auth0|old"), Some(&ask("Old")), NOW);
    call(
        &access,
        &db,
        &user("auth0|new"),
        Some(&ask("New")),
        NOW + DECLINED_SECS + 10,
    );
    let rows = db.dump(tables::ASKS.name);
    assert!(!rows.contains("Old"), "{rows}");
    assert!(rows.contains("New"), "{rows}");
}

#[test]
fn without_the_database_it_is_a_503() {
    let access = load(ADMIN, MemoryStore::moving()).unwrap();
    let none: Option<&Sqlite> = None;
    let reply = run(answer(&user("auth0|pat"), &access, none, "GET", "", NOW));
    assert_eq!(reply.status, 503);
}

/// PID-103: the name and email are on the request until it is approved,
/// declined, withdrawn or 30 days old, and then its row is gone.
#[test]
fn a_request_keeps_the_name_and_email_only_while_it_waits() {
    use auth_sdk_authz::access::AccessStore;
    let pat = "auth0|pat";
    let waiting = || {
        let access = load(ADMIN, MemoryStore::moving()).unwrap();
        let db = Sqlite::new();
        let ask = Action::Ask {
            note: "Hi".into(),
            name: " Pat, reading teacher ".into(),
        };
        let (status, body) = call(&access, &db, &user(pat), Some(&ask), NOW);
        assert_eq!(status, 200, "{body}");
        // The admin sees both, and the note.
        let (_, body) = page(&access, &db, "auth0|owner", NOW);
        let asked: AccessPage = serde_json::from_str(&body).unwrap();
        assert_eq!(
            asked.requests[0].name.as_deref(),
            Some("Pat, reading teacher")
        );
        assert_eq!(asked.requests[0].email, "pat@example.com");
        (access, db)
    };
    let left = |access: &Access<MemoryStore>| run(access.store().requests()).unwrap().len();

    let (access, db) = waiting();
    let approve =
        r#"{"action":"approve","sub":"auth0|pat","relation":"domain_expert","label":"Pat R."}"#;
    admin(&access, &db, approve, NOW + 1);
    assert_eq!(left(&access), 0);
    let kept = run(access.store().appointment(pat)).unwrap().unwrap();
    assert_eq!(kept.label.as_deref(), Some("Pat R."));
    // The version before still reads it (blue-eel-emails-2-stop.md).
    assert_eq!(kept.email.as_deref(), Some("pat@example.com"));

    let (access, db) = waiting();
    admin(
        &access,
        &db,
        r#"{"action":"decline","sub":"auth0|pat"}"#,
        NOW + 1,
    );
    assert_eq!(left(&access), 0);

    let (access, db) = waiting();
    let stale = NOW + auth_sdk_authz::access::STALE_REQUEST_SECS;
    page(&access, &db, "auth0|owner", stale);
    assert_eq!(left(&access), 1);
    page(&access, &db, "auth0|owner", stale + 1);
    assert_eq!(left(&access), 0);

    // An email is no name.
    let access = load(ADMIN, MemoryStore::moving()).unwrap();
    let ask = Action::Ask {
        note: "Hi".into(),
        name: "pat@example.com".into(),
    };
    let (status, _) = call(&access, &Sqlite::new(), &user(pat), Some(&ask), NOW);
    assert_eq!((status, left(&access)), (400, 0));
}
