//! The feedback form and in-app user guide for our Dioxus 0.7 web apps
//! ([plan](../../../standards/docs/plans/2026-11-user-feedback.md#how-it-is-built)).
//!
//! - [`FeedbackForm`] keeps what the person picks and types and sends it
//!   with `feedback_widget::send` when they press Send, and only then
//!   (FDBK-001).
//! - [`FeedbackFormView`] draws the form with no I/O, so it is tested with
//!   server-side rendering: every control has a label, and the preview is
//!   the exact body Send sends (FDBK-002, FDBK-008).
//!   Beside something the page showed, `about` rides in the preview and
//!   the body, and a product with one topic skips "What is it about?".
//! - [`HelpPanel`] and [`HelpLink`] show the project's user guide, compiled in
//!   with `feedback_help` (phase 3, `help.rs`).
//!
//! - [`support`]: [`AskForHelp`], the private link page [`SupportLink`]
//!   and [`MyRequests`], the links this browser keeps (FDBK-010).
//!
//! Styled only with `design_system` tokens, from a linked stylesheet, so a
//! host's Content Security Policy needs no inline style or script
//! (FDBK-004).

use dioxus::prelude::*;
pub use feedback_model::About;
pub use feedback_widget::{Form, Product, Sent, Topic};
pub use help::{HELP_CSS, HelpLink, HelpPanel, SEARCH_LABEL, contents};

mod help;

pub mod support;

pub use support::{AskForHelp, AskStatus, MyRequests, SupportLink};

#[cfg(test)]
mod tests;

/// The form's stylesheet, in the design system's tokens. Linked as a file
/// so an app's Content Security Policy needs no inline styles.
pub const FEEDBACK_CSS: Asset = asset!("/assets/feedback.css");

/// The most characters a note keeps; the box stops there.
pub const MAX_NOTE: usize = feedback_model::MAX_NOTE;

/// How the form asks. The default is the plain "Send feedback" form; a
/// form beside something the page showed can say what it wants to know.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Asking {
    /// What the form's element ids start with, so two open forms on one
    /// page don't share any.
    pub id: String,
    pub title: String,
    /// The line under the title.
    pub intro: String,
    /// The note box's label.
    pub note: String,
    /// Whether Send waits for a note.
    pub note_required: bool,
    /// Whether to ask for a 1 to 5 rating.
    pub rating: bool,
}

impl Default for Asking {
    fn default() -> Self {
        Self {
            id: "feedback".to_owned(),
            title: "Send feedback".to_owned(),
            intro: "Only what you pick and type here is sent, and nothing is sent until you press Send."
                .to_owned(),
            note: "Anything to add? (optional)".to_owned(),
            note_required: false,
            rating: true,
        }
    }
}

/// What the person can do with the form at a moment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Status {
    /// Filling it in.
    Ready,
    /// Send was pressed and the answer hasn't come.
    Sending,
    /// How the last send ended.
    Done(Sent),
}

/// The feedback form, wired to `/api/feedback` on the page's own origin.
/// `page` overrides the page's own path (for tests); `on_close` adds a
/// Cancel button that closes the form without sending anything. `about`
/// is what the page showed beside the form (a game and its verdict), sent
/// and previewed with the rest. `asking` changes its words, asks for no
/// rating or makes the note required.
#[component]
pub fn FeedbackForm(
    product: Product,
    page: Option<String>,
    about: Option<About>,
    #[props(default)] asking: Asking,
    on_close: Option<EventHandler<()>>,
) -> Element {
    let start = {
        let product = product.clone();
        move || Form::for_product(&product)
    };
    let mut form = use_signal(start.clone());
    let mut status = use_signal(|| Status::Ready);
    let page = page.unwrap_or_else(current_page);
    let preview = form.read().preview_on(&product, &page, about.as_ref()).ok();

    let on_send = {
        let preview = preview.clone();
        move |()| {
            let Some(body) = preview.clone() else { return };
            let start = start.clone();
            status.set(Status::Sending);
            spawn(async move {
                let sent = send(&body).await;
                if sent.is_sent() {
                    form.set(start());
                }
                status.set(Status::Done(sent));
            });
        }
    };

    rsx! {
        document::Link { rel: "stylesheet", href: FEEDBACK_CSS }
        FeedbackFormView {
            product,
            asking,
            form: form(),
            preview,
            status: status(),
            on_change: move |next| {
                form.set(next);
                if !matches!(*status.peek(), Status::Sending) {
                    status.set(Status::Ready);
                }
            },
            on_send,
            on_close,
        }
    }
}

/// The form for `form`, with no I/O. `preview` is the exact body Send
/// sends, or `None` until a topic is picked.
#[component]
pub fn FeedbackFormView(
    product: Product,
    #[props(default)] asking: Asking,
    form: Form,
    preview: Option<String>,
    status: Status,
    on_change: EventHandler<Form>,
    on_send: EventHandler<()>,
    on_close: Option<EventHandler<()>>,
) -> Element {
    let sending = status == Status::Sending;
    let unanswered = asking.note_required && form.note.trim().is_empty();
    let can_send = preview.is_some() && !sending && !unanswered;
    let left = MAX_NOTE.saturating_sub(form.note.chars().count());
    let note_form = form.clone();
    let none_form = form.clone();
    let id = &asking.id;
    rsx! {
        form {
            class: "feedback-form",
            aria_labelledby: "{id}-title",
            aria_busy: if sending { "true" } else { "false" },
            onsubmit: move |event| {
                event.prevent_default();
                if can_send {
                    on_send.call(());
                }
            },
            h2 { id: "{id}-title", "{asking.title}" }
            p { class: "feedback-intro", "{asking.intro}" }

            // With one topic there is nothing to pick: `Form::for_product`
            // has picked it, and the preview shows it.
            if product.topics.len() > 1 {
                fieldset { class: "feedback-choices",
                    legend { "What is it about?" }
                    for topic in product.topics.iter().cloned() {
                        TopicChoice { key: "{topic.id}", topic, form: form.clone(), on_change }
                    }
                }
            }

            if asking.rating {
                fieldset { class: "feedback-choices feedback-rating",
                    legend { "How was it? (optional)" }
                    label { class: "feedback-choice",
                        input {
                            r#type: "radio",
                            name: "feedback-rating",
                            value: "",
                            checked: form.rating.is_none(),
                            onchange: move |_| on_change.call(Form { rating: None, ..none_form.clone() }),
                        }
                        span { "No rating" }
                    }
                    for n in 1..=5u8 {
                        RatingChoice { key: "{n}", n, form: form.clone(), on_change }
                    }
                }
            }

            label { r#for: "{id}-note", class: "feedback-label", "{asking.note}" }
            textarea {
                id: "{id}-note",
                class: "feedback-note",
                aria_describedby: "{id}-note-hint",
                required: asking.note_required,
                maxlength: "{MAX_NOTE}",
                rows: "4",
                value: "{form.note}",
                oninput: move |event| on_change.call(Form { note: event.value(), ..note_form.clone() }),
            }
            p { id: "{id}-note-hint", class: "feedback-hint",
                "{left} characters left. Please leave out names; email addresses and phone numbers are removed before sending."
            }

            section { class: "feedback-preview", aria_labelledby: "{id}-preview-title",
                h3 { id: "{id}-preview-title", "What Send sends" }
                match &preview {
                    Some(body) => rsx! { pre { class: "feedback-body", "{body}" } },
                    None => rsx! { p { class: "feedback-hint", "Pick what it is about to see exactly what will be sent." } },
                }
            }

            div { class: "feedback-actions",
                button { r#type: "submit", class: "feedback-send", disabled: !can_send,
                    if sending { "Sending…" } else { "Send" }
                }
                if let Some(on_close) = on_close {
                    button { r#type: "button", class: "feedback-cancel", onclick: move |_| on_close.call(()),
                        "Cancel"
                    }
                }
            }
            p { class: "feedback-status", role: "status", aria_live: "polite",
                {status_text(&status)}
            }
        }
    }
}

#[component]
fn TopicChoice(topic: Topic, form: Form, on_change: EventHandler<Form>) -> Element {
    let checked = form.topic.as_deref() == Some(topic.id.as_str());
    let id = topic.id.clone();
    rsx! {
        label { class: "feedback-choice",
            input {
                r#type: "radio",
                name: "feedback-topic",
                value: "{topic.id}",
                required: true,
                checked,
                onchange: move |_| on_change.call(Form { topic: Some(id.clone()), ..form.clone() }),
            }
            span { "{topic.label}" }
        }
    }
}

#[component]
fn RatingChoice(n: u8, form: Form, on_change: EventHandler<Form>) -> Element {
    let checked = form.rating == Some(n);
    rsx! {
        label { class: "feedback-choice",
            input {
                r#type: "radio",
                name: "feedback-rating",
                value: "{n}",
                aria_label: "{n} out of 5",
                checked,
                onchange: move |_| on_change.call(Form { rating: Some(n), ..form.clone() }),
            }
            span { aria_hidden: "true", "{n}" }
        }
    }
}

fn status_text(status: &Status) -> String {
    match status {
        Status::Done(sent) => sent.message(),
        Status::Sending => "Sending…".to_owned(),
        Status::Ready => String::new(),
    }
}

#[cfg(target_arch = "wasm32")]
fn current_page() -> String {
    feedback_widget::page_path()
}

#[cfg(not(target_arch = "wasm32"))]
fn current_page() -> String {
    "/".to_owned()
}

#[cfg(target_arch = "wasm32")]
async fn send(body: &str) -> Sent {
    feedback_widget::send(body).await
}

/// Off the web there is no page to send from.
#[cfg(not(target_arch = "wasm32"))]
#[allow(clippy::unused_async)]
async fn send(_body: &str) -> Sent {
    Sent::Failed("not in a browser".to_owned())
}
