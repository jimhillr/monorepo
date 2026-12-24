//! The admin's Agent access page (expert feedback phase 4, feedback
//! decision 0001 item 4): an agent that wants to read the experts' notes
//! and answers asks Blue Eel's API Worker and gets a link here with a code
//! after the `#`. The admin reads what it asks for and why, then approves
//! it for one hour, denies it, or ends one already approved. Opening the
//! link decides nothing.
//!
//! The page itself is the shared one (`feedback_manage`), drawn with Blue
//! Eel's own styles; this file only makes its calls, to the API Worker on
//! its own host. The Worker refuses anyone but the admin.

use dioxus::prelude::*;
use feedback_manage::ui::{AgentAccessView, Topic};
use feedback_manage::wire::Answer;
use feedback_manage::wire::agent::{
    AGENT_PATH, AccessAction, AccessPage, Done, access_problem, agent_path,
};

use crate::experts::feedback::client;

/// The code in the approve link the page was opened with, or empty.
#[derive(Clone, Copy)]
pub struct AskedCode(pub Signal<String>);

/// The words for each kind an agent can read
/// (`../blue_eel_manage_worker/src/agent/views.rs`).
fn kinds() -> Vec<Topic> {
    vec![
        Topic::new("letter", "notes on letters"),
        Topic::new("practice", "notes on practice"),
        Topic::new("answer", "answers to questions"),
        Topic::new("outcome", "closed questions' outcomes"),
    ]
}

/// The page for the signed-in admin.
#[component]
pub fn AgentsPage(token: String) -> Element {
    let asked = try_use_context::<AskedCode>();
    let code = asked.map(|a| (a.0)()).filter(|code| !code.is_empty());
    let mut busy = use_signal(|| false);
    let mut problem = use_signal(|| None::<String>);
    let path = agent_path(code.as_deref());
    let read_token = token.clone();
    let mut page = use_resource(use_reactive!(|(path, read_token)| async move {
        call::<AccessPage>(&path, &read_token, None).await
    }));
    let on_act = move |action: AccessAction| {
        if *busy.peek() {
            return;
        }
        let token = token.clone();
        busy.set(true);
        problem.set(None);
        spawn(async move {
            let answer = call::<Done>(AGENT_PATH, &token, Some(action.body())).await;
            problem.set(access_problem(&answer));
            page.restart();
            busy.set(false);
        });
    };
    rsx! {
        div { class: "agent-access",
            AgentAccessView {
                code,
                kinds: kinds(),
                page: page.cloned(),
                problem: problem(),
                busy: busy(),
                top: true,
                on_act,
            }
            p { class: "manage-note",
                "Agents see the notes and answers without names, emails or accounts: each expert is a label such as expert-1. They never see a learner's practice."
            }
        }
    }
}

/// `GET`s `path` on the API Worker, or `POST`s `body` to it.
async fn call<T: serde::de::DeserializeOwned>(
    path: &str,
    token: &str,
    body: Option<String>,
) -> Answer<T> {
    match client::send(&crate::experts::api_url(path), token, body).await {
        Ok((status, body)) => Answer::from_status(status, &body),
        Err(_) => Answer::Failed("no connection".to_owned()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_kind_the_worker_unlocks_has_words() {
        let config = include_str!("../../../blue_eel_manage_worker/src/agent/views.rs");
        let kinds = kinds();
        for kind in &kinds {
            assert!(
                config.contains(&format!("const KIND: &'static str = \"{}\";", kind.id)),
                "{}",
                kind.id
            );
        }
        assert_eq!(
            config.matches("const KIND: &'static str").count(),
            kinds.len()
        );
    }
}
