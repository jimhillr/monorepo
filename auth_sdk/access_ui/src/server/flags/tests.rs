//! The Flags and Personas routes on the memory stores: only the admin
//! sets flags, people are picked from the list, the admin and testers turn
//! personas on only for themselves, and every answer is in plain words.

use std::future::Future;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

use auth_sdk_authz::access::{Access, MemoryStore};
use auth_sdk_authz::flags::{FlagService, Flags, MemoryFlagStore, Personas};
use auth_sdk_authz::levels::{Levels, TESTER};
use auth_sdk_authz::{Relationship, Schema};

use super::{PICK_FROM_LIST, active_persona, handle_flags, handle_personas};
use crate::server::Reply;
use crate::wire::ErrorBody;
use crate::wire::flags::{FlagsPage, PersonasPage, StateView, YOU_ADMIN};

const SCHEMA: &str = "definition user {}
    definition blue_eel {
      relation admin: user
      relation reviewer: user
      permission appoint = admin
      permission review = reviewer + admin
    }";

const LEVELS: &str = r#"
    [[level]]
    relation = "reviewer"
    name = "Reviewer"
    description = "Reads the feedback."
"#;

const FLAGS: &str = r#"
    [[flag]]
    key = "sponsor"
    description = "The sponsor buttons."

    [[flag]]
    key = "theme"
    description = "The colors."
    choices = ["classic", "bright"]
"#;

const PERSONAS: &str = r#"
    [[sample]]
    key = "sample_family"
    description = "A sample guardian and two learners."

    [[persona]]
    key = "guardian"
    name = "Guardian"
    description = "A parent."
    flags = { theme = "bright" }
    level = "reviewer"
    sample = "sample_family"
"#;

const JIM: &str = "auth0|jim";
const ANN: &str = "auth0|ann";
const BOB: &str = "auth0|bob";
const EVE: &str = "auth0|eve";
const NOW: u64 = 1_797_033_600;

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

/// Jim is the admin, Ann a reviewer, Bob a tester; Eve has nothing.
fn setup() -> (Access<MemoryStore>, FlagService<MemoryFlagStore>) {
    let schema = Schema::parse(SCHEMA).unwrap();
    let levels = Levels::parse(LEVELS, &schema).unwrap();
    let admins = Relationship::parse_lines(&format!("blue_eel:main#admin@user:{JIM}")).unwrap();
    let flags = Flags::parse(FLAGS).unwrap();
    let personas = Personas::parse(PERSONAS, &flags, Some(&levels)).unwrap();
    let access = Access::new(schema, levels, admins, MemoryStore::new()).unwrap();
    run(access.appoint(JIM, ANN, "reviewer", "ann@example.com", "reads", NOW)).unwrap();
    run(access.appoint(JIM, BOB, TESTER, "bob@example.com", "tries", NOW)).unwrap();
    (
        access,
        FlagService::new(flags, personas, MemoryFlagStore::new()),
    )
}

fn flags(s: &(Access<MemoryStore>, FlagService<MemoryFlagStore>), who: &str, body: &str) -> Reply {
    let method = if body.is_empty() { "GET" } else { "POST" };
    run(handle_flags(&s.0, &s.1, who, method, body, NOW))
}

fn personas(
    s: &(Access<MemoryStore>, FlagService<MemoryFlagStore>),
    who: &str,
    body: &str,
) -> Reply {
    let method = if body.is_empty() { "GET" } else { "POST" };
    run(handle_personas(&s.0, &s.1, who, method, body, NOW))
}

fn flags_page(reply: &Reply) -> FlagsPage {
    assert_eq!(reply.status, 200, "{}", reply.body);
    serde_json::from_str(&reply.body).unwrap()
}

fn personas_page(reply: &Reply) -> PersonasPage {
    assert_eq!(reply.status, 200, "{}", reply.body);
    serde_json::from_str(&reply.body).unwrap()
}

fn error(reply: &Reply) -> String {
    serde_json::from_str::<ErrorBody>(&reply.body)
        .unwrap()
        .error
}

#[test]
fn auth_006_the_admin_sets_a_flag_for_everyone_and_for_one_person() {
    let s = setup();
    let page = flags_page(&flags(&s, JIM, ""));
    assert_eq!(page.flags.len(), 2);
    assert_eq!(page.flags[0].state, StateView::Off);
    let who: Vec<&str> = page.people.iter().map(|p| p.who.as_str()).collect();
    assert_eq!(who, [YOU_ADMIN, "ann@example.com", "bob@example.com"]);

    flags(
        &s,
        JIM,
        r#"{"action":"set_state","flag":"sponsor","state":"some","why":"trying it"}"#,
    );
    let page = flags_page(&flags(
        &s,
        JIM,
        &format!(
            r#"{{"action":"set_for","sub":"{ANN}","flag":"sponsor","choice":"on","why":"she asked","ends_at":{}}}"#,
            NOW + 86_400
        ),
    ));
    assert_eq!(page.flags[0].state, StateView::Some);
    let ann = &page.flags[0].people[0];
    assert_eq!(
        (ann.who.as_str(), ann.choice.as_str()),
        ("ann@example.com", "on")
    );
    assert_eq!(ann.ends_at, Some(NOW + 86_400));
    assert_eq!(
        page.history[0].text,
        "The admin set the sponsor flag to on for ann@example.com."
    );
    assert_eq!(
        page.history[1].text,
        "The admin set the sponsor flag to only the people listed."
    );
    assert!(
        !page.history.iter().any(|l| l.text.contains("auth0|")),
        "no account IDs in the history"
    );

    let page = flags_page(&flags(
        &s,
        JIM,
        &format!(r#"{{"action":"clear_for","sub":"{ANN}","flag":"sponsor","why":"done"}}"#),
    ));
    assert_eq!(page.flags[0].people, []);
    assert_eq!(
        page.history[0].text,
        "The admin cleared ann@example.com's own setting for the sponsor flag."
    );
}

#[test]
fn auth_007_only_the_admin_sees_or_changes_flags() {
    let s = setup();
    for who in [ANN, BOB, EVE] {
        let reply = flags(&s, who, "");
        assert_eq!(reply.status, 403, "{who}");
        assert!(!reply.body.contains('@'), "the 403 names nobody");
        let reply = flags(
            &s,
            who,
            r#"{"action":"set_state","flag":"sponsor","state":"on","why":"mine"}"#,
        );
        assert_eq!(reply.status, 403);
    }
    assert_eq!(
        flags_page(&flags(&s, JIM, "")).flags[0].state,
        StateView::Off,
        "nothing changed"
    );
}

#[test]
fn auth_007_people_are_picked_from_the_list_and_every_change_says_why() {
    let s = setup();
    let reply = flags(
        &s,
        JIM,
        &format!(
            r#"{{"action":"set_for","sub":"{EVE}","flag":"sponsor","choice":"on","why":"typed","ends_at":null}}"#
        ),
    );
    assert_eq!(
        (reply.status, error(&reply)),
        (400, PICK_FROM_LIST.to_owned())
    );
    let reply = flags(
        &s,
        JIM,
        r#"{"action":"set_state","flag":"sponsor","state":"on","why":"  "}"#,
    );
    assert_eq!(reply.status, 400);
    assert_eq!(error(&reply), "say why, for the history");
    let reply = flags(
        &s,
        JIM,
        r#"{"action":"set_state","flag":"ghost","state":"on","why":"x"}"#,
    );
    assert_eq!(reply.status, 400);
    assert_eq!(flags(&s, JIM, "not json").status, 400);
    assert_eq!(
        run(handle_flags(&s.0, &s.1, JIM, "PUT", "", NOW)).status,
        405
    );
}

#[test]
fn a_store_outage_changes_nothing_and_says_so() {
    let s = setup();
    s.1.store().fail(true);
    let reply = flags(
        &s,
        JIM,
        r#"{"action":"set_state","flag":"sponsor","state":"on","why":"x"}"#,
    );
    assert_eq!(reply.status, 503);
    assert!(error(&reply).contains("nothing was changed"));
}

#[test]
fn auth_008_admins_and_testers_turn_personas_on_only_for_themselves() {
    let s = setup();
    for who in [ANN, EVE] {
        assert_eq!(personas(&s, who, "").status, 403, "{who}");
        assert_eq!(
            personas(&s, who, r#"{"action":"start","persona":"guardian"}"#).status,
            403
        );
    }
    let page = personas_page(&personas(&s, BOB, ""));
    let guardian = &page.personas[0];
    assert_eq!(guardian.level.as_deref(), Some("Reviewer"));
    assert_eq!(
        guardian.sample.as_deref(),
        Some("A sample guardian and two learners.")
    );
    assert!(page.active.is_none());

    let page = personas_page(&personas(
        &s,
        BOB,
        r#"{"action":"start","persona":"guardian"}"#,
    ));
    let active = page.active.unwrap();
    assert_eq!(
        (active.name.as_str(), active.expires_at),
        ("Guardian", NOW + 8 * 3600)
    );
    assert!(run(active_persona(&s.1, BOB, NOW)).is_some());
    assert!(
        run(active_persona(&s.1, JIM, NOW)).is_none(),
        "only Bob's own"
    );

    // Naming someone else is refused before anything happens.
    let reply = personas(
        &s,
        BOB,
        &format!(r#"{{"action":"start","persona":"guardian","sub":"{ANN}"}}"#),
    );
    assert_eq!(reply.status, 400);
    assert!(run(active_persona(&s.1, ANN, NOW)).is_none());

    let reply = personas(&s, BOB, r#"{"action":"start","persona":"ghost"}"#);
    assert_eq!(reply.status, 400);

    let page = personas_page(&personas(&s, BOB, r#"{"action":"stop"}"#));
    assert!(page.active.is_none());

    let history = flags_page(&flags(&s, JIM, "")).history;
    assert_eq!(
        history[0].text,
        "bob@example.com stopped the Guardian persona."
    );
    assert_eq!(
        history[1].text,
        "bob@example.com turned the Guardian persona on for themselves."
    );
}
