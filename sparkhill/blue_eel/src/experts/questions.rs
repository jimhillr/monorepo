//! Questions for the experts (expert feedback phase 1,
//! `../../issues/README.md#expert-feedback`): what Blue Eel's waiting
//! to-dos need its domain experts to answer. The questions come from the
//! repo (`sparkhill/docs/expert-questions.toml`, compiled into the API
//! Worker); an expert opens what a question is about (the Practice lab
//! set up for it, or the letters at a version), picks an answer, writes
//! a note and sends it. Everyone on the experts' pages sees the answers
//! and replies, and the admin closes a question with an outcome in their
//! own words. Answers stay stored in Blue Eel (Jim, 2026-12-15); an agent
//! reads them, without names, only while the admin lets it (`agents.rs`).
//! Nothing about a learner is ever part of one.

mod view;
pub mod wire;

use dioxus::prelude::*;

use crate::experts::feedback::client;
pub use view::{QuestionsView, lab_words};
use wire::{Action, QuestionsPage};

/// What the last change did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Notice {
    Done(String),
    Failed(String),
}

/// The questions, shared through the Questions page's context.
#[derive(Clone, PartialEq)]
pub struct Questions {
    /// `None` while loading, then the questions or why they didn't load.
    pub page: Signal<Option<Result<QuestionsPage, String>>>,
    /// A change is on its way: the buttons wait.
    pub busy: Signal<bool>,
    pub notice: Signal<Option<Notice>>,
    /// The signed-in expert's access token for the app's API.
    token: String,
    /// What their answers and replies are signed with.
    pub name: String,
}

impl Questions {
    /// Send `action`; on success, empty each of `drafts` (the boxes it came
    /// from).
    pub fn send(&self, action: Action, drafts: Vec<Signal<String>>) {
        let (mut page, mut busy, mut notice) = (self.page, self.busy, self.notice);
        let token = self.token.clone();
        spawn(async move {
            busy.set(true);
            let answer = client::call::<QuestionsPage, Action>(
                &crate::experts::api_url(wire::PATH),
                &token,
                Some(&action),
            )
            .await;
            notice.set(Some(match &answer {
                Ok(_) => Notice::Done(done_words(&action).to_owned()),
                Err(error) => Notice::Failed(error.clone()),
            }));
            // The words stay in the boxes when they weren't saved.
            if let Ok(after) = answer {
                page.set(Some(Ok(after)));
                for mut draft in drafts {
                    draft.set(String::new());
                }
            }
            busy.set(false);
        });
    }

    /// The questions, once loaded.
    #[must_use]
    pub fn loaded(&self) -> Option<QuestionsPage> {
        self.page
            .read()
            .as_ref()
            .and_then(|p| p.as_ref().ok())
            .cloned()
    }
}

/// Load the questions for the signed-in expert (`token`, signing as
/// `name`) and share them with the page below.
pub fn use_questions(token: String, name: String) -> Questions {
    let page = use_signal(|| None);
    let busy = use_signal(|| false);
    let notice = use_signal(|| None);
    let questions = use_context_provider(|| Questions {
        page,
        busy,
        notice,
        token,
        name,
    });
    let loader = questions.clone();
    use_future(move || {
        let (mut page, token) = (loader.page, loader.token.clone());
        async move {
            page.set(Some(
                client::call::<QuestionsPage, Action>(
                    &crate::experts::api_url(wire::PATH),
                    &token,
                    None,
                )
                .await,
            ));
        }
    });
    questions
}

/// What the notice says after `action` worked.
fn done_words(action: &Action) -> &'static str {
    match action {
        Action::Answer { .. } => {
            "Your answer is saved. Everyone using the experts' pages can see it now."
        }
        Action::Reply { .. } => "Your reply is saved.",
        Action::Close { .. } => "The question is closed, with your outcome.",
        Action::Reopen { .. } => "The question is open again.",
    }
}

#[cfg(test)]
mod tests;
