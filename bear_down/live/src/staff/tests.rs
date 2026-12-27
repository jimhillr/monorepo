//! The admin's routes on the memory stores.

use std::future::Future;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

use auth_sdk_authz::access::MemoryStore;
use auth_sdk_authz::flags::MemoryFlagStore;
use rusqlite::Connection;
use serde_json::{Value, json};

use super::*;

/// 2026-12-24T00:00:00Z.
const NOW: u64 = 1_798_070_400;

/// Runs a future on the memory stores, which never wait.
fn run<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    match future
        .as_mut()
        .poll(&mut Context::from_waker(Waker::noop()))
    {
        Poll::Ready(out) => out,
        Poll::Pending => panic!("the memory stores never wait"),
    }
}

fn user(name: &str) -> User {
    User {
        sub: format!("auth0|{name}"),
        email: Some(format!("{name}@example.com")),
    }
}

/// The owner's email, as the Worker secret holds it.
const BOSS: &str = "boss@example.com";

fn caller(user: &User) -> Caller<'_> {
    Caller { user, owner: BOSS }
}

/// Bear Down's access and flags, over memory stores.
struct App {
    access: Access<MemoryStore>,
    flags: FlagService<MemoryFlagStore>,
}

impl App {
    /// With no admin yet, as it first deploys.
    fn new() -> Self {
        Self {
            access: access(MemoryStore::new()).unwrap(),
            flags: flag_service(MemoryFlagStore::new()).unwrap(),
        }
    }

    fn call(&self, page: Page, who: &str, method: &str, body: &str) -> Reply {
        let user = user(who);
        if let Err(refusal) = run(welcome(&self.access, caller(&user), NOW)) {
            return refusal;
        }
        run(answer(
            page,
            caller(&user),
            &self.access,
            &self.flags,
            method,
            body,
            NOW,
        ))
    }

    /// The caller's `runway_bar` choice from `GET /v1/flags`.
    fn bar(&self, who: Option<&str>) -> Value {
        let sub = who.map(|w| user(w).sub);
        let body = run(caller_flags(Some(&self.flags), sub.as_deref(), NOW));
        parsed(&body)["flags"]["runway_bar"].clone()
    }
}

fn parsed(body: &str) -> Value {
    serde_json::from_str(body).unwrap()
}

#[test]
fn only_these_paths_are_pages() {
    assert_eq!(Page::at("/api/me"), Some(Page::Me));
    assert_eq!(Page::at("/api/access"), Some(Page::Access));
    assert_eq!(Page::at("/api/access/request"), Some(Page::Request));
    assert_eq!(Page::at("/api/access/owner"), Some(Page::Owner));
    assert_eq!(Page::at("/api/flags"), Some(Page::Flags));
    assert_eq!(Page::at("/api/personas"), None);
}

#[test]
fn with_no_admin_everyone_is_refused() {
    let app = App::new();
    let me = app.call(Page::Me, "someone", "GET", "");
    assert_eq!(me.status, 200);
    let me = parsed(&me.body);
    assert_eq!(me["appoint"], false);
    assert_eq!(me["tester"], false);
    assert_eq!(me["waiting"], Value::Null);
    for page in [Page::Access, Page::Flags] {
        for method in ["GET", "POST"] {
            assert_eq!(app.call(page, "someone", method, "{}").status, 403);
        }
    }
}

#[test]
fn the_first_admin_gets_in_and_nobody_after_them() {
    let app = App::new();
    let me = parsed(&app.call(Page::Me, "boss", "GET", "").body);
    assert_eq!(me["appoint"], true);
    assert_eq!(me["waiting"], 0);
    assert_eq!(app.call(Page::Access, "boss", "GET", "").status, 200);

    // Once there is an admin, the secret makes nobody else one.
    let tess = user("tess");
    let late = Caller {
        user: &tess,
        owner: "tess@example.com",
    };
    let late = run(welcome(&app.access, late, NOW));
    assert_eq!(late.unwrap(), Bootstrap::Nobody);
    assert!(run(app.access.may_appoint("auth0|tess")).is_err());
}

#[test]
fn only_the_owners_verified_email_becomes_the_first_admin() {
    let app = App::new();
    let (boss, tess) = (user("boss"), user("tess"));
    let unverified = User {
        email: None,
        ..user("boss")
    };
    for (owner, user, done) in [
        ("", &boss, Bootstrap::Nobody),
        (BOSS, &unverified, Bootstrap::Nobody),
        (BOSS, &tess, Bootstrap::Nobody),
        ("auth0|boss", &boss, Bootstrap::NotAnEmail),
    ] {
        let caller = Caller { user, owner };
        assert_eq!(run(welcome(&app.access, caller, NOW)).unwrap(), done);
        assert!(run(app.access.may_appoint(&user.sub)).is_err());
    }
}

#[test]
fn the_owner_gets_back_in_with_a_new_account_and_nobody_else_does() {
    let app = App::new();
    app.call(Page::Me, "boss", "GET", "");
    // The boss's first account is lost; the new one has the same email.
    let again = User {
        sub: "google-oauth2|boss".to_owned(),
        ..user("boss")
    };
    let press = |user: &User, method: &str| {
        let (access, flags) = (&app.access, &app.flags);
        let visit = run(welcome(access, caller(user), NOW));
        assert_eq!(visit.unwrap(), Bootstrap::Nobody);
        run(answer(
            Page::Owner,
            caller(user),
            access,
            flags,
            method,
            "",
            NOW,
        ))
    };
    let tess = user("tess");
    assert_eq!(parsed(&press(&tess, "GET").body)["may_become_admin"], false);
    assert_eq!(press(&tess, "POST").status, 403);
    assert!(run(app.access.may_appoint(&tess.sub)).is_err());

    assert_eq!(parsed(&press(&again, "GET").body)["may_become_admin"], true);
    assert!(run(app.access.may_appoint(&again.sub)).is_err());
    assert_eq!(press(&again, "POST").status, 200);
    assert!(run(app.access.may_appoint(&again.sub)).is_ok());
}

/// `body` as the admin, who must be let.
fn as_admin(app: &App, page: Page, body: &Value) {
    let reply = app.call(page, "boss", "POST", &body.to_string());
    assert_eq!(reply.status, 200, "{}", reply.body);
}

#[test]
fn a_stranger_and_a_tester_get_nothing_from_the_admins_routes() {
    let app = App::new();
    app.call(Page::Me, "boss", "GET", "");
    assert_eq!(app.call(Page::Request, "tess", "POST", "").status, 200);
    let approve = json!({"action": "approve", "sub": "auth0|tess", "relation": "tester"});
    as_admin(&app, Page::Access, &approve);
    let me = parsed(&app.call(Page::Me, "tess", "GET", "").body);
    assert_eq!(me["tester"], true);
    assert_eq!(me["appoint"], false);
    assert_eq!(me["waiting"], Value::Null);

    let on = json!({"action": "set_for", "sub": "auth0|tess", "flag": "runway_bar",
        "choice": "on", "why": "to try it", "ends_at": null});
    let make = json!({"action": "make_admin", "sub": "auth0|tess"});
    for who in ["stranger", "tess"] {
        for (page, body) in [(Page::Access, &make), (Page::Flags, &on)] {
            for (method, body) in [("GET", String::new()), ("POST", body.to_string())] {
                let reply = app.call(page, who, method, &body);
                assert_eq!(reply.status, 403, "{who} {page:?} {method}");
                assert!(!reply.body.contains('@'), "{}", reply.body);
            }
        }
    }
    assert_eq!(app.bar(Some("tess")), "off");
}

#[test]
fn a_flag_can_be_on_for_one_person() {
    let app = App::new();
    app.call(Page::Me, "boss", "GET", "");
    app.call(Page::Request, "tess", "POST", "");
    let approve = json!({"action": "approve", "sub": "auth0|tess", "relation": "tester"});
    as_admin(&app, Page::Access, &approve);
    let on = json!({"action": "set_for", "sub": "auth0|tess", "flag": "runway_bar",
        "choice": "on", "why": "to try it", "ends_at": null});
    as_admin(&app, Page::Flags, &on);
    assert_eq!(app.bar(Some("tess")), "on");
    assert_eq!(app.bar(Some("stranger")), "off");
    assert_eq!(app.bar(None), "off");
}

#[test]
fn a_signed_out_fan_gets_the_state_for_everyone() {
    assert_eq!(App::new().bar(None), "off");
    // No database: the defaults, never an error.
    let body = run(caller_flags(
        None::<&FlagService<MemoryFlagStore>>,
        None,
        NOW,
    ));
    assert_eq!(parsed(&body)["flags"]["runway_bar"], "off");
}

#[test]
fn when_the_database_fails_nobody_gets_in() {
    let app = App::new();
    app.access.store().fail(true);
    assert_eq!(app.call(Page::Me, "someone", "GET", "").status, 503);
    assert_eq!(app.call(Page::Access, "someone", "GET", "").status, 503);
}

#[test]
fn a_bad_token_is_refused_in_plain_words() {
    let reply = refused(Rejection::NoToken);
    assert_eq!(reply.status, 401);
    assert_eq!(parsed(&reply.body)["error"], "sign in first");
}

#[test]
fn the_migration_is_the_one_committed_and_runs() {
    let committed = include_str!("../../migrations/0006_bear_down_staff.sql");
    assert_eq!(migration().unwrap(), committed);
    let db = Connection::open_in_memory().unwrap();
    db.execute_batch(committed).unwrap();
    db.execute_batch(committed).unwrap();

    let labels = include_str!("../../migrations/0007_bear_down_staff_labels.sql");
    assert_eq!(labels_migration().unwrap(), labels);
    db.execute_batch(labels).unwrap();
    // What the Worker reads now, and no email beside a level.
    let sql = Sql::new(TENANT).unwrap();
    for query in [sql.appointments(), sql.requests()] {
        db.prepare(&query).unwrap();
    }
    let email = "SELECT email FROM bear_down_appointments";
    assert!(db.prepare(email).is_err());
}

#[test]
fn a_request_is_answered_and_its_email_is_gone() {
    let app = App::new();
    app.call(Page::Me, "boss", "GET", "");
    let ask = json!({"name": "Tess"}).to_string();
    assert_eq!(app.call(Page::Request, "tess", "POST", &ask).status, 200);
    let asked = app.call(Page::Access, "boss", "GET", "").body;
    assert!(asked.contains("tess@example.com") && asked.contains("Tess"));
    let approve = json!({"action": "approve", "sub": "auth0|tess", "relation": "tester",
        "label": "Tess, my sister"});
    as_admin(&app, Page::Access, &approve);
    for page in [Page::Access, Page::Flags] {
        let reply = app.call(page, "boss", "GET", "").body;
        assert!(reply.contains("Tess, my sister"), "{reply}");
        assert!(!reply.contains('@'), "{reply}");
    }
}

#[test]
fn only_the_admin_reads_how_many_people_visit() {
    let app = App::new();
    let status =
        |who: &str| run(traffic_refusal(&user(who), &app.access)).map(|refusal| refusal.status);
    assert_eq!(status("boss"), Some(403), "no admin yet");
    app.call(Page::Me, "boss", "GET", "");
    assert_eq!(status("boss"), None);
    assert_eq!(status("someone"), Some(403));
}
