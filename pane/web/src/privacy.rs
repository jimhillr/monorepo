//! Privacy requests on Today and the Human issues page: every open message
//! to privacy@jimhillr.com as a human task with its due date
//! (design_system decision 0005). They come live from the privacy inbox
//! through pane's Worker (`GET /api/privacy/requests`), not from the
//! snapshot, because they hold personal data and never go in the repo.
//! Answer from your own mail to the address shown, then mark it answered.

use dioxus::prelude::*;
use pane_model::privacy::{Close, CloseBody, PrivacyRequest, REQUESTS_URL, due_label};

/// The requests as loaded: `None` while loading, then the list or why it
/// couldn't be read.
type Loaded = Option<Result<Vec<PrivacyRequest>, String>>;

async fn load() -> Result<Vec<PrivacyRequest>, String> {
    let response = gloo_net::http::Request::get(REQUESTS_URL)
        .send()
        .await
        .map_err(|e| e.to_string())?;
    let status = response.status();
    let text = response.text().await.map_err(|e| e.to_string())?;
    if status != 200 {
        let why = serde_json::from_str::<serde_json::Value>(&text)
            .ok()
            .and_then(|v| v["error"].as_str().map(str::to_owned))
            .unwrap_or_else(|| format!("{REQUESTS_URL} returned {status}"));
        return Err(why);
    }
    serde_json::from_str(&text).map_err(|e| e.to_string())
}

async fn close(id: String, how: Close) -> Result<(), String> {
    let body = serde_json::to_string(&CloseBody { how }).map_err(|e| e.to_string())?;
    let response = gloo_net::http::Request::post(&format!("{REQUESTS_URL}/{id}/close"))
        .header("Content-Type", "application/json")
        .body(body)
        .map_err(|e| e.to_string())?
        .send()
        .await
        .map_err(|e| e.to_string())?;
    let text = response.text().await.unwrap_or_default();
    let error = serde_json::from_str::<serde_json::Value>(&text)
        .ok()
        .and_then(|v| v["error"].as_str().map(str::to_owned));
    match (response.status(), error) {
        (200, None) => Ok(()),
        (_, Some(e)) => Err(e),
        (status, None) => Err(format!("closing returned {status}")),
    }
}

/// The open requests, oldest due first, as rows that open.
#[component]
pub fn PrivacyRequests() -> Element {
    let mut loaded = use_resource(load);
    let state: Loaded = loaded.read().clone();
    rsx! {
        section { class: "group", "data-testid": "privacy-requests",
            h3 {
                "privacy@ requests "
                if let Some(Ok(list)) = &state {
                    span { class: "muted count", "{list.len()}" }
                }
            }
            match state {
                None => rsx! { p { class: "muted", "Loading privacy requests…" } },
                Some(Err(e)) => rsx! {
                    p { class: "muted", "Couldn't read the privacy inbox: {e}" }
                },
                Some(Ok(list)) => rsx! {
                    if list.is_empty() {
                        p { "No privacy requests are waiting." }
                    }
                    ul { class: "rows",
                        for request in list {
                            RequestRow {
                                key: "{request.id}",
                                request,
                                on_closed: move |()| loaded.restart(),
                            }
                        }
                    }
                },
            }
        }
    }
}

#[component]
fn RequestRow(request: PrivacyRequest, on_closed: EventHandler<()>) -> Element {
    let mut error = use_signal(|| None::<String>);
    let mut busy = use_signal(|| false);
    let due_class = if request.days_left < 0 {
        "badge health-red"
    } else if request.days_left <= 7 {
        "badge health-amber"
    } else {
        "badge"
    };
    let due = due_label(request.days_left);
    let subject = if request.subject.is_empty() {
        "(no subject)".to_owned()
    } else {
        request.subject.clone()
    };
    let mailto = format!("mailto:{}", request.reply_to);
    let answered_id = request.id.clone();
    let spam_id = request.id.clone();
    let act = move |id: String, how: Close| async move {
        busy.set(true);
        match close(id, how).await {
            Ok(()) => on_closed.call(()),
            Err(e) => error.set(Some(e)),
        }
        busy.set(false);
    };
    rsx! {
        li {
            details { class: "human-issue",
                summary {
                    span { class: "badge task-id", title: "The sender was given this reference", "privacy@" }
                    " "
                    span { class: "row-title", "{subject}" }
                    " "
                    span { class: due_class, "{due}" }
                }
                dl { class: "meta",
                    dt { "From" }
                    dd { "{request.from}" }
                    dt { "Answer to" }
                    dd { a { href: "{mailto}", "{request.reply_to}" } }
                    dt { "Received" }
                    dd { "{request.received}" }
                    dt { "Due" }
                    dd { "{request.due}" }
                    dt { "Automatic answer" }
                    dd { "{request.auto_answer}" }
                    dt { "Reference" }
                    dd { code { "{request.id}" } }
                }
                pre { class: "row-text", "{request.text}" }
                if let Some(e) = error() {
                    p { class: "error", role: "alert", "{e}" }
                }
                div { class: "actions",
                    button {
                        r#type: "button",
                        disabled: busy(),
                        onclick: move |_| act(answered_id.clone(), Close::Answered),
                        "Mark answered"
                    }
                    " "
                    button {
                        r#type: "button",
                        disabled: busy(),
                        title: "Erases it now",
                        onclick: move |_| act(spam_id.clone(), Close::Spam),
                        "Spam"
                    }
                }
            }
        }
    }
}
