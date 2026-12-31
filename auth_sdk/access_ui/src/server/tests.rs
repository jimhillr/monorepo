//! The access route on the memory store: only the admin gets anything,
//! an email shows only on a waiting request, and every answer is the
//! page in plain words.

use std::future::Future;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

use auth_sdk_authz::access::{Access, MemoryStore};
use auth_sdk_authz::levels::Levels;
use auth_sdk_authz::{Relationship, Schema};

use super::{
    HAS_ACCESS, NO_EMAIL, NO_LOOKUP, NO_REQUEST, Reply, handle, handle_email, handle_request,
    waiting,
};
use crate::wire::{AccessPage, ErrorBody, MyRequest};

pub(super) const SCHEMA: &str = "definition user {}
    definition blue_eel {
      relation admin: user
      relation domain_expert: user
      relation reviewer: user
      permission appoint = admin
      permission tune = domain_expert + admin
      permission review = reviewer + tune
    }";

pub(super) const LEVELS: &str = r#"
    [[level]]
    relation = "domain_expert"
    name = "Domain expert"
    description = "Reviews the lettering."

    [[level]]
    relation = "reviewer"
    name = "Reviewer"
    description = "Reads the feedback."
"#;

pub(super) const JIM: &str = "auth0|jim";
pub(super) const ANN: &str = "auth0|ann";
pub(super) const BOB: &str = "auth0|bob";
pub(super) const NOW: u64 = 1_797_033_600;
pub(super) const DAY: u64 = 86_400;

/// Runs a future whose store never waits.
pub(super) fn run<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    match future
        .as_mut()
        .poll(&mut Context::from_waker(Waker::noop()))
    {
        Poll::Ready(out) => out,
        Poll::Pending => panic!("the memory store never waits"),
    }
}

fn access() -> Access<MemoryStore> {
    access_on(MemoryStore::new())
}

fn access_on(store: MemoryStore) -> Access<MemoryStore> {
    let schema = Schema::parse(SCHEMA).unwrap();
    let levels = Levels::parse(LEVELS, &schema).unwrap();
    let admins = Relationship::parse_lines(&format!("blue_eel:main#admin@user:{JIM}")).unwrap();
    Access::new(schema, levels, admins, store).unwrap()
}

pub(super) fn get(access: &Access<MemoryStore>, actor: &str) -> Reply {
    run(handle(access, actor, "GET", "", NOW))
}

pub(super) fn post(access: &Access<MemoryStore>, actor: &str, body: &str) -> Reply {
    run(handle(access, actor, "POST", body, NOW))
}

pub(super) fn page(reply: &Reply) -> AccessPage {
    assert_eq!(reply.status, 200, "{}", reply.body);
    serde_json::from_str(&reply.body).unwrap()
}

pub(super) fn error(reply: &Reply) -> String {
    serde_json::from_str::<ErrorBody>(&reply.body)
        .unwrap()
        .error
}

pub(super) fn ask(access: &Access<MemoryStore>, sub: &str, email: &str) {
    let reply = run(handle_request(access, sub, Some(email), "POST", "", NOW));
    assert_eq!(reply.status, 200, "{}", reply.body);
}

fn mine(reply: &Reply) -> MyRequest {
    assert_eq!(reply.status, 200, "{}", reply.body);
    serde_json::from_str(&reply.body).unwrap()
}

#[test]
fn auth_001_the_admin_sees_requests_people_and_levels() {
    let access = access();
    ask(&access, ANN, "ann@example.com");
    let page = page(&get(&access, JIM));
    assert_eq!(page.levels.len(), 3, "the file's two, then the tester");
    assert_eq!(page.levels[0].name, "Domain expert");
    assert_eq!(page.levels[2].name, "Tester");
    assert_eq!(page.requests.len(), 1);
    assert_eq!(page.requests[0].email, "ann@example.com");
    assert_eq!(page.people.len(), 0);
    assert_eq!(page.history.len(), 0);
}

#[test]
fn auth_001_approve_change_and_remove_read_as_plain_words() {
    let access = access();
    ask(&access, ANN, "ann@example.com");
    let approve = format!(
        r#"{{"action":"approve","sub":"{ANN}","relation":"reviewer","label":"Ann, school therapist"}}"#
    );
    let reply = post(&access, JIM, &approve);
    assert!(!reply.body.contains('@'), "{}", reply.body);
    let after = page(&reply);
    assert_eq!(after.requests.len(), 0);
    assert_eq!(after.people.len(), 1);
    assert_eq!(after.who(&after.people[0]), "Ann, school therapist");
    assert_eq!(after.people[0].relation, "reviewer");
    assert!(run(access.check(ANN, "review")).unwrap());
    assert!(!run(access.check(ANN, "tune")).unwrap());

    let change = format!(r#"{{"action":"change_level","sub":"{ANN}","relation":"domain_expert"}}"#);
    page(&post(&access, JIM, &change));
    assert!(run(access.check(ANN, "tune")).unwrap());

    let remove = format!(r#"{{"action":"remove","sub":"{ANN}"}}"#);
    let after = page(&post(&access, JIM, &remove));
    assert_eq!(after.people.len(), 0);
    assert!(!run(access.check(ANN, "review")).unwrap());

    let texts: Vec<&str> = after.history.iter().map(|h| h.text.as_str()).collect();
    assert_eq!(
        texts,
        [
            // Newest first; Ann has no row any more, so nor has her label.
            "The admin took the Domain expert level away from someone who no longer has access.",
            "The admin moved someone who no longer has access from Reviewer to Domain expert.",
            "The admin gave someone who no longer has access the Reviewer level.",
        ]
    );
    assert!(!after.history.iter().any(|h| h.text.contains("auth0|")));
}

#[test]
fn auth_001_history_names_people_who_still_have_access() {
    let access = access();
    ask(&access, ANN, "ann@example.com");
    let approve = format!(r#"{{"action":"approve","sub":"{ANN}","relation":"reviewer"}}"#);
    let after = page(&post(&access, JIM, &approve));
    assert_eq!(
        after.history[0].text,
        "The admin gave Reviewer (access since Dec 12, 2026) the Reviewer level."
    );
    let named = page(&post(&access, JIM, &set_label(ANN, "Ann")));
    assert_eq!(named.history.len(), 1, "a name isn't access");
    assert_eq!(
        named.history[0].text,
        "The admin gave Ann the Reviewer level."
    );
}

fn set_label(sub: &str, label: &str) -> String {
    format!(r#"{{"action":"set_label","sub":"{sub}","label":"{label}"}}"#)
}

#[test]
fn auth_011_a_request_shows_a_name_and_email_until_it_is_answered() {
    let access = access();
    let ask = |body: &str| {
        let email = Some("ann@example.com");
        run(handle_request(&access, ANN, email, "POST", body, NOW))
    };
    for bad in [
        r#"{"name":"ann@example.com"}"#,
        r#"{"name":"Ann","email":"boss@example.com"}"#,
        "not json",
    ] {
        assert_eq!(ask(bad).status, 400, "{bad}");
    }
    assert_eq!(ask(r#"{"name":"Ann"}"#).status, 200);
    let asked = page(&get(&access, JIM));
    assert!(asked.labels);
    assert_eq!(asked.requests[0].name.as_deref(), Some("Ann"));
    assert_eq!(asked.requests[0].email, "ann@example.com");

    let approve = |label: &str| {
        let body = format!(
            r#"{{"action":"approve","sub":"{ANN}","relation":"reviewer","label":"{label}"}}"#
        );
        post(&access, JIM, &body)
    };
    let refused = approve("ann@example.com");
    assert_eq!(refused.status, 400);
    assert!(error(&refused).contains("no @"), "{}", refused.body);
    assert_eq!(approve("Ann, school therapist").status, 200);
    for actor in [ANN, BOB] {
        assert_eq!(post(&access, actor, &set_label(ANN, "Boss")).status, 403);
    }

    // Asking again after losing access brings no email into the history.
    let remove = format!(r#"{{"action":"remove","sub":"{ANN}"}}"#);
    page(&post(&access, JIM, &remove));
    assert_eq!(ask("").status, 200);
    let again = page(&get(&access, JIM));
    assert_eq!(again.requests.len(), 1);
    assert!(again.history.iter().all(|h| !h.text.contains('@')));
}

#[test]
fn an_app_that_still_keeps_emails_shows_them() {
    let access = access_on(MemoryStore::with_emails());
    ask(&access, ANN, "ann@example.com");
    let approve = format!(r#"{{"action":"approve","sub":"{ANN}","relation":"reviewer"}}"#);
    let after = page(&post(&access, JIM, &approve));
    assert!(!after.labels);
    assert_eq!(after.people[0].email.as_deref(), Some("ann@example.com"));
    assert_eq!(
        after.history[0].text,
        "The admin gave ann@example.com the Reviewer level."
    );
    assert_eq!(post(&access, JIM, &set_label(ANN, "Ann")).status, 400);
}

#[test]
fn the_page_and_the_library_agree_on_the_longest_name() {
    assert_eq!(crate::wire::MAX_NAME, auth_sdk_authz::access::MAX_NAME);
}

#[test]
fn auth_001_decline_deletes_the_request_and_records_nothing() {
    let access = access();
    ask(&access, ANN, "ann@example.com");
    let after = page(&post(
        &access,
        JIM,
        &format!(r#"{{"action":"decline","sub":"{ANN}"}}"#),
    ));
    assert_eq!(after.requests.len(), 0);
    assert_eq!(after.history.len(), 0);
}

#[test]
fn auth_002_only_the_admin_gets_anything() {
    let access = access();
    ask(&access, ANN, "ann@example.com");
    let approve = format!(r#"{{"action":"approve","sub":"{ANN}","relation":"domain_expert"}}"#);
    page(&post(&access, JIM, &approve));
    // An appointed expert, someone who asked and a stranger: all 403,
    // and the 403 names nobody.
    ask(&access, BOB, "bob@example.com");
    for actor in [ANN, BOB, "auth0|stranger", ""] {
        for reply in [
            get(&access, actor),
            post(
                &access,
                actor,
                &format!(r#"{{"action":"approve","sub":"{BOB}","relation":"domain_expert"}}"#),
            ),
            post(&access, actor, "not json"),
            run(handle(&access, actor, "DELETE", "", NOW)),
        ] {
            assert_eq!(reply.status, 403, "{actor}: {}", reply.body);
            assert!(!reply.body.contains("example.com"), "{}", reply.body);
            assert!(!reply.body.contains("auth0|"), "{}", reply.body);
        }
    }
    assert!(!run(access.check(BOB, "tune")).unwrap());
}

#[test]
fn auth_002_approving_needs_a_request_and_a_level() {
    let access = access();
    // Nobody is appointed by an ID typed into the page.
    let typed = format!(r#"{{"action":"approve","sub":"{BOB}","relation":"domain_expert"}}"#);
    let reply = post(&access, JIM, &typed);
    assert_eq!(reply.status, 400);
    assert_eq!(error(&reply), NO_REQUEST);
    assert!(!run(access.check(BOB, "tune")).unwrap());

    ask(&access, ANN, "ann@example.com");
    for relation in ["admin", "tune", "owner"] {
        let body = format!(r#"{{"action":"approve","sub":"{ANN}","relation":"{relation}"}}"#);
        let reply = post(&access, JIM, &body);
        assert_eq!(reply.status, 400, "{relation}");
        assert!(!run(access.check(ANN, "appoint")).unwrap());
    }
    // An email sent from the page is refused outright.
    let with_email = format!(
        r#"{{"action":"approve","sub":"{ANN}","relation":"reviewer","email":"boss@example.com"}}"#
    );
    assert_eq!(post(&access, JIM, &with_email).status, 400);
}

#[test]
fn auth_002_the_admin_cant_be_changed_in_the_app() {
    let access = access();
    for body in [
        format!(r#"{{"action":"remove","sub":"{JIM}"}}"#),
        format!(r#"{{"action":"change_level","sub":"{JIM}","relation":"reviewer"}}"#),
    ] {
        let reply = post(&access, JIM, &body);
        assert_eq!(reply.status, 400, "{body}");
        assert!(error(&reply).contains("set in the repo"));
    }
    assert!(run(access.check(JIM, "appoint")).unwrap());
}

#[test]
fn auth_002_a_store_outage_is_a_503_that_names_nothing() {
    let access = access();
    ask(&access, ANN, "ann@example.com");
    access_store(&access).fail(true);
    let reply = get(&access, JIM);
    assert_eq!(reply.status, 503);
    assert!(error(&reply).contains("nothing was changed"));
    let approve = format!(r#"{{"action":"approve","sub":"{ANN}","relation":"reviewer"}}"#);
    assert_eq!(post(&access, JIM, &approve).status, 503);
    access_store(&access).fail(false);
    assert!(!run(access.check(ANN, "review")).unwrap());
}

#[test]
fn stale_requests_are_dropped_when_the_page_loads() {
    let access = access();
    run(access.ask(ANN, "", "ann@example.com", NOW - 31 * DAY)).unwrap();
    ask(&access, BOB, "bob@example.com");
    let page = page(&get(&access, JIM));
    assert_eq!(page.requests.len(), 1);
    assert_eq!(page.requests[0].sub, BOB);
}

#[test]
fn wrong_methods_and_bodies_are_refused() {
    let access = access();
    assert_eq!(run(handle(&access, JIM, "PUT", "", NOW)).status, 405);
    assert_eq!(post(&access, JIM, "").status, 400);
    assert_eq!(post(&access, JIM, r#"{"action":"make_admin"}"#).status, 400);
}

/// The memory store behind `access`, to make it fail.
pub(super) fn access_store(access: &Access<MemoryStore>) -> &MemoryStore {
    access.store()
}

#[test]
fn auth_004_nothing_is_recorded_until_they_press_request_access() {
    let access = access();
    let before = run(handle_request(
        &access,
        ANN,
        Some("ann@example.com"),
        "GET",
        "",
        NOW,
    ));
    assert_eq!(
        mine(&before),
        MyRequest {
            requested_at: None,
            account_id: ANN.to_owned(),
        },
        "their own account ID, to copy"
    );
    assert!(
        page(&get(&access, JIM)).requests.is_empty(),
        "looking records nothing"
    );

    let asked = run(handle_request(
        &access,
        ANN,
        Some("ann@example.com"),
        "POST",
        "",
        NOW,
    ));
    assert_eq!(
        mine(&asked),
        MyRequest {
            requested_at: Some(NOW),
            account_id: ANN.to_owned(),
        }
    );
    let later = run(handle_request(&access, ANN, None, "GET", "", NOW + DAY));
    assert_eq!(
        mine(&later).requested_at,
        Some(NOW),
        "they see their request on reload"
    );

    let page = page(&get(&access, JIM));
    assert_eq!(page.requests.len(), 1);
    assert_eq!(page.requests[0].email, "ann@example.com");
}

#[test]
fn auth_004_a_request_needs_a_verified_email_and_no_access_yet() {
    let access = access();
    let reply = run(handle_request(&access, BOB, None, "POST", "", NOW));
    assert_eq!(reply.status, 400);
    assert_eq!(error(&reply), NO_EMAIL);
    assert!(
        page(&get(&access, JIM)).requests.is_empty(),
        "no email, no request"
    );

    let admin = run(handle_request(
        &access,
        JIM,
        Some("jim@example.com"),
        "POST",
        "",
        NOW,
    ));
    assert_eq!(admin.status, 409);
    assert_eq!(error(&admin), HAS_ACCESS);

    ask(&access, ANN, "ann@example.com");
    let approve = format!(r#"{{"action":"approve","sub":"{ANN}","relation":"reviewer"}}"#);
    page(&post(&access, JIM, &approve));
    let again = run(handle_request(
        &access,
        ANN,
        Some("ann@example.com"),
        "POST",
        "",
        NOW,
    ));
    assert_eq!(again.status, 409);
    assert_eq!(
        run(handle_request(&access, ANN, None, "DELETE", "", NOW)).status,
        405
    );
}

#[test]
fn auth_004_a_declined_request_shows_as_not_asked() {
    let access = access();
    ask(&access, BOB, "bob@example.com");
    page(&post(
        &access,
        JIM,
        &format!(r#"{{"action":"decline","sub":"{BOB}"}}"#),
    ));
    let reply = run(handle_request(&access, BOB, None, "GET", "", NOW));
    assert_eq!(mine(&reply).requested_at, None);
}

#[test]
fn auth_005_only_the_admin_learns_how_many_are_asking() {
    let access = access();
    assert_eq!(run(waiting(&access, JIM, NOW)), Some(0));
    ask(&access, ANN, "ann@example.com");
    ask(&access, BOB, "bob@example.com");
    assert_eq!(run(waiting(&access, JIM, NOW)), Some(2));
    assert_eq!(run(waiting(&access, ANN, NOW)), None);
    access_store(&access).fail(true);
    assert_eq!(run(waiting(&access, JIM, NOW)), None);
}

#[test]
fn a_store_outage_on_the_request_route_is_a_503() {
    let access = access();
    access_store(&access).fail(true);
    let reply = run(handle_request(
        &access,
        ANN,
        Some("ann@example.com"),
        "POST",
        "",
        NOW,
    ));
    assert_eq!(reply.status, 503);
    assert!(error(&reply).contains("nothing was changed"));
}

#[test]
fn auth_008_the_admin_can_make_someone_a_tester() {
    let access = access();
    ask(&access, ANN, "ann@example.com");
    let approve = format!(r#"{{"action":"approve","sub":"{ANN}","relation":"tester"}}"#);
    let after = page(&post(&access, JIM, &approve));
    assert_eq!(after.people[0].relation, "tester");
    assert_eq!(
        after.history[0].text,
        "The admin gave Tester (access since Dec 12, 2026) the Tester level."
    );
    assert!(
        !run(access.check(ANN, "review")).unwrap(),
        "a tester gets no permission"
    );
    assert_eq!(get(&access, ANN).status, 403, "or this page");
}

#[test]
fn auth_011_a_moving_app_shows_an_email_only_until_there_is_a_label() {
    let access = access_on(MemoryStore::moving());
    ask(&access, ANN, "ann@example.com");
    let approve = format!(r#"{{"action":"approve","sub":"{ANN}","relation":"reviewer"}}"#);
    let after = page(&post(&access, JIM, &approve));
    assert!(after.labels);
    assert_eq!(after.who(&after.people[0]), "ann@example.com");
    let reply = post(&access, JIM, &set_label(ANN, "Ann, school therapist"));
    assert!(!reply.body.contains('@'), "{}", reply.body);
}

#[test]
fn auth_011_only_an_admin_sees_a_current_email_and_only_of_people_with_a_level() {
    let access = access();
    for sub in [ANN, BOB] {
        ask(&access, sub, "asked@example.com");
    }
    let approve = format!(r#"{{"action":"approve","sub":"{ANN}","relation":"reviewer"}}"#);
    page(&post(&access, JIM, &approve));

    let body = |sub: &str| format!(r#"{{"sub":"{sub}"}}"#);
    let never = async |_: &str| -> Result<Option<String>, ()> { panic!("nothing is looked up") };
    for (actor, method, body, status) in [
        (ANN, "POST", body(ANN), 403),
        (BOB, "GET", String::new(), 403),
        (JIM, "GET", String::new(), 405),
        (JIM, "POST", "{}".to_owned(), 400),
        (JIM, "POST", body(BOB), 400),
    ] {
        let reply = run(handle_email(&access, actor, method, &body, never));
        assert_eq!(reply.status, status, "{actor} {method} {body}");
    }

    let found = |answer: Result<Option<&str>, ()>| {
        let answer = answer.map(|email| email.map(str::to_owned));
        run(handle_email(
            &access,
            JIM,
            "POST",
            &body(ANN),
            async |sub: &str| {
                assert_eq!(sub, ANN);
                answer
            },
        ))
    };
    assert_eq!(
        found(Ok(Some("new@example.com"))).body,
        r#"{"email":"new@example.com"}"#
    );
    assert_eq!(found(Ok(None)).body, r#"{"email":null}"#);
    let down = found(Err(()));
    assert_eq!((down.status, error(&down).as_str()), (503, NO_LOOKUP));
}
