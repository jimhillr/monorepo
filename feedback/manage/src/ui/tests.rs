//! The inbox pages drawn on the server.

use feedback_model::{State, SupportReply};

use super::*;

const ID: &str = "0123456789abcdef0123456789abcdef";

fn subjects() -> Vec<Topic> {
    vec![
        Topic::new("using", "Using Blue Eel"),
        Topic::new("other", "Something else"),
    ]
}

fn feedback() -> FeedbackItem {
    FeedbackItem {
        id: "a1".into(),
        at: "2026-12-22T20:00:00Z".into(),
        build: "abc1234".into(),
        page: "/letters/a".into(),
        topic: "using".into(),
        rating: Some(4),
        note: Some("The a is hard".into()),
    }
}

fn request(state: State) -> RequestItem {
    RequestItem {
        id: ID.into(),
        subject: "using".into(),
        page: "/letters/a".into(),
        question: "How do I reset the letter?".into(),
        state,
        asked_at: "2026-12-22T20:00:00Z".into(),
        updated_at: "2026-12-22T20:00:00Z".into(),
    }
}

fn thread(state: State) -> SupportThread {
    SupportThread {
        id: ID.into(),
        subject: "using".into(),
        page: "/letters/a".into(),
        question: "How do I reset the letter?".into(),
        asked_at: "2026-12-22T20:00:00Z".into(),
        state,
        replies: vec![SupportReply {
            request: ID.into(),
            at: "2026-12-22T21:00:00Z".into(),
            from: From::Staff,
            text: "Press Clear, then trace again.".into(),
        }],
    }
}

#[component]
fn FeedbackHarness(list: Option<Answer<Vec<FeedbackItem>>>) -> Element {
    rsx! {
        FeedbackInboxView { topics: subjects(), topic: None, list, on_topic: |_| {} }
    }
}

fn render_feedback(list: Option<Answer<Vec<FeedbackItem>>>) -> String {
    let mut dom = VirtualDom::new_with_props(FeedbackHarness, FeedbackHarnessProps { list });
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

#[component]
fn SupportHarness(
    filter: Filter,
    list: Option<Answer<Vec<RequestItem>>>,
    opened: Opened,
    draft: String,
) -> Element {
    rsx! {
        SupportInboxView {
            subjects: subjects(),
            filter,
            list,
            opened,
            draft,
            busy: false,
            on_filter: |_| {},
            on_open: |_| {},
            on_back: |()| {},
            on_draft: |_| {},
            on_act: |_| {},
        }
    }
}

fn render_support(
    filter: Filter,
    list: Option<Answer<Vec<RequestItem>>>,
    opened: Opened,
    draft: &str,
) -> String {
    let mut dom = VirtualDom::new_with_props(
        SupportHarness,
        SupportHarnessProps {
            filter,
            list,
            opened,
            draft: draft.into(),
        },
    );
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

#[test]
fn the_feedback_inbox_lists_what_people_sent() {
    let html = render_feedback(Some(Answer::Got(vec![feedback()])));
    assert!(html.contains("1 piece of feedback."), "{html}");
    assert!(html.contains("Using Blue Eel, 2026-12-22T20:00:00Z, on /letters/a, build abc1234"));
    assert!(html.contains("Rated 4 of 5"));
    assert!(html.contains("The a is hard"));
    assert!(html.contains(r#"<label for="feedback-topic""#));
    assert!(html.contains("Every topic"));
    assert!(render_feedback(None).contains("Loading feedback"));
    assert!(render_feedback(Some(Answer::Got(Vec::new()))).contains("No feedback yet."));
}

#[test]
fn a_refused_inbox_says_why_in_plain_words() {
    let html = render_feedback(Some(Answer::Refused {
        status: 403,
        words: "x".into(),
    }));
    assert!(
        html.contains("Only the people who answer support can see this."),
        "{html}"
    );
    let html = render_support(
        Filter::Open,
        Some(Answer::Refused {
            status: 403,
            words: "x".into(),
        }),
        Opened::Nothing,
        "",
    );
    assert!(
        html.contains("Only the people who answer support can see this."),
        "{html}"
    );
}

#[test]
fn the_support_inbox_lists_requests_by_state() {
    let html = render_support(
        Filter::Open,
        Some(Answer::Got(vec![request(State::Open)])),
        Opened::Nothing,
        "",
    );
    assert!(html.contains("1 request."), "{html}");
    assert!(
        html.contains("Using Blue Eel, asked 2026-12-22T20:00:00Z on /letters/a. Waiting for us.")
    );
    assert!(html.contains("How do I reset the letter?"));
    assert!(html.contains(
        r#"aria-label="Open the request about Using Blue Eel, asked 2026-12-22T20:00:00Z""#
    ));
    for filter in Filter::ALL {
        assert!(html.contains(filter.label()), "{}", filter.label());
    }
    assert_eq!(html.matches(r#"aria-pressed="true""#).count(), 1);
    assert!(!html.contains("The request"), "nothing opened: {html}");
    let empty = render_support(
        Filter::Open,
        Some(Answer::Got(Vec::new())),
        Opened::Nothing,
        "",
    );
    assert!(empty.contains("Nothing is waiting for us."));
}

#[test]
fn an_opened_request_shows_every_reply_and_an_answer_box() {
    let html = render_support(
        Filter::Open,
        Some(Answer::Got(vec![request(State::Open)])),
        Opened::Thread(Answer::Got(thread(State::Open))),
        "",
    );
    assert!(html.contains("They asked"), "{html}");
    assert!(html.contains("We answered, 2026-12-22T21:00:00Z"));
    assert!(html.contains("Press Clear, then trace again."));
    assert!(html.contains(r#"<label for="manage-answer""#));
    assert!(html.contains("Close the request"));
    assert!(html.contains("Back to the list"));
    // Nothing typed yet, so Send answer is off.
    assert!(
        html.contains(r"disabled=true") || html.contains(r#"disabled="true""#),
        "{html}"
    );
    let typed = render_support(
        Filter::Open,
        None,
        Opened::Thread(Answer::Got(thread(State::Open))),
        "Try the eraser.",
    );
    assert!(typed.contains("1985 characters left"), "{typed}");
}

#[test]
fn a_closed_request_takes_no_answer() {
    let html = render_support(
        Filter::Closed,
        None,
        Opened::Thread(Answer::Got(thread(State::Closed))),
        "",
    );
    assert!(html.contains("Closed: no more replies."), "{html}");
    assert!(!html.contains("manage-answer"));
    assert!(!html.contains("Close the request"));
    let loading = render_support(Filter::Open, None, Opened::Loading(ID.into()), "");
    assert!(loading.contains("Opening the request…"));
}
