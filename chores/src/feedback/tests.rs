use feedback_model::agent_view::{AgentFeedback, AgentItem, AgentView, UNTRUSTED};
use feedback_model::{AccessAsk, AccessPoll, AccessStarted, AccessState};

use super::*;

const ORIGIN: &str = "https://blue-eel.jimhillr.com";

fn answer(status: u16, body: &impl serde::Serialize) -> Answer {
    Answer {
        status,
        body: serde_json::to_string(body).unwrap(),
    }
}

fn asked(link: &str) -> Value {
    serde_json::to_value(AccessStarted {
        code: "K7QM-2XWD".into(),
        approve_link: link.into(),
        secret: "0f".repeat(16),
        expires_at: "2026-12-23T10:10:00Z".into(),
        poll_seconds: 15,
    })
    .unwrap()
}

fn args(out: Option<PathBuf>) -> ReadArgs {
    ReadArgs {
        product: "blue-eel".into(),
        reason: "Triage".into(),
        since: None,
        kind: None,
        url: None,
        out,
    }
}

#[test]
fn what_it_sends_is_what_the_product_accepts() {
    let ask = AccessAsk::parse(&ask_body("blue-eel", "Triage").to_string()).unwrap();
    assert_eq!(ask.product, "blue-eel");
    let started = started(ORIGIN, &asked(&format!("{ORIGIN}/manage/x"))).unwrap();
    let poll = AccessPoll::parse(&poll_body(&started).to_string()).unwrap();
    assert_eq!(poll.code, "K7QM-2XWD");
}

#[test]
fn the_admin_gets_the_link_in_a_code_block_and_never_the_secret() {
    let link = format!("{ORIGIN}/manage/agent-access/K7QM-2XWD");
    let started = started(ORIGIN, &asked(&link)).unwrap();
    let text = instructions("blue-eel", &started);
    assert!(text.contains(&format!("```\n{link}\n```")), "{text}");
    assert!(!text.contains(&started.secret));
}

#[test]
fn a_link_to_another_site_is_refused() {
    for link in [
        "https://evil.example/x",
        "https://blue-eel.jimhillr.com.evil.example/x",
    ] {
        assert!(started(ORIGIN, &asked(link)).is_err(), "{link}");
    }
}

#[test]
fn a_poll_waits_takes_the_token_or_says_why_not() {
    let poll = |state: AccessState| polled(&answer(200, &state));
    assert_eq!(poll(AccessState::Pending).unwrap(), Poll::Wait);
    let granted = AccessState::Granted {
        token: "a1".repeat(16),
        expires_at: "2026-12-23T11:00:00Z".into(),
    };
    assert_eq!(poll(granted).unwrap(), Poll::Token("a1".repeat(16)));
    assert!(poll(AccessState::Denied).is_err());
    assert!(poll(AccessState::Expired).is_err());
    assert_eq!(polled(&answer(429, &"busy")).unwrap(), Poll::Wait);
    assert_eq!(polled(&answer(503, &"")).unwrap(), Poll::Wait);
    assert_eq!(polled(&answer(0, &"")).unwrap(), Poll::Wait);
    assert!(polled(&answer(404, &"no request")).is_err());
}

#[derive(serde::Serialize)]
struct Note {
    text: &'static str,
}

impl AgentView for Note {
    const KIND: &'static str = "form";
    const FIELDS: &'static [&'static str] = &["text"];
}

fn page(id: &str, next: Option<&str>) -> Value {
    serde_json::to_value(AgentFeedback {
        product: "blue-eel".into(),
        notice: UNTRUSTED.into(),
        since: "2026-09-24T00:00:00Z".into(),
        items: vec![AgentItem::new(&Note { text: "hi" }, id, 0).unwrap()],
        next: next.map(str::to_owned),
        cut: false,
    })
    .unwrap()
}

#[test]
fn every_page_ends_up_in_one_answer() {
    let mut asked_for = Vec::new();
    let all = read_all(|after| {
        asked_for.push(after.map(str::to_owned));
        Ok(match after {
            None => page("a", Some("form:a")),
            Some("form:a") => page("b", Some("form:b")),
            _ => page("c", None),
        })
    })
    .unwrap();
    assert_eq!(
        asked_for,
        [None, Some("form:a".into()), Some("form:b".into())]
    );
    let read: AgentFeedback = serde_json::from_value(all.clone()).unwrap();
    let ids: Vec<&str> = read.items.iter().map(|item| item.id.as_str()).collect();
    assert_eq!(ids, ["a", "b", "c"]);
    assert_eq!(read.next, None);
    let said = summary(&all, Path::new("/x/blue-eel.json"));
    assert!(said.starts_with("Read 3 form."), "{said}");

    // A product that never stops is an error, not an endless read.
    assert!(read_all(|_| Ok(page("a", Some("form:a")))).is_err());
}

#[test]
fn a_query_escapes_what_it_is_given() {
    assert_eq!(query(None, None, None), "limit=200");
    assert_eq!(
        query(
            Some("2026-12-01T10:00:00Z"),
            Some("form&x=1"),
            Some("form:a")
        ),
        "limit=200&since=2026-12-01T10:00:00Z&kind=form%26x%3D1&after=form:a"
    );
}

#[test]
fn the_origin_is_the_products_over_https() {
    assert_eq!(origin("blue-eel", None).unwrap(), ORIGIN);
    let local = origin("blue-eel", Some("http://localhost:8787/")).unwrap();
    assert_eq!(local, "http://localhost:8787");
    for bad in [
        "http://blue-eel.jimhillr.com",
        "http://localhost.evil.example",
        "https://",
        "https://a@evil.example",
        "https://a.example/path",
        "blue-eel.jimhillr.com",
    ] {
        assert!(origin("blue-eel", Some(bad)).is_err(), "{bad}");
    }
    assert!(origin("evil.example/", None).is_err());
}

#[test]
fn the_answer_is_never_written_in_the_repo() {
    let repo = tempfile::tempdir().unwrap();
    let elsewhere = tempfile::tempdir().unwrap();
    let inside = args(Some(repo.path().join("evals/feedback.json")));
    assert!(out_path(repo.path(), &inside).is_err());
    let out = elsewhere.path().join("a/feedback.json");
    assert_eq!(
        out_path(repo.path(), &args(Some(out.clone()))).unwrap(),
        out
    );
}

#[cfg(unix)]
#[test]
fn only_this_user_can_read_the_answer() {
    use std::os::unix::fs::PermissionsExt as _;
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("feedback.json");
    std::fs::write(&path, "old").unwrap();
    write_private(&path, "new").unwrap();
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "new");
    let mode = std::fs::metadata(&path).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o600);
}

#[test]
fn the_token_goes_to_curl_on_stdin_only() {
    let config = http::config("GET", "https://x.example/a", Some("t0k"), None);
    assert!(config.contains("Authorization: Bearer t0k"));
    assert!(!config.contains("location"));
}

#[test]
fn a_refusal_is_said_in_short_words() {
    let refused = |status, body: &str| {
        Answer {
            status,
            body: body.into(),
        }
        .problem()
    };
    assert_eq!(refused(403, "the admin didn't"), "403 the admin didn't");
    assert_eq!(refused(502, "<html><body>"), "502");
    assert_eq!(refused(0, ""), "no answer");
}
