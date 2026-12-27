//! The access route of an app whose admins are in the app (decision 0006):
//! who can make an admin, that there is always one, and what admins read.

use auth_sdk_authz::Schema;
use auth_sdk_authz::access::{Access, Bootstrap, MemoryStore};
use auth_sdk_authz::levels::Levels;

use super::tests::{
    ANN, BOB, DAY, JIM, LEVELS, NOW, SCHEMA, access_store, ask, error, get, page, post, run,
};
use super::{NO_REQUEST, Reply, USE_MAKE_ADMIN, admin_changes, handle, handle_owner};
use crate::wire::{ADMIN_RELATION, AccessPage, OwnerPage};

/// What the bootstrap secret holds.
const OWNER: &str = "jim@example.com";

/// What the page calls an admin nobody has named.
const JIM_IS: &str = "Admin (access since Dec 12, 2026)";

/// An app Jim has bootstrapped, with admins in the app.
fn access() -> Access<MemoryStore> {
    let access = empty();
    let made = run(access.bootstrap(OWNER, JIM, Some(OWNER), NOW));
    assert_eq!(made, Ok(Bootstrap::Made));
    access
}

fn empty() -> Access<MemoryStore> {
    let schema = Schema::parse(SCHEMA).unwrap();
    let levels = Levels::parse(LEVELS, &schema).unwrap();
    Access::in_app(schema, levels, MemoryStore::new()).unwrap()
}

fn make_admin(sub: &str) -> String {
    format!(r#"{{"action":"make_admin","sub":"{sub}"}}"#)
}

fn name(sub: &str, label: &str) -> String {
    format!(r#"{{"action":"set_label","sub":"{sub}","label":"{label}"}}"#)
}

/// `make_admin` for someone who asked, called `label`.
fn make_named_admin(sub: &str, label: &str) -> String {
    format!(r#"{{"action":"make_admin","sub":"{sub}","label":"{label}"}}"#)
}

fn change(sub: &str, relation: &str) -> String {
    format!(r#"{{"action":"change_level","sub":"{sub}","relation":"{relation}"}}"#)
}

fn remove(sub: &str) -> String {
    format!(r#"{{"action":"remove","sub":"{sub}"}}"#)
}

#[test]
fn auth_010_admins_are_people_with_a_level() {
    let reply = get(&access(), JIM);
    assert!(!reply.body.contains('@'), "{}", reply.body);
    let page = page(&reply);
    assert!(page.admins_in_app);
    assert_eq!(page.admin_count(), 1);
    assert_eq!(page.who(&page.people[0]), JIM_IS);
    assert_eq!(page.levels[0].relation, ADMIN_RELATION);
    assert!(page.choices().iter().all(|l| l.relation != ADMIN_RELATION));
    assert_eq!(
        page.history[0].text,
        "Admin (access since Dec 12, 2026) became the first admin."
    );
}

#[test]
fn auth_010_an_admin_makes_an_admin_of_someone_who_asked_or_has_a_level() {
    let access = access();
    page(&post(&access, JIM, &name(JIM, "Jim")));
    ask(&access, ANN, "ann@example.com");
    let after = page(&post(&access, JIM, &make_named_admin(ANN, "Ann")));
    assert_eq!(after.admin_count(), 2);
    assert_eq!(after.requests.len(), 0);
    let told = "Jim gave Ann the Admin level.";
    assert_eq!(after.history[0].text, told);

    // Ann can do it too, and take the first admin's place.
    ask(&access, BOB, "bob@example.com");
    let approve = format!(
        r#"{{"action":"approve","sub":"{BOB}","relation":"reviewer","label":"Bob, teacher"}}"#
    );
    page(&post(&access, ANN, &approve));
    let after = page(&post(&access, ANN, &make_admin(BOB)));
    assert_eq!(
        after.history[0].text,
        "Ann moved Bob, teacher from Reviewer to Admin."
    );
    page(&post(&access, ANN, &remove(JIM)));
    assert_eq!(get(&access, JIM).status, 403);
}

#[test]
fn auth_010_an_admin_who_steps_down_is_told_it_worked() {
    let access = access();
    ask(&access, ANN, "ann@example.com");
    page(&post(&access, JIM, &make_admin(ANN)));
    let after = page(&post(&access, JIM, &change(JIM, "reviewer")));
    let nobody = AccessPage {
        no_longer_admin: true,
        ..AccessPage::default()
    };
    assert_eq!(after, nobody);
    assert_eq!(page(&get(&access, ANN)).admin_count(), 1);
    assert_eq!(get(&access, JIM).status, 403);
}

#[test]
fn auth_010_nobody_becomes_an_admin_any_other_way() {
    let access = access();
    // Not by an ID typed in.
    let reply = post(&access, JIM, &make_admin(ANN));
    assert_eq!((reply.status, error(&reply).as_str()), (400, NO_REQUEST));
    // Not as an ordinary level, which the page wouldn't confirm.
    ask(&access, ANN, "ann@example.com");
    let approve = format!(r#"{{"action":"approve","sub":"{ANN}","relation":"admin"}}"#);
    let reply = post(&access, JIM, &approve);
    assert_eq!(
        (reply.status, error(&reply).as_str()),
        (400, USE_MAKE_ADMIN)
    );
    page(&post(&access, JIM, &approve.replace("admin", "reviewer")));
    assert_eq!(post(&access, JIM, &change(ANN, "admin")).status, 400);
    // Not by someone who isn't one.
    for body in [make_admin(ANN), remove(JIM), change(JIM, "reviewer")] {
        assert_eq!(post(&access, ANN, &body).status, 403, "{body}");
    }
    assert!(!run(access.check(ANN, "appoint")).unwrap());
    assert!(run(access.check(JIM, "appoint")).unwrap());
}

#[test]
fn auth_010_the_last_admin_cant_be_removed_or_moved() {
    let access = access();
    for body in [remove(JIM), change(JIM, "reviewer")] {
        let reply = post(&access, JIM, &body);
        assert_eq!(reply.status, 400, "{body}");
        assert!(error(&reply).contains("only admin"), "{}", reply.body);
    }
    assert_eq!(page(&get(&access, JIM)).admin_count(), 1);
}

#[test]
fn auth_010_every_admin_is_told_about_each_change_for_two_weeks() {
    let access = access();
    ask(&access, ANN, "ann@example.com");
    page(&post(&access, JIM, &name(JIM, "Jim")));
    page(&post(&access, JIM, &make_named_admin(ANN, "Ann")));
    for admin in [JIM, ANN] {
        let told = run(admin_changes(&access, admin, NOW + DAY));
        assert_eq!(told.len(), 2, "{admin}");
        assert_eq!(told[0].text, "Jim gave Ann the Admin level.");
        assert_eq!(page(&get(&access, admin)).admin_changes, told);
    }
    assert_eq!(run(admin_changes(&access, JIM, NOW + 15 * DAY)).len(), 0);
    assert_eq!(run(admin_changes(&access, BOB, NOW)).len(), 0);
    access_store(&access).fail(true);
    assert_eq!(run(admin_changes(&access, JIM, NOW)).len(), 0);
}

#[test]
fn auth_010_an_outage_says_so_and_changes_nothing() {
    let access = access();
    ask(&access, ANN, "ann@example.com");
    access_store(&access).fail(true);
    assert_eq!(get(&access, JIM).status, 503, "not a 403 to an admin");
    assert_eq!(post(&access, JIM, &make_admin(ANN)).status, 503);
    access_store(&access).fail(false);
    assert!(!run(access.check(ANN, "appoint")).unwrap());
    assert_eq!(run(handle(&access, ANN, "GET", "", NOW)).status, 403);
}

#[test]
fn auth_010_an_admin_moved_from_the_repo_goes_by_their_level_until_named() {
    let access = empty();
    let line = format!("blue_eel:main#admin@user:{JIM}");
    let sealed = auth_sdk_authz::Relationship::parse_lines(&line).unwrap();
    assert!(run(access.seed_from_sealed(&sealed, NOW)).unwrap());
    let before = page(&get(&access, JIM));
    assert_eq!(before.who(&before.people[0]), JIM_IS);
    let after = page(&post(&access, JIM, &name(JIM, "Jim")));
    assert_eq!(after.who(&after.people[0]), "Jim");
}

/// The owner's new account, after losing the one that was the only admin.
const JIM_AGAIN: &str = "google-oauth2|jim";

fn own(access: &Access<MemoryStore>, sub: &str, email: Option<&str>, method: &str) -> Reply {
    run(handle_owner(access, OWNER, sub, email, method, NOW))
}

fn may(reply: &Reply) -> bool {
    assert_eq!(reply.status, 200, "{}", reply.body);
    let page: OwnerPage = serde_json::from_str(&reply.body).unwrap();
    page.may_become_admin
}

#[test]
fn auth_010_the_owner_gets_back_in_when_the_admins_cant() {
    let access = access();
    assert_eq!(get(&access, JIM_AGAIN).status, 403);
    assert!(may(&own(&access, JIM_AGAIN, Some(OWNER), "GET")));
    assert_eq!(get(&access, JIM_AGAIN).status, 403, "looking isn't asking");

    assert!(!may(&own(&access, JIM_AGAIN, Some(OWNER), "POST")));
    let after = page(&get(&access, JIM_AGAIN));
    assert_eq!(after.admin_count(), 2, "nobody lost anything");
    let told = "Admin (access since Dec 12, 2026) became an admin as the app's owner.";
    assert_eq!(after.admin_changes[0].text, told);
    assert!(!may(&own(&access, JIM_AGAIN, Some(OWNER), "GET")));
    assert_eq!(own(&access, JIM_AGAIN, Some(OWNER), "PUT").status, 405);
}

#[test]
fn auth_010_nobody_else_can_use_the_owners_button() {
    let access = access();
    for email in [Some("ann@example.com"), Some(""), None] {
        assert!(!may(&own(&access, ANN, email, "GET")), "{email:?}");
        let refused = own(&access, ANN, email, "POST");
        assert_eq!(refused.status, 403, "{email:?}");
        assert!(!refused.body.contains('@'), "{}", refused.body);
        assert!(!run(access.check(ANN, "appoint")).unwrap());
    }
    access_store(&access).fail(true);
    assert_eq!(own(&access, JIM_AGAIN, Some(OWNER), "POST").status, 503);
}
