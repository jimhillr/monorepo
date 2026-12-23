//! Ask for help and the private link for our Dioxus 0.7 web apps
//! (FDBK-010).
//!
//! - [`AskForHelp`] sends a question when the person presses Send, and
//!   only then, keeps its private link in this browser and shows it.
//! - [`SupportLink`] is the page at `/support/<id>#<secret>`: it reads the
//!   request and every reply when the person opens it, and sends their
//!   reply when they press Send.
//! - [`MyRequests`] lists the private links this browser keeps, read when
//!   Help opens; it asks the site nothing.
//!
//! The `...View` components draw with no I/O, so they are tested with
//! server-side rendering.

use dioxus::prelude::*;
use feedback_model::{Created, From, MAX_QUESTION, SupportThread, utc_from_ms};
pub use feedback_widget::{Ask, Asked, Helpdesk, Opened, Saved, SavedLink};

use crate::FEEDBACK_CSS;

/// Where Ask for help is at a moment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AskStatus {
    /// Filling it in.
    Ready,
    /// Send was pressed and the answer hasn't come.
    Sending,
    /// How the last send ended.
    Done(Asked),
}

/// The Ask for help form, wired to `/api/support` on the page's own
/// origin. `page` overrides the page's own path (for tests); `on_close`
/// adds a Cancel button.
#[component]
pub fn AskForHelp(
    desk: Helpdesk,
    page: Option<String>,
    on_close: Option<EventHandler<()>>,
) -> Element {
    let mut ask = use_signal(Ask::default);
    let mut status = use_signal(|| AskStatus::Ready);
    let page = page.unwrap_or_else(current_page);
    let preview = ask.read().preview(&desk, &page).ok();

    let on_send = {
        let preview = preview.clone();
        let desk = desk.clone();
        move |()| {
            let Some(body) = preview.clone() else { return };
            let subject = ask
                .peek()
                .subject
                .as_deref()
                .map_or_default(|id| desk.subject_label(id).to_owned());
            status.set(AskStatus::Sending);
            spawn(async move {
                let asked = send_ask(&body).await;
                if let Asked::Created(link) = &asked {
                    remember(link, &subject);
                    ask.set(Ask::default());
                }
                status.set(AskStatus::Done(asked));
            });
        }
    };

    rsx! {
        document::Link { rel: "stylesheet", href: FEEDBACK_CSS }
        AskForHelpView {
            desk,
            ask: ask(),
            preview,
            status: status(),
            on_change: move |next| {
                ask.set(next);
                if !matches!(*status.peek(), AskStatus::Sending) {
                    status.set(AskStatus::Ready);
                }
            },
            on_send,
            on_close,
        }
    }
}

/// Ask for help for `ask`, with no I/O. `preview` is the exact body Send
/// sends, or `None` until a subject is picked and a question typed.
#[component]
pub fn AskForHelpView(
    desk: Helpdesk,
    ask: Ask,
    preview: Option<String>,
    status: AskStatus,
    on_change: EventHandler<Ask>,
    on_send: EventHandler<()>,
    on_close: Option<EventHandler<()>>,
) -> Element {
    let sending = status == AskStatus::Sending;
    let can_send = preview.is_some() && !sending;
    let left = MAX_QUESTION.saturating_sub(ask.question.chars().count());
    let question_ask = ask.clone();
    let created = match &status {
        AskStatus::Done(Asked::Created(link)) => Some(link.link()),
        _ => None,
    };
    rsx! {
        form {
            class: "feedback-form",
            aria_labelledby: "support-title",
            aria_busy: if sending { "true" } else { "false" },
            onsubmit: move |event| {
                event.prevent_default();
                if can_send {
                    on_send.call(());
                }
            },
            h2 { id: "support-title", "Ask for help" }
            p { class: "feedback-intro",
                "We don't ask for your email or name. You get a private link instead: open it later to read our answer."
            }

            fieldset { class: "feedback-choices",
                legend { "What do you need help with?" }
                for subject in desk.subjects.iter().cloned() {
                    label { key: "{subject.id}", class: "feedback-choice",
                        input {
                            r#type: "radio",
                            name: "support-subject",
                            value: "{subject.id}",
                            required: true,
                            checked: ask.subject.as_deref() == Some(subject.id.as_str()),
                            onchange: {
                                let ask = ask.clone();
                                let id = subject.id.clone();
                                move |_| on_change.call(Ask { subject: Some(id.clone()), ..ask.clone() })
                            },
                        }
                        span { "{subject.label}" }
                    }
                }
            }

            label { r#for: "support-question", class: "feedback-label", "Your question" }
            textarea {
                id: "support-question",
                class: "feedback-note",
                aria_describedby: "support-question-hint",
                maxlength: "{MAX_QUESTION}",
                rows: "5",
                required: true,
                value: "{ask.question}",
                oninput: move |event| on_change.call(Ask { question: event.value(), ..question_ask.clone() }),
            }
            p { id: "support-question-hint", class: "feedback-hint",
                "{left} characters left. Please leave out names; email addresses and phone numbers are removed before sending."
            }

            section { class: "feedback-preview", aria_labelledby: "support-preview-title",
                h3 { id: "support-preview-title", "What Send sends" }
                match &preview {
                    Some(body) => rsx! { pre { class: "feedback-body", "{body}" } },
                    None => rsx! { p { class: "feedback-hint", "Pick a subject and type your question to see exactly what will be sent." } },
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
                {ask_status_text(&status)}
            }
            if let Some(link) = created {
                p { class: "support-link",
                    "Your private link: "
                    a { href: "{link}", "{link}" }
                }
                p { class: "feedback-hint",
                    "This browser remembers it under Your questions. Anyone with the link can read the answer, so keep it to yourself."
                }
            }
        }
    }
}

/// The page at a private link. `link` overrides the page's own URL (for
/// tests). Reads the request once, when the page opens.
#[component]
pub fn SupportLink(desk: Helpdesk, link: Option<Created>) -> Element {
    let link = link.or_else(link_in_page);
    let mut opened = use_signal(|| None::<Opened>);
    let mut reply = use_signal(String::new);
    let mut sending = use_signal(|| false);
    let mut note = use_signal(String::new);
    let first = link.clone();
    use_hook(move || {
        if let Some(link) = first {
            spawn(async move { opened.set(Some(send_open(&link, None).await)) });
        }
    });

    let on_send = {
        let link = link.clone();
        move |()| {
            let Some(link) = link.clone() else { return };
            let text = reply.peek().clone();
            sending.set(true);
            spawn(async move {
                let answer = send_open(&link, Some(&text)).await;
                match answer {
                    Opened::Thread(_) => {
                        reply.set(String::new());
                        note.set("Your reply was sent.".to_owned());
                        opened.set(Some(answer));
                    }
                    other => note.set(other.message()),
                }
                sending.set(false);
            });
        }
    };

    rsx! {
        document::Link { rel: "stylesheet", href: FEEDBACK_CSS }
        SupportThreadView {
            desk,
            has_link: link.is_some(),
            opened: opened(),
            reply: reply(),
            sending: sending(),
            note: note(),
            on_reply: move |text| reply.set(text),
            on_send,
        }
    }
}

/// A private link's page with no I/O: the request, every reply, and a
/// reply box while the request is open.
#[component]
pub fn SupportThreadView(
    desk: Helpdesk,
    has_link: bool,
    opened: Option<Opened>,
    reply: String,
    sending: bool,
    note: String,
    on_reply: EventHandler<String>,
    on_send: EventHandler<()>,
) -> Element {
    let thread: Option<SupportThread> = match &opened {
        Some(Opened::Thread(thread)) => Some(thread.clone()),
        _ => None,
    };
    let message = match (&opened, has_link) {
        (_, false) => {
            "This link isn't complete. Open the whole private link you were given.".to_owned()
        }
        (None, true) => "Opening your request…".to_owned(),
        (Some(opened), true) => opened.message(),
    };
    let can_reply = thread
        .as_ref()
        .is_some_and(|t| t.state != feedback_model::State::Closed);
    let can_send = can_reply && !sending && !reply.trim().is_empty();
    rsx! {
        section { class: "feedback-form support-thread", aria_labelledby: "support-thread-title",
            h2 { id: "support-thread-title", "Your question" }
            p { class: "feedback-status", role: "status", aria_live: "polite", "{message}" }
            if let Some(thread) = thread {
                p { class: "feedback-hint",
                    "{desk.subject_label(&thread.subject)}, asked {thread.asked_at} on {thread.page}"
                }
                ol { class: "support-messages",
                    li { class: "support-message support-from-user",
                        p { class: "support-who", "You" }
                        p { class: "support-text", "{thread.question}" }
                    }
                    for (n, entry) in thread.replies.iter().enumerate() {
                        li {
                            key: "{n}",
                            class: if entry.from == From::Staff { "support-message support-from-staff" } else { "support-message support-from-user" },
                            p { class: "support-who",
                                if entry.from == From::Staff { "Our answer, {entry.at}" } else { "You, {entry.at}" }
                            }
                            p { class: "support-text", "{entry.text}" }
                        }
                    }
                }
            }
            if can_reply {
                form {
                    class: "support-reply",
                    onsubmit: move |event| {
                        event.prevent_default();
                        if can_send {
                            on_send.call(());
                        }
                    },
                    label { r#for: "support-reply", class: "feedback-label", "Reply" }
                    textarea {
                        id: "support-reply",
                        class: "feedback-note",
                        maxlength: "{MAX_QUESTION}",
                        rows: "3",
                        value: "{reply}",
                        oninput: move |event| on_reply.call(event.value()),
                    }
                    div { class: "feedback-actions",
                        button { r#type: "submit", class: "feedback-send", disabled: !can_send,
                            if sending { "Sending…" } else { "Send" }
                        }
                    }
                }
            }
            p { class: "feedback-status", role: "status", aria_live: "polite", "{note}" }
        }
    }
}

/// The private links this browser keeps, read from `localStorage` when
/// the list is drawn (when Help opens). Asks the site nothing.
#[component]
pub fn MyRequests() -> Element {
    let mut saved = use_signal(read_saved);
    rsx! {
        MyRequestsView {
            saved: saved(),
            on_forget: move |id: String| {
                let mut next = saved.peek().clone();
                next.forget(&id);
                keep_saved(&next);
                saved.set(next);
            },
        }
    }
}

/// The saved links with no I/O; `on_forget` drops one from this browser.
#[component]
pub fn MyRequestsView(saved: Saved, on_forget: EventHandler<String>) -> Element {
    rsx! {
        section { class: "support-saved", aria_labelledby: "support-saved-title",
            h2 { id: "support-saved-title", "Your questions" }
            if saved.0.is_empty() {
                p { class: "feedback-hint", "Questions you ask from this browser show here." }
            } else {
                ul {
                    for entry in saved.0.iter().cloned() {
                        li { key: "{entry.id}",
                            a { href: "{entry.link().link()}", "{entry.subject}, asked {entry.asked_at}" }
                            " "
                            button {
                                r#type: "button",
                                class: "feedback-cancel",
                                aria_label: "Forget the link to {entry.subject}, asked {entry.asked_at}",
                                onclick: {
                                    let id = entry.id.clone();
                                    move |_| on_forget.call(id.clone())
                                },
                                "Forget"
                            }
                        }
                    }
                }
            }
        }
    }
}

fn ask_status_text(status: &AskStatus) -> String {
    match status {
        AskStatus::Done(asked) => asked.message(),
        AskStatus::Sending => "Sending…".to_owned(),
        AskStatus::Ready => String::new(),
    }
}

fn remember(link: &Created, subject: &str) {
    let mut saved = read_saved();
    saved.add(SavedLink {
        id: link.id.clone(),
        secret: link.secret.clone(),
        subject: subject.to_owned(),
        asked_at: utc_from_ms(now()),
    });
    keep_saved(&saved);
}

fn current_page() -> String {
    #[cfg(target_arch = "wasm32")]
    return feedback_widget::page_path();
    #[cfg(not(target_arch = "wasm32"))]
    "/".to_owned()
}

fn link_in_page() -> Option<Created> {
    #[cfg(target_arch = "wasm32")]
    return feedback_widget::link_in_page();
    #[cfg(not(target_arch = "wasm32"))]
    None
}

fn read_saved() -> Saved {
    #[cfg(target_arch = "wasm32")]
    return feedback_widget::saved();
    #[cfg(not(target_arch = "wasm32"))]
    Saved::default()
}

fn keep_saved(saved: &Saved) {
    #[cfg(target_arch = "wasm32")]
    let _ = feedback_widget::keep(saved);
    #[cfg(not(target_arch = "wasm32"))]
    let _ = saved;
}

fn now() -> i64 {
    #[cfg(target_arch = "wasm32")]
    // Milliseconds since 1970 fit an i64 exactly.
    #[allow(clippy::cast_possible_truncation)]
    return feedback_widget::now_ms() as i64;
    #[cfg(not(target_arch = "wasm32"))]
    0
}

#[cfg(target_arch = "wasm32")]
async fn send_ask(body: &str) -> Asked {
    feedback_widget::ask(body).await
}

/// Off the web there is no page to send from.
#[cfg(not(target_arch = "wasm32"))]
#[allow(clippy::unused_async)]
async fn send_ask(_body: &str) -> Asked {
    Asked::Failed("not in a browser".to_owned())
}

#[cfg(target_arch = "wasm32")]
async fn send_open(link: &Created, text: Option<&str>) -> Opened {
    feedback_widget::open(link, text).await
}

#[cfg(not(target_arch = "wasm32"))]
#[allow(clippy::unused_async)]
async fn send_open(_link: &Created, _text: Option<&str>) -> Opened {
    Opened::Failed("not in a browser".to_owned())
}

#[cfg(test)]
mod tests;
