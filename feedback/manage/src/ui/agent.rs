//! The **Agent access** page (feedback decision 0001 item 4): the admin
//! opens an agent's approve link, reads exactly what it unlocks and why
//! the agent says it needs it, and presses Approve or Deny. Below, every
//! live grant has a Revoke button.

use dioxus::prelude::*;
use feedback_dioxus::{FEEDBACK_CSS, Topic};

use super::{MANAGE_CSS, label_of, load, send};
use crate::wire::Answer;
use crate::wire::agent::{
    AGENT_PATH, AccessAction, AccessGrant, AccessPage, AccessRequest, Done, Standing,
    access_problem, agent_path,
};

/// The Agent access page. Route it at the product's `approve_path` and at
/// `<approve_path>/:code`, and show it only to the admin. `code` is the one
/// in the link, `kinds` the words for the product's kinds of feedback, and
/// `token` the admin's access token. Opening it decides nothing.
#[component]
pub fn AgentAccess(code: Option<String>, kinds: Vec<Topic>, token: String) -> Element {
    let mut busy = use_signal(|| false);
    let mut problem = use_signal(|| None::<String>);
    let path = agent_path(code.as_deref());
    let read_token = token.clone();
    let mut page = use_resource(use_reactive!(|(path, read_token)| async move {
        load::<AccessPage>(&path, &read_token).await
    }));
    let on_act = move |action: AccessAction| {
        if *busy.peek() {
            return;
        }
        let token = token.clone();
        busy.set(true);
        problem.set(None);
        spawn(async move {
            let answer = send::<Done>(AGENT_PATH, &action.body(), &token).await;
            problem.set(access_problem(&answer));
            page.restart();
            busy.set(false);
        });
    };
    rsx! {
        document::Link { rel: "stylesheet", href: FEEDBACK_CSS }
        document::Link { rel: "stylesheet", href: MANAGE_CSS }
        AgentAccessView {
            code,
            kinds,
            page: page.cloned(),
            problem: problem(),
            busy: busy(),
            on_act,
        }
    }
}

/// The Agent access page with no I/O. `page` is `None` while it loads;
/// `problem` is why the last button didn't work. An app whose page has no
/// heading of its own sets `top`, so this one is the page's `h1`.
#[component]
pub fn AgentAccessView(
    code: Option<String>,
    kinds: Vec<Topic>,
    page: Option<Answer<AccessPage>>,
    problem: Option<String>,
    busy: bool,
    #[props(default)] top: bool,
    on_act: EventHandler<AccessAction>,
) -> Element {
    let status = problem.unwrap_or_else(|| match &page {
        None => "Loading…".to_owned(),
        Some(Answer::Got(page)) if code.is_some() && page.request.is_none() => {
            "There is no request with that code. Ask the agent for a new link.".to_owned()
        }
        Some(answer) => access_problem(answer).unwrap_or_default(),
    });
    let page = match page {
        Some(Answer::Got(page)) => Some(page),
        _ => None,
    };
    rsx! {
        section { class: "manage-inbox", aria_labelledby: "agent-access-title",
            if top {
                h1 { id: "agent-access-title", "Agent access" }
            } else {
                h2 { id: "agent-access-title", "Agent access" }
            }
            p { class: "feedback-intro",
                "An agent can read this app's feedback only after you approve it here, for one hour at a time."
            }
            p { class: "feedback-status", role: "status", aria_live: "polite", "{status}" }
            if let Some(page) = page {
                if let Some(request) = page.request {
                    RequestCard { request, kinds: kinds.clone(), busy, top, on_act }
                }
                Grants { grants: page.grants, kinds, busy, top, on_act }
            }
        }
    }
}

/// The words for a list of kind ids.
fn kind_words(kinds: &[Topic], ids: &[String]) -> String {
    ids.iter()
        .map(|id| label_of(kinds, id))
        .collect::<Vec<_>>()
        .join(", ")
}

/// The date of a UTC time.
fn day(at: &str) -> &str {
    at.split('T').next().unwrap_or(at)
}

#[component]
fn RequestCard(
    request: AccessRequest,
    kinds: Vec<Topic>,
    busy: bool,
    top: bool,
    on_act: EventHandler<AccessAction>,
) -> Element {
    let standing = match request.standing {
        Standing::Waiting => format!("Waiting for you until {}.", request.expires_at),
        Standing::Approved => {
            "You approved this. While it lasts, it is in the list below.".to_owned()
        }
        Standing::Denied => "Denied. The agent can't read anything.".to_owned(),
        Standing::Expired => {
            "This ran out of time before anyone decided. Ask the agent for a new link.".to_owned()
        }
    };
    let approve = AccessAction::Approve {
        code: request.code.clone(),
    };
    let deny = AccessAction::Deny {
        code: request.code.clone(),
    };
    rsx! {
        section { class: "feedback-form manage-request", aria_labelledby: "agent-request-title",
            if top {
                h2 { id: "agent-request-title", "An agent asks to read feedback" }
            } else {
                h3 { id: "agent-request-title", "An agent asks to read feedback" }
            }
            p { class: "feedback-hint", "{standing}" }
            dl { class: "manage-facts",
                dt { "Code" }
                dd { "{request.code}" }
                dt { "Why, in the agent's words" }
                dd { class: "support-text", "{request.reason}" }
                dt { "What it can read" }
                dd { "{kind_words(&kinds, &request.kinds)}, since {day(&request.since)}" }
                dt { "What it can do" }
                dd { "Read only. It can't answer, change or delete anything." }
                dt { "For how long" }
                dd { "1 hour from when you approve, or until you revoke it" }
            }
            if request.standing == Standing::Waiting {
                p { id: "agent-request-care", class: "feedback-hint",
                    "Approve only if you expected this and the code matches the one your agent gave you."
                }
                div { class: "feedback-actions",
                    button {
                        r#type: "button",
                        class: "feedback-send",
                        aria_describedby: "agent-request-care",
                        disabled: busy,
                        onclick: move |_| on_act.call(approve.clone()),
                        "Approve"
                    }
                    button {
                        r#type: "button",
                        class: "feedback-cancel",
                        disabled: busy,
                        onclick: move |_| on_act.call(deny.clone()),
                        "Deny"
                    }
                }
            }
        }
    }
}

#[component]
fn Grants(
    grants: Vec<AccessGrant>,
    kinds: Vec<Topic>,
    busy: bool,
    top: bool,
    on_act: EventHandler<AccessAction>,
) -> Element {
    rsx! {
        section { class: "manage-inbox", aria_labelledby: "agent-grants-title",
            if top {
                h2 { id: "agent-grants-title", "Who can read now" }
            } else {
                h3 { id: "agent-grants-title", "Who can read now" }
            }
            if grants.is_empty() {
                p { class: "feedback-hint", "No agent can read feedback now." }
            } else {
                ul { class: "manage-list",
                    for grant in grants {
                        li { key: "{grant.code}", class: "manage-item",
                            p { class: "support-who",
                                "{grant.code}, until {grant.expires_at}: {kind_words(&kinds, &grant.kinds)}, since {day(&grant.since)}"
                            }
                            p { class: "support-text", "{grant.reason}" }
                            button {
                                r#type: "button",
                                class: "feedback-cancel manage-open",
                                aria_label: "Revoke {grant.code}",
                                disabled: busy,
                                onclick: {
                                    let code = grant.code.clone();
                                    move |_| on_act.call(AccessAction::Revoke { code: code.clone() })
                                },
                                "Revoke"
                            }
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests;
