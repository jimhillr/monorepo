//! What an agent gets, on SQLite, the engine D1 runs, from what the other
//! expert routes kept.

use auth_sdk_account::product::Handler;
use feedback_model::agent_view::check_view;
use feedback_worker::agent::read::{Found, ReadAsk};
use serde_json::{Value, json};

use super::*;
use crate::access::admins;
use crate::access::tests::{ADMIN as GRANT, NOW, run, with_expert};
use crate::agreements::tests::accepted;
use crate::feedback::tests::{Sqlite, practice};
use crate::feedback::{self, Author};
use crate::questions;

const ANA: Author = Author {
    sub: "auth0|expert",
    admin: false,
};
const BEN: Author = Author {
    sub: "auth0|ben",
    admin: false,
};
const JIM: Author = Author {
    sub: "auth0|owner",
    admin: true,
};

const QUESTION: &str = "live-feedback-and-hints";

/// Now, in the shared library's milliseconds.
fn now_ms() -> i64 {
    i64::try_from(NOW).unwrap() * 1000
}

fn window(only: Option<&str>) -> Window {
    Window {
        kinds: CONFIG.kinds.iter().map(|kind| (*kind).to_owned()).collect(),
        since: now_ms() - 1000,
        only: only.map(str::to_owned),
    }
}

fn note(db: &Sqlite, who: Author, action: &Value, at: u64) -> Value {
    let answer = run(feedback::handle(
        db,
        who,
        "POST",
        &action.to_string(),
        NOW + at,
    ));
    assert_eq!(answer.status, 200, "{}", answer.body);
    serde_json::from_str(&answer.body).unwrap()
}

fn question(db: &Sqlite, who: Author, action: &Value, at: u64) -> Value {
    let answer = run(questions::handle(
        db,
        who,
        "POST",
        &action.to_string(),
        NOW + at,
    ));
    assert_eq!(answer.status, 200, "{}", answer.body);
    serde_json::from_str(&answer.body).unwrap()
}

fn letter_note(letter: &str, text: &str, name: &str) -> Value {
    json!({
        "action": "add", "version": "v2", "aligned": true, "letter": letter,
        "tags": ["shape", "start point"], "text": text, "name": name,
    })
}

/// Blue Eel's database once Ana and Ben accepted the expert agreement as
/// it is now.
fn experts() -> Sqlite {
    let db = Sqlite::with_personas();
    for expert in [ANA, BEN] {
        accepted(&db, expert.sub);
    }
    db
}

/// Everything the experts' pages can keep: Ben and Ana write, Jim replies
/// and closes.
fn everything() -> Sqlite {
    let db = experts();
    let page = note(
        &db,
        BEN,
        &letter_note("b", "The bowl is too low.", "Ben Example"),
        0,
    );
    let id = page["notes"][0]["id"].clone();
    note(
        &db,
        JIM,
        &json!({ "action": "reply", "id": id, "text": "I see it too.", "name": "Jim Example" }),
        1,
    );
    note(
        &db,
        ANA,
        &json!({
            "action": "add_practice", "tags": ["hints"], "name": "Ana Example",
            "text": "The hint came too early. Write me at ana@example.com or 555-010-1234.",
            "practice": practice(Some("have")),
        }),
        2,
    );
    let page = question(
        &db,
        ANA,
        &json!({
            "action": "answer", "question": QUESTION, "choice": "Helps",
            "text": "It helps.", "name": "Ana Example", "practice": practice(None),
        }),
        3,
    );
    let asked = page["questions"].as_array().unwrap();
    let asked = asked.iter().find(|q| q["id"] == QUESTION).unwrap();
    let id = asked["answers"][0]["id"].clone();
    question(
        &db,
        BEN,
        &json!({ "action": "reply", "answer": id, "text": "For most.", "name": "Ben Example" }),
        4,
    );
    question(
        &db,
        JIM,
        &json!({
            "action": "close", "question": QUESTION,
            "outcome": "Marking stays on.", "name": "Jim Example",
        }),
        5,
    );
    db
}

/// The page an agent reads, as the shared route answers it.
fn page(db: &Sqlite, only: Option<&str>) -> Value {
    let access = with_expert();
    let window = window(only);
    let admins = run(admins(&access)).unwrap();
    let own = run(own(db, &window, |sub| admins.contains(sub))).unwrap();
    let mut found = Found::default();
    found.add(own.items, own.cut);
    let ask = ReadAsk {
        since: None,
        kind: only.map(str::to_owned),
        limit: 100,
        after: None,
    };
    serde_json::to_value(found.page(&CONFIG, &window, &ask).unwrap()).unwrap()
}

#[test]
fn every_view_lists_only_fields_that_name_nobody() {
    check_view::<LetterView>().unwrap();
    check_view::<PracticeView>().unwrap();
    check_view::<AnswerView>().unwrap();
    check_view::<OutcomeView>().unwrap();
}

#[test]
fn an_agent_reads_each_kind_newest_first() {
    let page = page(&everything(), None);
    assert_eq!(page["cut"], false);
    let items = page["items"].as_array().unwrap();
    let kinds: Vec<_> = items.iter().map(|i| i["kind"].as_str().unwrap()).collect();
    assert_eq!(kinds, ["outcome", "answer", "practice", "letter"]);

    let outcome = &items[0];
    assert_eq!(outcome["id"], QUESTION);
    assert_eq!(outcome["role"], "admin");
    assert_eq!(outcome["sender"], Value::Null);
    assert_eq!(
        outcome["item"],
        json!({ "question": QUESTION, "text": "Marking stays on." })
    );

    let answer = &items[1];
    assert_eq!(answer["role"], "expert");
    assert_eq!(answer["rank"], 1);
    assert_eq!(answer["sender"], "expert-2");
    assert_eq!(answer["item"]["question"], QUESTION);
    assert_eq!(answer["item"]["choice"], "Helps");
    assert_eq!(answer["item"]["setup"]["on_screen"], Value::Null);
    assert_eq!(answer["item"]["replies"][0]["by"], "expert-1");
    assert_eq!(answer["item"]["replies"][0]["text"], "For most.");

    let practiced = &items[2];
    assert_eq!(practiced["sender"], "expert-2");
    assert_eq!(practiced["item"]["tags"], json!(["hints"]));
    assert_eq!(practiced["item"]["setup"]["on_screen"], "have");
    let sent = practice(Some("have"));
    let lab = practiced["item"]["setup"]["lab"].as_array().unwrap();
    assert_eq!(lab.len(), sent.modes.len());
    for choice in lab {
        let mode = choice["mode"].as_str().unwrap();
        assert_eq!(choice["choice"], sent.modes[mode].as_str(), "{mode}");
    }

    let letter = &items[3];
    assert_eq!(letter["sender"], "expert-1");
    assert_eq!(letter["at"], utc_from_ms(now_ms()));
    assert_eq!(
        letter["item"],
        json!({
            "letter": "b", "version": "v2", "aligned": true,
            "tags": ["shape", "start point"], "state": "open", "done_in": null,
            "text": "The bowl is too low.",
            "replies": [{
                "by": "admin", "at": utc_from_ms(now_ms() + 1000),
                "text": "I see it too.",
            }],
        })
    );
}

/// SPRK-032: never an email, an account ID or a display name.
#[test]
fn an_agent_never_learns_who_an_expert_is() {
    let text = page(&everything(), None).to_string();
    assert!(text.contains("The hint came too early."), "{text}");
    for secret in [
        "auth0",
        "example.com",
        "555-010",
        "Example",
        "Ana",
        "Ben",
        "Jim",
        "author",
        "sub\"",
    ] {
        assert!(!text.contains(secret), "{secret} in {text}");
    }
    assert!(GRANT.contains(JIM.sub));
}

#[test]
fn a_sender_keeps_one_label_whatever_the_request_asks_for() {
    let db = everything();
    let page = page(&db, Some("practice"));
    let items = page["items"].as_array().unwrap();
    assert_eq!(items.len(), 1);
    assert_eq!(items[0]["sender"], "expert-2");
}

#[test]
fn a_note_its_author_kept_out_of_the_repo_stays_out() {
    let db = experts();
    let mut kept = letter_note("c", "Between us.", "Ana");
    kept["keep_out_of_repo"] = json!(true);
    note(&db, ANA, &kept, 0);
    assert_eq!(page(&db, None)["items"], json!([]));
}

#[test]
fn a_personas_sample_rows_are_never_read() {
    let db = experts();
    note(&db, ANA, &letter_note("c", "A real note.", "Ana"), NOW);
    note(&db, ANA, &letter_note("d", "A sample note.", "Ana"), NOW);
    db.batch("UPDATE blue_eel_feedback SET sample = 1 WHERE body = 'A sample note.'");
    let read = run(own(&db, &window(None), |_| false)).unwrap();
    assert_eq!(read.items.len(), 1);
    assert!(
        !serde_json::to_string(&read.items)
            .unwrap()
            .contains("sample")
    );
}

#[test]
fn a_deleted_accounts_words_are_hidden_from_agents() {
    let db = experts();
    note(
        &db,
        ANA,
        &letter_note("c", "Hidden with her account.", "Ana"),
        NOW,
    );
    let closing = crate::closing::Closing::new(&db, "deletion-1", NOW);
    run(closing.close(ANA.sub)).unwrap();
    let read = run(own(&db, &window(None), |_| false)).unwrap();
    assert_eq!(read.items.len(), 0);
}

#[test]
fn nothing_from_before_the_window_is_read() {
    let db = experts();
    let before = Window {
        since: now_ms() + 1000,
        ..window(None)
    };
    note(&db, ANA, &letter_note("c", "Too wide.", "Ana"), 0);
    let read = run(own(&db, &before, |_| false)).unwrap();
    assert_eq!(read.items.len(), 0);
}

#[test]
fn a_full_table_says_older_items_are_missing() {
    let db = experts();
    note(&db, ANA, &letter_note("c", "Too wide.", "Ana"), 0);
    db.batch(&format!(
        "WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < {MAX_ROWS})
         INSERT INTO blue_eel_feedback_replies (id, feedback_id, body, author_sub, author_name, at)
         SELECT 'r' || i, 'gone', 'Yes', 'auth0|ben', 'Ben', {NOW} FROM n"
    ));
    let own = run(own(&db, &window(None), |_| false)).unwrap();
    assert!(own.cut);
    assert_eq!(own.items.len(), 1);
}

#[test]
fn the_roles_are_the_ones_in_docs_feedback_toml() {
    let file: toml::Table = include_str!("../../../docs/feedback.toml").parse().unwrap();
    let ranked: Vec<_> = file["roles"]
        .as_table()
        .unwrap()
        .iter()
        .map(|(role, rank)| (role.as_str(), rank.as_integer().unwrap()))
        .collect();
    let mut ours: Vec<_> = CONFIG
        .roles
        .iter()
        .map(|(role, rank)| (*role, i64::from(*rank)))
        .collect();
    ours.sort_unstable();
    let mut ranked = ranked;
    ranked.sort_unstable();
    assert_eq!(ours, ranked);
}

#[test]
fn the_committed_migration_makes_the_shared_tables() {
    assert!(
        include_str!("../../migrations/0026_blue_eel_agent_access.sql")
            .contains(&feedback_worker::agent::migration().unwrap()),
        "regenerate migrations/0026_blue_eel_agent_access.sql from feedback_worker::agent::migration()"
    );
}

#[test]
fn an_approve_link_leads_to_the_page_in_blue_eel() {
    let origins = "https://blue-eel.test https://preview.test";
    assert_eq!(
        approve_page("/agent-access/ABCD-2345", origins).as_deref(),
        Some("https://blue-eel.test/agent-access#ABCD-2345")
    );
    for path in [
        "/agent-access",
        "/agent-access/",
        "/agent-access/ABCD-2345/x",
        "/agent-access//evil.test",
        "/agent-access/abcd-2345",
        "/agent-accessABCD-2345",
        "/api/me",
    ] {
        assert_eq!(approve_page(path, origins), None, "{path}");
    }
    assert_eq!(approve_page("/agent-access/ABCD-2345", ""), None);
}

#[test]
fn the_limit_the_config_names_is_in_wrangler_toml() {
    let wrangler: toml::Table = include_str!("../../wrangler.toml").parse().unwrap();
    let limits = wrangler["ratelimits"].as_array().unwrap();
    assert!(
        limits
            .iter()
            .any(|l| l["name"].as_str() == Some(CONFIG.limiter))
    );
}

#[test]
fn an_expert_who_hasnt_accepted_the_newest_agreement_is_left_out() {
    let db = everything();
    db.write_sql("UPDATE blue_eel_expert_asks SET agreement = NULL WHERE sub = 'auth0|ben'");
    let access = with_expert();
    let admins = run(admins(&access)).unwrap();
    let read = run(own(&db, &window(None), |sub| admins.contains(sub))).unwrap();
    let kinds: Vec<&str> = read.items.iter().map(|i| i.kind.as_str()).collect();
    // Ben's letter note and his reply to Ana's answer are gone.
    assert!(!kinds.contains(&LetterView::KIND), "{kinds:?}");
    assert_eq!(kinds.len(), 3);
    let text = serde_json::to_string(&read.items).unwrap();
    assert!(
        !text.contains("The bowl is too low.") && !text.contains("For most."),
        "{text}"
    );
    assert!(text.contains("It helps."), "{text}");
}
