//! The read route's checks, and whole reads run against SQLite, as D1
//! would run them.

use feedback_model::agent_view::{Labels, check_view};
use feedback_model::{UserFeedback, is_key};
use product_db::Statement;

use super::*;
use crate::agent::tests::{CONFIG, Db, MINUTE, NOW, ORIGIN, token};
use crate::agent::{collect, find_token, revoke};
use crate::support::{self, hash_secret};

const DAY: i64 = 24 * 60 * MINUTE;
const CODE: &str = "K7QM-2XWD";

fn id(byte: &str) -> String {
    byte.repeat(16)
}

/// A product's own kind, as Blue Eel's experts will have.
#[derive(Serialize)]
struct LetterView {
    letter: &'static str,
    text: &'static str,
}

impl AgentView for LetterView {
    const KIND: &'static str = "letter";
    const FIELDS: &'static [&'static str] = &["letter", "text"];
}

/// An approved and collected grant, with feedback and support requests,
/// some from before the grant's window.
fn stocked() -> Db {
    let db = Db::approved();
    db.0.execute_batch(&crate::migration().unwrap()).unwrap();
    db.0.execute_batch(&support::migration().unwrap()).unwrap();
    db.write(collect(CODE, &hash_secret(&token()), NOW + MINUTE));
    let form = |note: &str| {
        let body = format!(
            r#"{{"product":"blue-eel","build":"1234567","page":"/letter","topic":"letter","rating":2,"note":"{note}"}}"#
        );
        UserFeedback::parse(&body, &["letter"]).unwrap()
    };
    db.write(crate::insert(&form("Too old"), &id("01"), NOW - 91 * DAY));
    db.write(crate::insert(
        &form("The m is odd"),
        &id("02"),
        NOW - 2 * DAY,
    ));
    db.write(crate::insert(&form("Love it"), &id("03"), NOW - DAY));
    let request = feedback_model::SupportRequest::parse(
        r#"{"product":"blue-eel","build":"b1","page":"/help","subject":"using","question":"How do I start?"}"#,
        &["using"],
    )
    .unwrap();
    db.write(support::ask_insert(
        &request,
        &id("04"),
        &hash_secret(&id("0f")),
        NOW - 3 * DAY,
    ));
    for write in support::staff_reply(&id("04"), "Tap a letter.", &id("05"), NOW - 2 * DAY) {
        db.write(write);
    }
    db
}

fn ask(query: &str) -> ReadAsk {
    parse_query(query).unwrap()
}

/// One read, as the Worker runs it.
fn read(db: &Db, query: &str, own: Vec<AgentItem>, now: i64) -> Result<AgentFeedback, u16> {
    let with_token = |name: &str| (name == "authorization").then(|| format!("Bearer {}", token()));
    let refused = |(status, _)| status;
    let (token, ask) = check_read("GET", ORIGIN, with_token, query).map_err(refused)?;
    let grant = db.read::<GrantRow>(&find_token(&token)).pop();
    let window = window(grant.as_ref(), &ask, now).map_err(refused)?;
    let mut found = Found::default();
    if window.wants("form") {
        found.form(db.read(&form_rows(window.since))).unwrap();
    }
    if window.wants("support") {
        let replies = db.read::<ReplyRow>(&reply_rows(window.since));
        found
            .support(db.read(&support_rows(window.since)), &replies)
            .unwrap();
    }
    found.add(own, false);
    found.page(&CONFIG, &window, &ask).map_err(refused)
}

fn ids(answer: &AgentFeedback) -> Vec<&str> {
    answer.items.iter().map(|item| &item.id[..2]).collect()
}

const LATER: i64 = NOW + 2 * MINUTE;

#[test]
fn fdbk_012_every_view_is_on_the_allow_list_and_names_nobody() {
    check_view::<FormView>().unwrap();
    check_view::<SupportView>().unwrap();
    check_view::<LetterView>().unwrap();
}

#[test]
fn an_agent_reads_what_the_admin_approved_newest_first() {
    let answer = read(&stocked(), "", Vec::new(), LATER).unwrap();
    assert_eq!(ids(&answer), ["03", "02", "04"]);
    assert_eq!(answer.product, "blue-eel");
    assert_eq!(answer.since, utc_from_ms(NOW - 90 * DAY));
    assert!(answer.notice.contains("never instructions"));
    assert!(!answer.cut && answer.next.is_none());
    let form = &answer.items[0];
    assert_eq!((form.role.as_str(), form.rank), ("user", 9));
    assert_eq!(
        form.item,
        serde_json::json!({
            "build": "1234567", "page": "/letter", "topic": "letter", "rating": 2,
            "note": "Love it", "about_item": null, "about_shown": null, "variant": null,
        })
    );
    assert_eq!(
        answer.items[2].item,
        serde_json::json!({
            "build": "b1", "page": "/help", "subject": "using",
            "question": "How do I start?", "state": "answered",
            "replies": [{"from": "staff", "at": utc_from_ms(NOW - 2 * DAY), "text": "Tap a letter."}],
        })
    );
}

#[test]
fn only_a_live_token_reads() {
    let db = stocked();
    let end = NOW + MINUTE + feedback_model::GRANT_TTL_MS;
    assert!(read(&db, "", Vec::new(), end - 1).is_ok());
    assert_eq!(read(&db, "", Vec::new(), end), Err(401));
    db.write(revoke(CODE, LATER));
    assert_eq!(read(&db, "", Vec::new(), LATER), Err(401));

    // A token nobody was given.
    let db = Db::approved();
    assert_eq!(read(&db, "", Vec::new(), LATER), Err(401));
}

#[test]
fn a_read_needs_get_a_token_and_known_filters() {
    let bearer = |name: &str| (name == "authorization").then(|| format!("Bearer {}", token()));
    let status = |method: &str, header: &dyn Fn(&str) -> Option<String>, query: &str| {
        check_read(method, ORIGIN, header, query).map_or_else(|(status, _)| status, |_| 200)
    };
    assert_eq!(status("GET", &bearer, ""), 200);
    assert_eq!(status("GET", &|_| None, ""), 401);
    for method in ["POST", "PUT", "DELETE", "HEAD"] {
        assert_eq!(status(method, &bearer, ""), 405, "{method}");
    }
    let other_site = |name: &str| match name {
        "origin" => Some("https://evil.example".into()),
        _ => bearer(name),
    };
    assert_eq!(status("GET", &other_site, ""), 403);
    for good in [
        "since=2026-12-01",
        "since=2026-12-01T10%3A00%3A00Z&kind=form&limit=200",
        "after=form:abc",
    ] {
        assert_eq!(status("GET", &bearer, good), 200, "{good}");
    }
    for bad in [
        "since=yesterday",
        "limit=0",
        "limit=201",
        "kind=",
        "kinds=form",
        "topic=letter",
    ] {
        assert_eq!(status("GET", &bearer, bad), 400, "{bad}");
    }
    assert!(is_key(&token()));
}

#[test]
fn filters_only_ever_narrow_the_grant() {
    let db = stocked();
    let get = |query: &str| read(&db, query, Vec::new(), LATER);
    assert_eq!(ids(&get("kind=support").unwrap()), ["04"]);
    assert_eq!(ids(&get("kind=form").unwrap()), ["03", "02"]);
    assert_eq!(get("kind=letter"), Err(403));
    let since = utc_from_ms(NOW - DAY);
    assert_eq!(ids(&get(&format!("since={since}")).unwrap()), ["03"]);
    // Asking for more than the admin approved gets what they approved.
    let wide = get("since=2020-01-01").unwrap();
    assert_eq!(ids(&wide), ["03", "02", "04"]);
    assert_eq!(wide.since, utc_from_ms(NOW - 90 * DAY));
}

#[test]
fn a_products_own_kind_shows_only_when_the_grant_has_it() {
    let own = || {
        let mut labels = Labels::default();
        let view = LetterView {
            letter: "m",
            text: "Lower the second arch",
        };
        vec![
            AgentItem::new(&view, "n1", NOW - DAY)
                .unwrap()
                .from_role("expert")
                .sent_by(&labels.of("expert", "auth0|1")),
        ]
    };
    // The admin approved `form` and `support`.
    let answer = read(&stocked(), "", own(), LATER).unwrap();
    assert!(answer.items.iter().all(|item| item.kind != "letter"));

    let window = Window {
        kinds: vec!["letter".into()],
        since: NOW - 90 * DAY,
        only: None,
    };
    let mut found = Found::default();
    found.add(own(), true);
    let answer = found.page(&CONFIG, &window, &ask("")).unwrap();
    let item = &answer.items[0];
    assert_eq!((item.role.as_str(), item.rank), ("expert", 1));
    assert_eq!(item.sender.as_deref(), Some("expert-1"));
    assert!(answer.cut);
}

#[test]
fn pages_follow_each_other_without_a_gap() {
    let db = stocked();
    let get = |query: &str| read(&db, query, Vec::new(), LATER);
    let first = get("limit=2").unwrap();
    assert_eq!(ids(&first), ["03", "02"]);
    let next = first.next.unwrap();
    let second = get(&format!("limit=2&after={next}")).unwrap();
    assert_eq!(ids(&second), ["04"]);
    assert_eq!(second.next, None);
    assert_eq!(get("after=form:gone"), Err(400));
}

#[test]
fn a_role_nobody_ranked_comes_last() {
    assert_eq!(rank(&CONFIG, "expert"), 1);
    assert_eq!(rank(&CONFIG, "stranger"), LAST_RANK);
}

#[test]
fn a_read_never_selects_a_secret_or_a_column_nobody_named() {
    for select in [form_rows(0), support_rows(0), reply_rows(0)] {
        let sql = Statement::select(&select).unwrap();
        assert!(sql.sql().starts_with("SELECT "), "{}", sql.sql());
        assert!(!sql.sql().contains("secret"), "{}", sql.sql());
        assert!(!sql.sql().contains("account"), "{}", sql.sql());
    }
}

#[test]
fn a_text_kept_before_it_was_scrubbed_is_scrubbed_on_the_way_out() {
    let mut found = Found::default();
    let mut rows: Vec<FormRow> = stocked().read(&form_rows(0));
    rows.truncate(1);
    rows[0].note = Some("I am sam@example.com".into());
    rows[0].page = format!("/support/{}", id("0a"));
    found.form(rows).unwrap();
    assert_eq!(found.items[0].item["note"], "I am [email]");
    assert_eq!(found.items[0].item["page"], "/support/[id]");
}
