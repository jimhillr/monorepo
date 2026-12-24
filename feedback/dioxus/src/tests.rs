//! The form drawn on the server: labels for every control, and a preview
//! that is the exact body.

use dioxus::prelude::*;

use super::{About, Asking, FeedbackForm, FeedbackFormProps, FeedbackFormView, Status};
use feedback_widget::{Form, Product, Sent, Topic};

fn product() -> Product {
    Product {
        name: "blue-eel".into(),
        build: "abc1234".into(),
        topics: vec![
            Topic::new("letter", "A letter"),
            Topic::new("other", "Something else"),
        ],
    }
}

#[component]
fn Harness(form: Form, status: Status) -> Element {
    let product = product();
    let preview = form.preview(&product, "/letters/a").ok();
    rsx! {
        FeedbackFormView {
            product,
            form,
            preview,
            status,
            on_change: |_| {},
            on_send: |()| {},
            on_close: |()| {},
        }
    }
}

fn render(form: Form, status: Status) -> String {
    let mut dom = VirtualDom::new_with_props(Harness, HarnessProps { form, status });
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

fn picked() -> Form {
    Form {
        topic: Some("letter".into()),
        rating: Some(3),
        note: "Hard <b>one</b>, write to me@example.com".into(),
    }
}

#[test]
fn nothing_can_be_sent_until_a_topic_is_picked() {
    let html = render(Form::default(), Status::Ready);
    assert!(html.contains("disabled"), "{html}");
    assert!(
        html.contains("Pick what it is about to see exactly what will be sent."),
        "{html}"
    );
    assert!(!html.contains("feedback-body"), "{html}");
}

#[test]
fn the_preview_shows_the_exact_body() {
    // FDBK-002: the preview is the body, already scrubbed.
    let form = picked();
    let body = form.preview(&product(), "/letters/a").unwrap();
    assert!(body.contains("[email]"), "{body}");
    let html = render(form, Status::Ready);
    let shown = html
        .split("<pre class=\"feedback-body\">")
        .nth(1)
        .and_then(|rest| rest.split("</pre>").next())
        .unwrap();
    let unescaped = shown
        .replace("&#34;", "\"")
        .replace("&#60;", "<")
        .replace("&#62;", ">")
        .replace("&quot;", "\"")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&amp;", "&")
        .replace("&#39;", "'");
    assert_eq!(unescaped, body);
    assert!(!html.contains("<b>one</b>"), "the note is text, not HTML");
}

#[test]
fn every_control_has_a_label() {
    // FDBK-008: radios sit inside their labels or carry aria-label, the
    // note box has its own label, and both groups have a legend.
    let html = render(picked(), Status::Ready);
    assert_eq!(html.matches("<legend>").count(), 2, "{html}");
    assert!(html.contains("for=\"feedback-note\""), "{html}");
    assert!(html.contains("id=\"feedback-note\""), "{html}");
    for n in 1..=5 {
        assert!(
            html.contains(&format!("aria-label=\"{n} out of 5\"")),
            "{html}"
        );
    }
    assert_eq!(
        html.matches("<label class=\"feedback-choice\"><input")
            .count(),
        2 + 6,
        "{html}"
    );
    assert!(html.contains("role=\"status\""), "{html}");
}

#[test]
fn the_status_says_how_the_send_went() {
    let sending = render(picked(), Status::Sending);
    assert!(sending.contains("aria-busy=\"true\""), "{sending}");
    let thanks = render(picked(), Status::Done(Sent::Thanks));
    assert!(thanks.contains("Your feedback was sent."), "{thanks}");
    let soon = render(picked(), Status::Done(Sent::TooSoon { wait_secs: 9 }));
    assert!(soon.contains("in 9 seconds"), "{soon}");
}

#[test]
fn there_is_a_cancel_button() {
    let html = render(Form::default(), Status::Ready);
    assert!(html.contains(">Cancel</button>"), "{html}");
}

#[test]
fn the_wired_form_draws_with_no_request() {
    // FDBK-001: drawing the form starts nothing; only Send sends.
    let mut dom = VirtualDom::new_with_props(
        FeedbackForm,
        FeedbackFormProps {
            product: product(),
            page: Some("/".into()),
            about: None,
            asking: Asking::default(),
            on_close: None,
        },
    );
    dom.rebuild_in_place();
    let html = dioxus_ssr::render(&dom);
    assert!(html.contains("Send feedback"), "{html}");
    assert!(!html.contains(">Cancel</button>"), "{html}");
}

fn one_topic() -> Product {
    Product {
        name: "bear-down".into(),
        build: "abc1234".into(),
        topics: vec![Topic::new("verdict", "The verdict")],
    }
}

#[test]
fn one_topic_is_picked_for_the_person_and_not_asked() {
    // Bear Down's "Disagree? Tell us why" has one topic, the verdict, so
    // the form asks only for a rating and a note, and the preview is ready
    // from the start.
    let about = About {
        item: "2026_12_PHI_DAL".into(),
        shown: "doesnt_matter".into(),
        variant: Some("a".into()),
    };
    let mut dom = VirtualDom::new_with_props(
        FeedbackForm,
        FeedbackFormProps {
            product: one_topic(),
            page: Some("/".into()),
            about: Some(about),
            asking: Asking::default(),
            on_close: None,
        },
    );
    dom.rebuild_in_place();
    let html = dioxus_ssr::render(&dom);
    assert!(!html.contains("What is it about?"), "{html}");
    assert_eq!(html.matches("<legend>").count(), 1, "{html}");
    // The page's game, verdict and variant are in the preview (FDBK-002).
    let preview = html.replace("&#34;", "\"").replace("&quot;", "\"");
    assert!(
        preview.contains(
            r#""topic":"verdict","about":{"item":"2026_12_PHI_DAL","shown":"doesnt_matter","variant":"a"}"#
        ),
        "{html}"
    );
}

#[component]
fn AskingWhy(note: String) -> Element {
    let product = one_topic();
    let form = Form {
        note,
        ..Form::for_product(&product)
    };
    let preview = form.preview(&product, "/").ok();
    rsx! {
        FeedbackFormView {
            product,
            asking: Asking {
                id: "game-1".into(),
                title: "Tell us why".into(),
                note: "What did we get wrong?".into(),
                note_required: true,
                rating: false,
                ..Asking::default()
            },
            form,
            preview,
            status: Status::Ready,
            on_change: |_| {},
            on_send: |()| {},
        }
    }
}

fn asking_why(note: &str) -> String {
    let mut dom = VirtualDom::new_with_props(AskingWhy, AskingWhyProps { note: note.into() });
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

#[test]
fn a_form_can_need_a_note_and_ask_for_no_rating() {
    let blank = asking_why("  ");
    assert!(blank.contains("disabled"), "{blank}");
    assert!(!blank.contains("How was it?"), "{blank}");
    assert!(blank.contains(">Tell us why</h2>"), "{blank}");
    assert!(blank.contains(">What did we get wrong?</label>"), "{blank}");
    // The preview shows even before the note is written (FDBK-002).
    assert!(blank.contains("feedback-body"), "{blank}");
    let written = asking_why("It mattered");
    assert!(!written.contains("disabled"), "{written}");
}

#[test]
fn two_forms_on_a_page_share_no_id() {
    let html = asking_why("x");
    for id in ["title", "note", "note-hint", "preview-title"] {
        assert!(html.contains(&format!("id=\"game-1-{id}\"")), "{html}");
        assert!(!html.contains(&format!("id=\"feedback-{id}\"")), "{html}");
    }
}
