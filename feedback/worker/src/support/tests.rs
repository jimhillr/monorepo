use feedback_model::{CLOSE_AFTER_MS, Created, DELETE_AFTER_MS, From, State};
use product_db::{Statement, Write, check_statement};

use super::*;

const CONFIG: SupportConfig = SupportConfig {
    product: "blue-eel",
    subjects: &["using", "account", "other"],
    limiter: "FEEDBACK_LIMITER",
};
const ORIGIN: &str = "https://blue-eel.jimhillr.com";
const ASK: &str = r#"{"product":"blue-eel","build":"abc1234","page":"/letters/a?learner=Sam","subject":"using","question":"How do I reset the letter? Mail dad@example.com"}"#;
const ID: &str = "0123456789abcdef0123456789abcdef";
const SECRET: &str = "fedcba9876543210fedcba9876543210";
const NOW: i64 = 1_766_433_600_000;

fn from_page(name: &str) -> Option<String> {
    match name {
        "origin" => Some(ORIGIN.into()),
        "sec-fetch-site" => Some("same-origin".into()),
        "content-type" => Some("application/json".into()),
        _ => None,
    }
}

fn status<T>(outcome: &Support<T>) -> u16 {
    match outcome {
        Support::Refuse { status, .. } => *status,
        Support::Drop | Support::Act(_) => 202,
    }
}

fn row(state: State) -> RequestRow {
    RequestRow {
        id: ID.into(),
        secret_hash: hash_secret(SECRET),
        build: "abc1234".into(),
        page: "/letters/a".into(),
        subject: "using".into(),
        question: "How do I reset the letter?".into(),
        state: state.as_str().into(),
        created_at: NOW,
        updated_at: NOW,
        closed_at: None,
    }
}

fn sql(write: &Write) -> String {
    let statement = match write {
        Write::Insert(q) => Statement::insert(q),
        Write::Update(q) => Statement::update(q),
        Write::Delete(q) => Statement::delete(q),
    }
    .unwrap();
    check_statement(&statement).unwrap();
    statement.sql().to_owned()
}

#[test]
fn a_request_from_the_products_page_is_kept_without_contact_details() {
    // FDBK-003 and FDBK-010: the question loses the email address, the
    // page its query string, and only the secret's hash is kept.
    let Support::Act(request) = check_ask(&CONFIG, "POST", ORIGIN, from_page, ASK.as_bytes())
    else {
        panic!("not kept");
    };
    assert_eq!(request.question, "How do I reset the letter? Mail [email]");
    assert_eq!(request.page, "/letters/a");
    let insert = ask_insert(&request, ID, &hash_secret(SECRET), NOW);
    let statement = Statement::insert(&insert).unwrap();
    assert_eq!(
        statement.sql(),
        "INSERT INTO support_requests (id, secret_hash, build, page, subject, question, state, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)"
    );
    let values = format!("{:?}", statement.values());
    assert!(!values.contains(SECRET), "{values}");
    assert!(values.contains(&hash_secret(SECRET)), "{values}");
}

#[test]
fn support_requests_are_same_origin_json_for_this_product() {
    let other = |name: &str| {
        if name == "origin" {
            Some("https://evil.example".into())
        } else {
            from_page(name)
        }
    };
    assert_eq!(
        status(&check_ask(&CONFIG, "POST", ORIGIN, other, ASK.as_bytes())),
        403
    );
    assert_eq!(
        status(&check_ask(&CONFIG, "GET", ORIGIN, from_page, b"")),
        405
    );
    let bear = ASK.replace("blue-eel", "bear-down");
    assert_eq!(
        check_ask(&CONFIG, "POST", ORIGIN, from_page, bear.as_bytes()),
        Support::Refuse {
            status: 400,
            message: "the request is for another product".into()
        }
    );
    let email = ASK.replace(r#""subject""#, r#""email":"a@b.co","subject""#);
    assert_eq!(
        status(&check_ask(
            &CONFIG,
            "POST",
            ORIGIN,
            from_page,
            email.as_bytes()
        )),
        400
    );
    let synthetic = |name: &str| {
        if name == "x-jimhillr-synthetic" {
            Some("1".into())
        } else {
            from_page(name)
        }
    };
    assert_eq!(
        check_ask(&CONFIG, "POST", ORIGIN, synthetic, ASK.as_bytes()),
        Support::Drop
    );
}

#[test]
fn only_the_secret_opens_the_request() {
    // FDBK-010: without the link no one can read the request.
    let stored = hash_secret(SECRET);
    assert_eq!(stored.len(), 64);
    assert!(secret_matches(&stored, SECRET));
    assert!(!secret_matches(&stored, ID));
    assert!(!secret_matches(&stored, ""));
    assert_ne!(hash_secret(SECRET), hash_secret(ID));
}

#[test]
fn reading_and_replying_take_the_secret_in_the_body() {
    let read = format!(r#"{{"id":"{ID}","secret":"{SECRET}"}}"#);
    let Support::Act(link) = check_link(READ_PATH, "POST", ORIGIN, from_page, read.as_bytes())
    else {
        panic!("not read");
    };
    assert_eq!(link.id, ID);
    assert_eq!(
        status(&check_link(
            REPLY_PATH,
            "POST",
            ORIGIN,
            from_page,
            read.as_bytes()
        )),
        400
    );
    let reply =
        format!(r#"{{"id":"{ID}","secret":"{SECRET}","text":"Thanks, call 312 555 1234"}}"#);
    let Support::Act(link) = check_link(REPLY_PATH, "POST", ORIGIN, from_page, reply.as_bytes())
    else {
        panic!("not a reply");
    };
    assert_eq!(link.text.as_deref(), Some("Thanks, call [number]"));
    assert_eq!(
        status(&check_link(
            READ_PATH,
            "POST",
            ORIGIN,
            from_page,
            reply.as_bytes()
        )),
        400
    );
    assert_eq!(
        status(&check_link(
            "/api/support/delete",
            "POST",
            ORIGIN,
            from_page,
            read.as_bytes()
        )),
        404
    );
}

#[test]
fn the_link_shows_the_request_and_every_reply() {
    let replies = [
        ReplyRow {
            id: "r1".into(),
            request: ID.into(),
            author: "staff".into(),
            text: "Open Settings, then Reset.".into(),
            created_at: NOW + 60_000,
        },
        ReplyRow {
            id: "r2".into(),
            request: ID.into(),
            author: "user".into(),
            text: "That worked.".into(),
            created_at: NOW + 120_000,
        },
    ];
    let thread = thread(&row(State::Open), &replies);
    assert_eq!(thread.asked_at, "2025-12-22T20:00:00Z");
    assert_eq!(thread.state, State::Open);
    assert_eq!(thread.replies.len(), 2);
    assert_eq!(thread.replies[0].from, From::Staff);
    assert_eq!(thread.replies[1].from, From::User);
    assert_eq!(thread.replies[1].at, "2025-12-22T20:02:00Z");
    let json = serde_json::to_string(&thread).unwrap();
    assert!(!json.contains("secret"), "{json}");
}

#[test]
fn a_reply_moves_the_request_to_whoever_answers_next() {
    let writes = user_reply(&row(State::Answered), "Still stuck", "r3", NOW).unwrap();
    assert_eq!(writes.len(), 2);
    assert!(sql(&writes[0]).starts_with("INSERT INTO support_replies"));
    assert_eq!(
        sql(&writes[1]),
        "UPDATE support_requests SET state = ?1, updated_at = ?2 WHERE id = ?3 AND state <> ?4"
    );
    let Write::Update(update) = &writes[1] else {
        panic!("not an update")
    };
    let values = format!("{:?}", Statement::update(update).unwrap().values());
    assert!(values.contains(r#"Text("open")"#), "{values}");
    let staff = staff_reply(ID, "Try Settings.", "r4", NOW);
    let Write::Update(update) = &staff[1] else {
        panic!("not an update")
    };
    let values = format!("{:?}", Statement::update(update).unwrap().values());
    assert!(values.contains(r#"Text("answered")"#), "{values}");
}

#[test]
fn a_closed_request_takes_no_more_replies() {
    assert_eq!(
        user_reply(&row(State::Closed), "Hello?", "r5", NOW)
            .unwrap_err()
            .0,
        409
    );
}

#[test]
fn answered_requests_close_after_30_days_and_go_after_12_months() {
    // The plan's retention: closed 30 days after an answer with no reply,
    // deleted 12 months after closing, replies first.
    let stale = Statement::update(&close_stale(NOW)).unwrap();
    assert_eq!(
        stale.sql(),
        "UPDATE support_requests SET state = ?1, closed_at = ?2 WHERE state = ?3 AND updated_at < ?4"
    );
    assert!(
        format!("{:?}", stale.values()).contains(&format!("Int({})", NOW - CLOSE_AFTER_MS)),
        "{:?}",
        stale.values()
    );
    let old = Statement::select(&expired(NOW)).unwrap();
    assert!(
        old.sql()
            .starts_with("SELECT id FROM support_requests WHERE state = ?1 AND closed_at < ?2"),
        "{}",
        old.sql()
    );
    assert!(format!("{:?}", old.values()).contains(&format!("Int({})", NOW - DELETE_AFTER_MS)));
    let gone = delete_request(ID);
    assert_eq!(
        sql(&gone[0]),
        "DELETE FROM support_replies WHERE request = ?1"
    );
    assert_eq!(sql(&gone[1]), "DELETE FROM support_requests WHERE id = ?1");
}

#[test]
fn the_inbox_never_reads_the_secrets_hash() {
    let all = Statement::select(&inbox(None)).unwrap();
    assert!(!all.sql().contains("secret_hash"), "{}", all.sql());
    assert!(
        all.sql().contains("ORDER BY updated_at DESC"),
        "{}",
        all.sql()
    );
    let open = Statement::select(&inbox(Some(State::Open))).unwrap();
    assert!(open.sql().contains("WHERE state = ?1"), "{}", open.sql());
    let closed = Statement::update(&close(ID, NOW)).unwrap();
    assert!(
        closed
            .sql()
            .starts_with("UPDATE support_requests SET state = ?1")
    );
}

#[test]
fn the_migration_makes_both_tables() {
    let sql = migration().unwrap();
    assert!(
        sql.contains("CREATE TABLE IF NOT EXISTS support_requests"),
        "{sql}"
    );
    assert!(
        sql.contains("CREATE TABLE IF NOT EXISTS support_replies"),
        "{sql}"
    );
    assert_eq!(sql, include_str!("../../migrations/0002_support.sql"));
}

#[test]
fn private_links_are_well_formed() {
    let created = Created {
        id: ID.into(),
        secret: SECRET.into(),
    };
    assert!(created.is_well_formed());
    assert_eq!(Created::from_link(&created.link()), Some(created));
}
