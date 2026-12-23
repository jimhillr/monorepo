use feedback_model::{From, State};
use feedback_worker::support::{RequestRow, hash_secret};
use product_db::{Statement, Write, check_statement};

use super::*;
use crate::wire::Query;

const ID: &str = "0123456789abcdef0123456789abcdef";
const REPLY: &str = "fedcba9876543210fedcba9876543210";
const NOW: i64 = 1_766_433_600_000;
const JSON: Option<&str> = Some("application/json");

fn request(state: State) -> RequestRow {
    RequestRow {
        id: ID.into(),
        secret_hash: hash_secret("fedcba9876543210fedcba9876543210"),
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

fn write_sql(write: &Write) -> String {
    let statement = match write {
        Write::Insert(q) => Statement::insert(q),
        Write::Update(q) => Statement::update(q),
        Write::Delete(q) => Statement::delete(q),
    }
    .unwrap();
    check_statement(&statement).unwrap();
    statement.sql().to_owned()
}

fn select_sql(select: &Select) -> String {
    let statement = Statement::select(select).unwrap();
    check_statement(&statement).unwrap();
    statement.sql().to_owned()
}

fn post(body: &str) -> Result<Staff, (u16, &'static str)> {
    route(true, "POST", SUPPORT_PATH, "", JSON, body.as_bytes())
}

#[test]
fn only_staff_get_past_the_door() {
    let answer = format!(r#"{{"action":"answer","id":"{ID}","text":"Hi"}}"#);
    for (method, path, body) in [
        ("GET", FEEDBACK_PATH, ""),
        ("GET", SUPPORT_PATH, ""),
        ("POST", SUPPORT_PATH, answer.as_str()),
        ("GET", "/api/manage/other", ""),
    ] {
        assert_eq!(
            route(false, method, path, "", JSON, body.as_bytes()),
            Err((403, NOT_STAFF)),
            "{method} {path}"
        );
    }
}

#[test]
fn staff_read_lists_and_requests() {
    assert_eq!(
        route(true, "GET", FEEDBACK_PATH, "topic=letter", None, b""),
        Ok(Staff::Read(Query::Feedback {
            topic: Some("letter".into())
        }))
    );
    assert_eq!(
        route(true, "GET", SUPPORT_PATH, "state=open", None, b""),
        Ok(Staff::Read(Query::Inbox {
            state: Some(State::Open)
        }))
    );
    assert_eq!(
        route(true, "GET", SUPPORT_PATH, &format!("id={ID}"), None, b""),
        Ok(Staff::Read(Query::Open { id: ID.into() }))
    );
}

#[test]
fn staff_answer_and_close_with_a_checked_json_action() {
    assert_eq!(
        post(&format!(
            r#"{{"action":"answer","id":"{ID}","text":" Press Clear. "}}"#
        )),
        Ok(Staff::Act(Action::Answer {
            id: ID.into(),
            text: "Press Clear.".into()
        }))
    );
    assert_eq!(
        post(&format!(r#"{{"action":"close","id":"{ID}"}}"#)),
        Ok(Staff::Act(Action::Close { id: ID.into() }))
    );
}

#[test]
fn a_bad_staff_request_is_refused_with_its_reason() {
    let close = format!(r#"{{"action":"close","id":"{ID}"}}"#);
    let status = |r: Result<Staff, (u16, &'static str)>| r.unwrap_err().0;
    assert_eq!(
        status(route(
            true,
            "POST",
            FEEDBACK_PATH,
            "",
            JSON,
            close.as_bytes()
        )),
        405
    );
    assert_eq!(
        status(route(true, "DELETE", SUPPORT_PATH, "", JSON, b"")),
        405
    );
    assert_eq!(
        status(route(true, "POST", "/api/other", "", JSON, b"")),
        404
    );
    assert_eq!(
        status(route(
            true,
            "POST",
            SUPPORT_PATH,
            "",
            Some("text/plain"),
            close.as_bytes()
        )),
        415
    );
    assert_eq!(
        status(route(
            true,
            "POST",
            SUPPORT_PATH,
            "state=open",
            JSON,
            close.as_bytes()
        )),
        400
    );
    let big = format!(
        r#"{{"action":"answer","id":"{ID}","text":"{}"}}"#,
        "a".repeat(9000)
    );
    assert_eq!(status(post(&big)), 413);
    assert_eq!(status(post("{}")), 400);
    assert_eq!(status(post(r#"{"action":"close","id":"nope"}"#)), 400);
    assert_eq!(
        status(post(&format!(
            r#"{{"action":"answer","id":"{ID}","text":"  "}}"#
        ))),
        400
    );
    assert_eq!(
        status(route(true, "POST", SUPPORT_PATH, "", JSON, &[0xff, 0xfe])),
        400
    );
}

#[test]
fn the_lists_never_read_a_secret_hash() {
    let feedback = select_sql(&feedback_list(Some("letter")));
    assert!(feedback.contains("FROM feedback"), "{feedback}");
    assert!(feedback.contains("ORDER BY created_at DESC"), "{feedback}");
    assert!(feedback.contains("LIMIT 100"), "{feedback}");
    for state in [None, Some(State::Open), Some(State::Closed)] {
        let sql = select_sql(&inbox(state));
        assert!(sql.contains("FROM support_requests"), "{sql}");
        assert!(!sql.contains("secret_hash"), "{sql}");
        assert!(!sql.contains('*'), "{sql}");
    }
}

#[test]
fn rows_become_what_the_inbox_shows() {
    let feedback: FeedbackRow = serde_json::from_str(
        r#"{"id":"a1","build":"abc1234","page":"/letters/a","topic":"letter","rating":4,"note":"Hard [email]","created_at":1766433600000}"#,
    )
    .unwrap();
    let item = feedback.item();
    assert_eq!(item.at, "2025-12-22T20:00:00Z");
    assert_eq!(item.rating, Some(4));
    assert_eq!(item.note.as_deref(), Some("Hard [email]"));

    let row: InboxRow = serde_json::from_str(&format!(
        r#"{{"id":"{ID}","build":"abc1234","page":"/letters/a","subject":"using","question":"How?","state":"answered","created_at":{NOW},"updated_at":{},"closed_at":null}}"#,
        NOW + 60_000
    ))
    .unwrap();
    let item = row.item();
    assert_eq!(item.state, State::Answered);
    assert_eq!(item.asked_at, "2025-12-22T20:00:00Z");
    assert_eq!(item.updated_at, "2025-12-22T20:01:00Z");
}

#[test]
fn a_staff_answer_shows_on_the_private_link() {
    let open = request(State::Open);
    let answer = Action::Answer {
        id: ID.into(),
        text: "Press Clear, then trace again.".into(),
    };
    let writes = act(&answer, Some(&open), REPLY, NOW + 1000).unwrap();
    let sql: Vec<String> = writes.iter().map(write_sql).collect();
    assert!(sql[0].starts_with("INSERT INTO support_replies"), "{sql:?}");
    assert!(sql[1].starts_with("UPDATE support_requests"), "{sql:?}");

    // What the private link reads back after the answer (FDBK-010).
    let reply = ReplyRow {
        id: REPLY.into(),
        request: ID.into(),
        author: "staff".into(),
        text: "Press Clear, then trace again.".into(),
        created_at: NOW + 1000,
    };
    let mut answered = open.clone();
    answered.state = State::Answered.as_str().into();
    let shown = thread(&answered, &[reply]);
    assert_eq!(shown.state, State::Answered);
    assert_eq!(shown.replies.len(), 1);
    assert_eq!(shown.replies[0].from, From::Staff);
    assert_eq!(shown.replies[0].text, "Press Clear, then trace again.");
    assert!(!serde_json::to_string(&shown).unwrap().contains("secret"));
}

#[test]
fn closing_ends_a_request_and_a_closed_one_takes_no_answer() {
    let close = Action::Close { id: ID.into() };
    let writes = act(&close, Some(&request(State::Answered)), REPLY, NOW).unwrap();
    assert_eq!(writes.len(), 1);
    let sql = write_sql(&writes[0]);
    assert!(
        sql.starts_with("UPDATE support_requests SET state"),
        "{sql}"
    );
    assert!(sql.contains("closed_at"), "{sql}");

    let closed = request(State::Closed);
    assert_eq!(act(&close, Some(&closed), REPLY, NOW), Ok(Vec::new()));
    let answer = Action::Answer {
        id: ID.into(),
        text: "Hello".into(),
    };
    assert_eq!(act(&answer, Some(&closed), REPLY, NOW).unwrap_err().0, 409);
    assert_eq!(act(&answer, None, REPLY, NOW).unwrap_err().0, 404);
    assert_eq!(act(&close, None, REPLY, NOW).unwrap_err().0, 404);
}
