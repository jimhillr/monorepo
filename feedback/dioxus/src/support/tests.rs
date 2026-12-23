//! Ask for help and the private link drawn on the server.

use feedback_model::{Created, From, State, SupportReply, SupportThread};
use feedback_widget::Topic;

use super::*;

const ID: &str = "0123456789abcdef0123456789abcdef";
const SECRET: &str = "fedcba9876543210fedcba9876543210";

fn desk() -> Helpdesk {
    Helpdesk {
        name: "blue-eel".into(),
        build: "abc1234".into(),
        subjects: vec![
            Topic::new("using", "Using Blue Eel"),
            Topic::new("other", "Something else"),
        ],
    }
}

fn link() -> Created {
    Created {
        id: ID.into(),
        secret: SECRET.into(),
    }
}

#[component]
fn AskHarness(ask: Ask, status: AskStatus) -> Element {
    let desk = desk();
    let preview = ask.preview(&desk, "/letters/a").ok();
    rsx! {
        AskForHelpView {
            desk,
            ask,
            preview,
            status,
            on_change: |_| {},
            on_send: |()| {},
            on_close: |()| {},
        }
    }
}

fn render_ask(ask: Ask, status: AskStatus) -> String {
    let mut dom = VirtualDom::new_with_props(AskHarness, AskHarnessProps { ask, status });
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

#[component]
fn ThreadHarness(opened: Option<Opened>, has_link: bool) -> Element {
    rsx! {
        SupportThreadView {
            desk: desk(),
            has_link,
            opened,
            reply: String::new(),
            sending: false,
            note: String::new(),
            on_reply: |_| {},
            on_send: |()| {},
        }
    }
}

fn render_thread(opened: Option<Opened>, has_link: bool) -> String {
    let mut dom =
        VirtualDom::new_with_props(ThreadHarness, ThreadHarnessProps { opened, has_link });
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

fn thread(state: State) -> SupportThread {
    SupportThread {
        id: ID.into(),
        subject: "using".into(),
        page: "/letters/a".into(),
        question: "Where is <b>reset</b>?".into(),
        asked_at: "2026-12-22T20:00:00Z".into(),
        state,
        replies: vec![SupportReply {
            request: ID.into(),
            at: "2026-12-22T21:00:00Z".into(),
            from: From::Staff,
            text: "Open Settings, then Reset.".into(),
        }],
    }
}

fn typed() -> Ask {
    Ask {
        subject: Some("using".into()),
        question: "Where is reset? Mail me@example.com".into(),
    }
}

#[test]
fn nothing_is_asked_until_a_subject_and_question_are_given() {
    let html = render_ask(Ask::default(), AskStatus::Ready);
    assert!(html.contains("disabled"), "{html}");
    assert!(!html.contains("feedback-body"), "{html}");
    assert!(html.contains("ask for your email or name."), "{html}");
}

#[test]
fn the_ask_preview_is_the_exact_scrubbed_body() {
    // FDBK-002 and FDBK-003.
    let html = render_ask(typed(), AskStatus::Ready);
    assert!(html.contains("<pre class=\"feedback-body\">"), "{html}");
    assert!(html.contains("[email]"), "{html}");
    assert!(!html.contains("me@example.com</pre>"), "{html}");
}

#[test]
fn every_ask_control_has_a_label() {
    // FDBK-008.
    let html = render_ask(typed(), AskStatus::Ready);
    assert_eq!(html.matches("<legend>").count(), 1, "{html}");
    assert!(html.contains("for=\"support-question\""), "{html}");
    assert!(html.contains("id=\"support-question\""), "{html}");
    assert_eq!(
        html.matches("<label class=\"feedback-choice\"><input")
            .count(),
        2,
        "{html}"
    );
}

#[test]
fn a_kept_question_shows_its_private_link() {
    // FDBK-010: the answer is read on the private link.
    let html = render_ask(Ask::default(), AskStatus::Done(Asked::Created(link())));
    assert!(
        html.contains(&format!("href=\"/support/{ID}#{SECRET}\"")),
        "{html}"
    );
    assert!(html.contains("Keep the private link"), "{html}");
}

#[test]
fn the_link_page_shows_the_question_and_every_reply() {
    let html = render_thread(Some(Opened::Thread(thread(State::Answered))), true);
    assert!(html.contains("Using Blue Eel"), "{html}");
    assert!(
        !html.contains("<b>reset</b>"),
        "the question is text, not HTML"
    );
    assert!(html.contains("Our answer, 2026-12-22T21:00:00Z"), "{html}");
    assert!(html.contains("Open Settings, then Reset."), "{html}");
    assert!(html.contains("for=\"support-reply\""), "{html}");
    assert!(html.contains("closes after 30 days"), "{html}");
}

#[test]
fn a_closed_request_has_no_reply_box() {
    let html = render_thread(Some(Opened::Thread(thread(State::Closed))), true);
    assert!(!html.contains("support-reply"), "{html}");
    assert!(html.contains("Ask a new question"), "{html}");
}

#[test]
fn a_missing_or_partial_link_says_so() {
    let gone = render_thread(Some(Opened::NotFound), true);
    assert!(gone.contains("find this request."), "{gone}");
    let partial = render_thread(None, false);
    assert!(partial.contains("complete. Open the whole"), "{partial}");
    let opening = render_thread(None, true);
    assert!(opening.contains("Opening your request"), "{opening}");
}

#[test]
fn saved_links_list_with_a_forget_button() {
    #[component]
    fn Harness(saved: Saved) -> Element {
        rsx! { MyRequestsView { saved, on_forget: |_| {} } }
    }
    let mut saved = Saved::default();
    saved.add(SavedLink {
        id: ID.into(),
        secret: SECRET.into(),
        subject: "Using Blue Eel".into(),
        asked_at: "2026-12-22T20:00:00Z".into(),
    });
    let mut dom = VirtualDom::new_with_props(Harness, HarnessProps { saved });
    dom.rebuild_in_place();
    let html = dioxus_ssr::render(&dom);
    assert!(
        html.contains(&format!("href=\"/support/{ID}#{SECRET}\"")),
        "{html}"
    );
    assert!(html.contains(">Forget</button>"), "{html}");
}

#[test]
fn the_wired_pieces_draw_with_no_request() {
    // FDBK-001: drawing starts nothing; the link page reads only when a
    // link is open, and the list reads only this browser.
    let mut ask = VirtualDom::new_with_props(
        AskForHelp,
        AskForHelpProps {
            desk: desk(),
            page: Some("/".into()),
            on_close: None,
        },
    );
    ask.rebuild_in_place();
    assert!(dioxus_ssr::render(&ask).contains("Ask for help"));
    let mut page = VirtualDom::new_with_props(
        SupportLink,
        SupportLinkProps {
            desk: desk(),
            link: None,
        },
    );
    page.rebuild_in_place();
    assert!(dioxus_ssr::render(&page).contains("complete. Open the whole"));
    let mut mine = VirtualDom::new(MyRequests);
    mine.rebuild_in_place();
    assert!(dioxus_ssr::render(&mine).contains("Questions you ask from this browser"));
}
