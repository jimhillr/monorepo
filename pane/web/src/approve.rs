//! The Approve page: the review queue from decision 0014. It asks pane's
//! Worker, which reads GitHub with a read-only token: approving still happens
//! on GitHub, one tap from each row. The last list that loaded is kept in
//! this browser and shown, with its age, when a read fails.

use dioxus::prelude::*;
use pane_model::queue::{self, Load, Queue, QueueItem, Stack};

use crate::shown::{Shown, ShownNote, use_shown};
use crate::{now, storage, view};

/// GET one of pane's own GitHub routes.
pub(crate) async fn get_text(url: &str) -> Result<String, String> {
    let response = gloo_net::http::Request::get(url)
        .send()
        .await
        .map_err(|e| e.to_string())?;
    let status = response.status();
    let body = response.text().await.map_err(|e| e.to_string())?;
    if status == 200 {
        Ok(body)
    } else {
        Err(queue::refusal(status, &body))
    }
}

/// The last list that loaded in this browser, if it kept one.
fn kept() -> Option<Load> {
    let json = storage()?.get_item(queue::LOAD_KEY).ok()??;
    serde_json::from_str(&json).ok()
}

/// Keep `load` for the next failed read. No storage only loses that.
fn keep(load: &Load) {
    if let (Some(storage), Ok(json)) = (storage(), serde_json::to_string(load)) {
        let _ = storage.set_item(queue::LOAD_KEY, &json);
    }
}

/// The list to show, if there is one, and why it isn't a new one.
#[derive(Clone, PartialEq)]
struct Listed {
    load: Option<Load>,
    failed: Option<String>,
}

async fn load_queue() -> Listed {
    match read_queue().await {
        Ok(load) => {
            keep(&load);
            Listed {
                load: Some(load),
                failed: None,
            }
        }
        Err(why) => Listed {
            load: kept(),
            failed: Some(why),
        },
    }
}

async fn read_queue() -> Result<Load, String> {
    let pulls = queue::parse_pulls(&get_text(queue::PULLS_URL).await?)?;
    let ready = queue::parse_ready(&get_text(queue::READY_URL).await?, &pulls)?;
    Ok(Load {
        pulls,
        ready,
        at: now(),
    })
}

#[component]
pub fn Approve() -> Element {
    let mut loaded = use_resource(load_queue);
    let numbers = use_memo(move || match &*loaded.read() {
        Some(Listed { load: Some(l), .. }) => l.pulls.iter().map(|p| p.number).collect(),
        _ => Vec::new(),
    });
    let mut pulls = use_shown(numbers);
    let shown = pulls.shown.read().clone();
    let state = loaded.read().clone();
    rsx! {
        h1 { "Approve" }
        p { class: "muted",
            "Pull requests whose checks passed and that wait on your review, clear ones first. "
            "Approve opens the pull request's changes on GitHub: Review changes, Approve, Submit. "
            "Stacks get one approval for the whole stack. "
            "A human-review badge means a red attention tag or a cost change: it merges only once a person approves it."
        }
        match state {
            None => rsx! { p { class: "muted", "Loading pull requests from GitHub…" } },
            Some(Listed { load, failed }) => rsx! {
                if let Some(why) = failed.clone() {
                    div { class: "error", role: "alert",
                        p { "Couldn't load the pull requests." }
                        p { class: "muted", "{why}" }
                        if let Some(l) = &load {
                            p { "This is the last list that loaded, {view::age(l.at, now())}." }
                        }
                    }
                    button {
                        r#type: "button",
                        class: "action",
                        onclick: move |_| {
                            loaded.restart();
                            pulls.restart();
                        },
                        "Try again"
                    }
                }
                if let Some(l) = load {
                    ShownNote { shown: shown.clone() }
                    if shown != Shown::Reading {
                        QueueBody { queue: queue::build(&l.pulls, &l.ready, |n| shown.has(n)), at: l.at }
                        if failed.is_none() {
                            button {
                                r#type: "button",
                                class: "action",
                                onclick: move |_| {
                                    loaded.restart();
                                    pulls.restart();
                                },
                                "Refresh"
                            }
                        }
                    }
                }
            },
        }
    }
}

#[component]
fn QueueBody(queue: Queue, at: i64) -> Element {
    let q = queue;
    let now = now();
    let approve = q.approve.len();
    let decide = q.decide.len();
    rsx! {
        ul { class: "stats", "data-testid": "queue-counts",
            li { span { class: "stat", strong { "{approve}" } " to approve" } }
            li { span { class: "stat", strong { "{decide}" } " need a decision" } }
            li { span { class: "stat", strong { "{q.waiting}" } " waiting on checks or landing" } }
        }
        section { class: "group",
            h2 { "Ready to approve" }
            if q.approve.is_empty() {
                p { "Nothing is waiting for your approval." }
            }
            ul { class: "rows", "data-testid": "queue-approve",
                for item in q.approve {
                    QueueRow { key: "{item.number}", item, now }
                }
            }
        }
        if !q.decide.is_empty() {
            section { class: "group",
                h2 { "Needs a decision first" }
                p { class: "muted", "Labelled needs-human or credential-change: read what the pull request asks you to decide." }
                ul { class: "rows", "data-testid": "queue-decide",
                    for item in q.decide {
                        QueueRow { key: "{item.number}", item, now }
                    }
                }
            }
        }
        if !q.stacks.is_empty() {
            section { class: "group",
                h2 { "Stacks" }
                p { class: "muted",
                    "Stacked pull requests can only reach main together. Their thread opens one pull request "
                    "for the whole stack into main, and that one approval covers it (decision 0014)."
                }
                ul { class: "rows", "data-testid": "queue-stacks",
                    for stack in q.stacks {
                        StackRow { key: "{stack.root}", stack }
                    }
                }
            }
        }
        p { class: "muted", "{q.drafts} drafts not shown. Loaded from GitHub {view::age(at, now)}." }
    }
}

#[component]
fn QueueRow(item: QueueItem, now: i64) -> Element {
    let age = view::days_since(&item.created_at, now).map(view::days_label);
    let word = item.attention.word();
    rsx! {
        li { "data-attention": "{word}",
            a { class: "row-title", href: "{item.url}", "#{item.number} {item.title}" }
            if !item.summary.is_empty() {
                p { class: "row-text", "{item.summary}" }
            }
            div { class: "meta",
                span { class: "badge attention-{word}", "{word}" }
                if item.human_review {
                    span { class: "badge human-review", title: "Merges only once a human approves it",
                        "{queue::HUMAN_REVIEW_LABEL}"
                    }
                }
                for label in item.badges.iter() {
                    span { class: "badge attention-{word}", "{label}" }
                }
                if item.covers > 1 {
                    span { class: "badge", "covers {item.covers} pull requests" }
                }
                if let Some(age) = age {
                    span { "{age}" }
                }
                span { "{item.author}" }
                a { class: "approve", href: "{item.review_url}", "Approve on GitHub" }
            }
        }
    }
}

#[component]
fn StackRow(stack: Stack) -> Element {
    let n = stack.numbers.len();
    rsx! {
        li {
            p { class: "row-text", "{n} pull requests on {stack.base}" }
            div { class: "meta",
                for number in stack.numbers {
                    a { href: "{pane_model::REPO_URL}/pull/{number}", "#{number}" }
                }
            }
        }
    }
}
