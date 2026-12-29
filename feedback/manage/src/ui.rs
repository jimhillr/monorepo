//! The Feedback and Support inbox pages for a management app's Dioxus 0.7
//! build.
//!
//! - [`FeedbackInbox`] lists the feedback people sent, newest first, with
//!   a topic filter.
//! - [`SupportInbox`] lists requests by state; staff open one, read every
//!   reply, answer it and close it. The answer shows on the person's
//!   private link the next time they open it (FDBK-010).
//! - [`AgentAccess`] shows the admin what an agent asks to read, with
//!   Approve and Deny, and every live grant with Revoke.
//!
//! They call only the app's own origin (or, in an app that isn't in a
//! browser, its own site through `feedback_dioxus::app`), with the staff member's access
//! token, and only when the page opens or staff press a button. The
//! `...View` components draw with no I/O, so they are tested with
//! server-side rendering.

use dioxus::prelude::*;
use feedback_dioxus::FEEDBACK_CSS;
pub use feedback_dioxus::Topic;
#[cfg(not(target_arch = "wasm32"))]
use feedback_dioxus::app;
use feedback_model::MAX_QUESTION;

use crate::wire::{
    Action, Answer, FeedbackItem, Filter, From, RequestItem, SUPPORT_PATH, SupportThread,
    feedback_path, open_path, state_label,
};

mod agent;
#[cfg(target_arch = "wasm32")]
mod browser;

pub use agent::{AgentAccess, AgentAccessView};

/// The pages' own stylesheet, in the design system's tokens, beside the
/// feedback form's. Linked as a file so a strict Content Security Policy
/// needs no inline styles.
pub const MANAGE_CSS: Asset = asset!("/assets/manage.css");

/// The words for `id` among `labels`, or the id itself.
fn label_of<'a>(labels: &'a [Topic], id: &'a str) -> &'a str {
    labels
        .iter()
        .find(|t| t.id == id)
        .map_or(id, |t| t.label.as_str())
}

/// The Feedback inbox: everything people sent with Send feedback, newest
/// first. `topics` are the product's topics, for the filter and their
/// words; `token` is the staff member's access token.
#[component]
pub fn FeedbackInbox(topics: Vec<Topic>, token: String) -> Element {
    let mut topic = use_signal(|| None::<String>);
    let list = use_resource(move || {
        let token = token.clone();
        async move { load::<Vec<FeedbackItem>>(&feedback_path(topic().as_deref()), &token).await }
    });
    rsx! {
        document::Link { rel: "stylesheet", href: FEEDBACK_CSS }
        document::Link { rel: "stylesheet", href: MANAGE_CSS }
        FeedbackInboxView {
            topics,
            topic: topic(),
            list: list.cloned(),
            on_topic: move |next| topic.set(next),
        }
    }
}

/// The Feedback inbox with no I/O. `list` is `None` while it loads.
#[component]
pub fn FeedbackInboxView(
    topics: Vec<Topic>,
    topic: Option<String>,
    list: Option<Answer<Vec<FeedbackItem>>>,
    on_topic: EventHandler<Option<String>>,
) -> Element {
    let status = match &list {
        None => "Loading feedback…".to_owned(),
        Some(Answer::Got(items)) if items.is_empty() => "No feedback yet.".to_owned(),
        Some(Answer::Got(items)) => match items.len() {
            1 => "1 piece of feedback.".to_owned(),
            n => format!("{n} pieces of feedback, newest first."),
        },
        Some(answer) => answer.problem().unwrap_or_default(),
    };
    let items = match list {
        Some(Answer::Got(items)) => items,
        _ => Vec::new(),
    };
    let selected = topic.clone().unwrap_or_default();
    rsx! {
        section { class: "manage-inbox", aria_labelledby: "feedback-inbox-title",
            h2 { id: "feedback-inbox-title", "Feedback" }
            p { class: "feedback-intro",
                "What people sent with Send feedback: only what they picked and typed, the build and the time. There is no name or address to reply to; to answer someone, they ask for help."
            }
            div { class: "manage-filter",
                label { r#for: "feedback-topic", class: "feedback-label", "About" }
                select {
                    id: "feedback-topic",
                    value: "{selected}",
                    onchange: move |event| {
                        let value = event.value();
                        on_topic.call(if value.is_empty() { None } else { Some(value) });
                    },
                    option { value: "", selected: topic.is_none(), "Every topic" }
                    for t in topics.iter() {
                        option { key: "{t.id}", value: "{t.id}", selected: topic.as_deref() == Some(t.id.as_str()), "{t.label}" }
                    }
                }
            }
            p { class: "feedback-status", role: "status", aria_live: "polite", "{status}" }
            if !items.is_empty() {
                ol { class: "manage-list",
                    for item in items {
                        li { key: "{item.id}", class: "manage-item",
                            p { class: "support-who",
                                "{label_of(&topics, &item.topic)}, {item.at}, on {item.page}, build {item.build}"
                            }
                            if let Some(rating) = item.rating {
                                p { class: "manage-rating", "Rated {rating} of 5" }
                            }
                            if let Some(note) = item.note {
                                p { class: "support-text", "{note}" }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// What the Support inbox shows beside its list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Opened {
    /// The list only.
    Nothing,
    /// A request is loading.
    Loading(String),
    /// A request, or why it couldn't be read.
    Thread(Answer<SupportThread>),
}

/// The Support inbox: requests by state; open one to read it, answer it
/// or close it. `subjects` are the product's Ask for help subjects, for
/// their words; `token` is the staff member's access token.
#[component]
pub fn SupportInbox(subjects: Vec<Topic>, token: String) -> Element {
    let mut filter = use_signal(Filter::default);
    let mut opened = use_signal(|| Opened::Nothing);
    let mut draft = use_signal(String::new);
    let mut busy = use_signal(|| false);
    let list_token = token.clone();
    let mut list = use_resource(move || {
        let token = list_token.clone();
        async move { load::<Vec<RequestItem>>(&filter().path(), &token).await }
    });

    let open_token = token.clone();
    let on_open = move |id: String| {
        let token = open_token.clone();
        draft.set(String::new());
        opened.set(Opened::Loading(id.clone()));
        spawn(async move {
            let answer = load::<SupportThread>(&open_path(&id), &token).await;
            opened.set(Opened::Thread(answer));
        });
    };
    let act_token = token;
    let on_act = move |action: Action| {
        if *busy.peek() {
            return;
        }
        let token = act_token.clone();
        busy.set(true);
        spawn(async move {
            let answer = send::<SupportThread>(SUPPORT_PATH, &action.body(), &token).await;
            if matches!(answer, Answer::Got(_)) {
                draft.set(String::new());
                list.restart();
            }
            opened.set(Opened::Thread(answer));
            busy.set(false);
        });
    };

    rsx! {
        document::Link { rel: "stylesheet", href: FEEDBACK_CSS }
        document::Link { rel: "stylesheet", href: MANAGE_CSS }
        SupportInboxView {
            subjects,
            filter: filter(),
            list: list.cloned(),
            opened: opened(),
            draft: draft(),
            busy: busy(),
            on_filter: move |next| {
                filter.set(next);
                opened.set(Opened::Nothing);
            },
            on_open,
            on_back: move |()| opened.set(Opened::Nothing),
            on_draft: move |text| draft.set(text),
            on_act,
        }
    }
}

/// The Support inbox with no I/O. `list` is `None` while it loads.
#[component]
pub fn SupportInboxView(
    subjects: Vec<Topic>,
    filter: Filter,
    list: Option<Answer<Vec<RequestItem>>>,
    opened: Opened,
    draft: String,
    busy: bool,
    on_filter: EventHandler<Filter>,
    on_open: EventHandler<String>,
    on_back: EventHandler<()>,
    on_draft: EventHandler<String>,
    on_act: EventHandler<Action>,
) -> Element {
    let status = match &list {
        None => "Loading requests…".to_owned(),
        Some(Answer::Got(items)) if items.is_empty() => match filter {
            Filter::Open => "Nothing is waiting for us.".to_owned(),
            _ => "No requests here.".to_owned(),
        },
        Some(Answer::Got(items)) => match items.len() {
            1 => "1 request.".to_owned(),
            n => format!("{n} requests, most recently changed first."),
        },
        Some(answer) => answer.problem().unwrap_or_default(),
    };
    let items = match list {
        Some(Answer::Got(items)) => items,
        _ => Vec::new(),
    };
    rsx! {
        section { class: "manage-inbox", aria_labelledby: "support-inbox-title",
            h2 { id: "support-inbox-title", "Support" }
            p { class: "feedback-intro",
                "Questions people asked with Ask for help. They gave no contact details: your answer shows on their private link the next time they open it."
            }
            div { class: "manage-tabs", role: "group", aria_label: "Show requests",
                for f in Filter::ALL {
                    button {
                        key: "{f.label()}",
                        r#type: "button",
                        class: "manage-tab",
                        aria_pressed: if f == filter { "true" } else { "false" },
                        onclick: move |_| on_filter.call(f),
                        "{f.label()}"
                    }
                }
            }
            p { class: "feedback-status", role: "status", aria_live: "polite", "{status}" }
            if !items.is_empty() {
                ol { class: "manage-list",
                    for item in items {
                        li { key: "{item.id}", class: "manage-item",
                            p { class: "support-who",
                                "{label_of(&subjects, &item.subject)}, asked {item.asked_at} on {item.page}. {state_label(item.state)}."
                            }
                            p { class: "support-text manage-preview", "{item.question}" }
                            button {
                                r#type: "button",
                                class: "feedback-send manage-open",
                                aria_label: "Open the request about {label_of(&subjects, &item.subject)}, asked {item.asked_at}",
                                onclick: {
                                    let id = item.id.clone();
                                    move |_| on_open.call(id.clone())
                                },
                                "Open"
                            }
                        }
                    }
                }
            }
            RequestView { subjects, opened, draft, busy, on_back, on_draft, on_act }
        }
    }
}

/// One opened request with no I/O: the question, every reply, an answer
/// box while it isn't closed, and Close.
#[component]
fn RequestView(
    subjects: Vec<Topic>,
    opened: Opened,
    draft: String,
    busy: bool,
    on_back: EventHandler<()>,
    on_draft: EventHandler<String>,
    on_act: EventHandler<Action>,
) -> Element {
    let thread = match &opened {
        Opened::Nothing => return rsx! {},
        Opened::Thread(Answer::Got(thread)) => Some(thread.clone()),
        Opened::Loading(_) | Opened::Thread(_) => None,
    };
    let message = match &opened {
        Opened::Loading(_) => "Opening the request…".to_owned(),
        Opened::Thread(answer) => answer.problem().unwrap_or_default(),
        Opened::Nothing => String::new(),
    };
    rsx! {
        section { class: "feedback-form manage-request", aria_labelledby: "manage-request-title",
            h3 { id: "manage-request-title", "The request" }
            p { class: "feedback-status", role: "status", aria_live: "polite", "{message}" }
            if let Some(thread) = thread {
                ThreadView { subjects, thread, draft, busy, on_draft, on_act }
            }
            div { class: "feedback-actions",
                button { r#type: "button", class: "feedback-cancel", onclick: move |_| on_back.call(()), "Back to the list" }
            }
        }
    }
}

#[component]
fn ThreadView(
    subjects: Vec<Topic>,
    thread: SupportThread,
    draft: String,
    busy: bool,
    on_draft: EventHandler<String>,
    on_act: EventHandler<Action>,
) -> Element {
    let open = thread.state != crate::wire::State::Closed;
    let answer = Action::Answer {
        id: thread.id.clone(),
        text: draft.clone(),
    };
    let can_send = open && !busy && answer.clone().checked().is_ok();
    let close = Action::Close {
        id: thread.id.clone(),
    };
    let left = MAX_QUESTION.saturating_sub(draft.chars().count());
    rsx! {
        p { class: "feedback-hint",
            "{label_of(&subjects, &thread.subject)}, asked {thread.asked_at} on {thread.page}. {state_label(thread.state)}."
        }
        ol { class: "support-messages",
            li { class: "support-message support-from-user",
                p { class: "support-who", "They asked" }
                p { class: "support-text", "{thread.question}" }
            }
            for (n, entry) in thread.replies.iter().enumerate() {
                li {
                    key: "{n}",
                    class: if entry.from == From::Staff { "support-message support-from-staff" } else { "support-message support-from-user" },
                    p { class: "support-who",
                        if entry.from == From::Staff { "We answered, {entry.at}" } else { "They replied, {entry.at}" }
                    }
                    p { class: "support-text", "{entry.text}" }
                }
            }
        }
        if open {
            form {
                class: "support-reply",
                onsubmit: move |event| {
                    event.prevent_default();
                    if can_send {
                        on_act.call(answer.clone());
                    }
                },
                label { r#for: "manage-answer", class: "feedback-label", "Your answer" }
                textarea {
                    id: "manage-answer",
                    class: "feedback-note",
                    maxlength: "{MAX_QUESTION}",
                    rows: "4",
                    aria_describedby: "manage-answer-hint",
                    value: "{draft}",
                    oninput: move |event| on_draft.call(event.value()),
                }
                p { id: "manage-answer-hint", class: "feedback-hint",
                    "They read it on their private link. Don't ask for an email or phone number. {left} characters left."
                }
                div { class: "feedback-actions",
                    button { r#type: "submit", class: "feedback-send", disabled: !can_send,
                        if busy { "Sending…" } else { "Send answer" }
                    }
                    button {
                        r#type: "button",
                        class: "feedback-cancel",
                        disabled: busy,
                        onclick: move |_| on_act.call(close.clone()),
                        "Close the request"
                    }
                }
            }
        } else {
            p { class: "feedback-hint", "Closed: no more replies. It is deleted 12 months after it closed." }
        }
    }
}

/// Reads `path` from the staff routes.
#[cfg(target_arch = "wasm32")]
async fn load<T: serde::de::DeserializeOwned>(path: &str, token: &str) -> Answer<T> {
    browser::call(path, token, None).await
}

/// Sends the JSON `body` to `path` on the staff routes.
#[cfg(target_arch = "wasm32")]
async fn send<T: serde::de::DeserializeOwned>(path: &str, body: &str, token: &str) -> Answer<T> {
    browser::call(path, token, Some(body)).await
}

/// Off the web the app sends it, to the same path of its own site.
#[cfg(not(target_arch = "wasm32"))]
async fn load<T: serde::de::DeserializeOwned>(path: &str, token: &str) -> Answer<T> {
    in_the_app(path, token, None).await
}

#[cfg(not(target_arch = "wasm32"))]
async fn send<T: serde::de::DeserializeOwned>(path: &str, body: &str, token: &str) -> Answer<T> {
    in_the_app(path, token, Some(body.to_owned())).await
}

#[cfg(not(target_arch = "wasm32"))]
async fn in_the_app<T: serde::de::DeserializeOwned>(
    path: &str,
    token: &str,
    body: Option<String>,
) -> Answer<T> {
    let request = app::Request {
        path: path.to_owned(),
        body,
        token: Some(token.to_owned()),
    };
    match app::send(request).await {
        Ok((status, text)) => Answer::from_status(status, &text),
        Err(why) => Answer::Failed(why),
    }
}

#[cfg(test)]
mod tests;
