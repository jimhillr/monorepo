//! What's new (expert feedback phase 3, `../../issues/README.md#expert-feedback`):
//! how many questions and notes have something new since this expert last
//! opened them, beside **Questions** and **Feedback** in the left bar, the
//! marks on what is new in the lists, and for the admin a line on every
//! page with how many answers and notes wait.
//!
//! The Worker keeps when each account last opened each view, so the counts
//! and marks are the same on every device. Nothing about it is kept here.

#[cfg(test)]
mod tests;
pub mod wire;

use dioxus::document::eval;
use dioxus::prelude::*;

use crate::account::{Account, Role};
use crate::actor;
use crate::components::learner_session::SessionState;
use crate::learner_session::{Answer, call_path_js};
use wire::{News, Opened, PATH, View};

impl News {
    /// What the left bar says beside `view`: `2 new`, or nothing.
    #[must_use]
    pub fn beside(&self, view: actor::View) -> Option<String> {
        let count = match view {
            actor::View::Questions => self.questions,
            actor::View::Feedback => self.feedback,
            _ => 0,
        };
        (count > 0).then(|| format!("{count} new"))
    }

    /// The admin's line on how many answers and notes wait for them, or
    /// `None` when none do.
    #[must_use]
    pub fn for_admin(&self) -> Option<String> {
        let some = |n: u32, one: &str| match n {
            0 => None,
            1 => Some(format!("1 new {one}")),
            n => Some(format!("{n} new {one}s")),
        };
        let what: Vec<String> = [some(self.answers, "answer"), some(self.notes, "note")]
            .into_iter()
            .flatten()
            .collect();
        (!what.is_empty()).then(|| format!("{} since you last looked.", what.join(" and ")))
    }
}

/// Asks the Worker for `account`'s news, or tells it they opened a view.
/// `None` when it can't be read: the counts only help, so nothing says so.
/// It runs right after any sign-in, in the main file, so it calls the way
/// the rest of the main file does and leaves the experts' `reqwest` to
/// their own download (SPRK-013).
async fn call(token: &str, opened: Option<View>) -> Option<News> {
    let opened = opened.and_then(|opened| serde_json::to_string(&Opened { opened }).ok());
    let answer = Answer::parse(
        &eval(&call_path_js(PATH, token, opened.as_deref()))
            .join::<String>()
            .await
            .unwrap_or_default(),
    );
    (answer.status == 200)
        .then(|| serde_json::from_str(&answer.body).ok())
        .flatten()
}

/// Whether `account` has the pages that count news: an expert past the
/// agreement, or the admin.
#[must_use]
pub fn counts_for(account: &Account) -> bool {
    account.holds(Role::Admin) || (account.holds(Role::Expert) && !account.waiting.expert_agreement)
}

/// The account that asked with `token`, unless they signed out since.
fn still<'a>(account: &'a mut Option<Account>, token: &str) -> Option<&'a mut Account> {
    account.as_mut().filter(|a| a.token.0 == token)
}

/// Reads the news of the expert or admin who just signed in into their
/// account, unless a view they opened has answered with newer.
pub async fn load(mut account: Signal<Option<Account>>) {
    let token = account
        .peek()
        .as_ref()
        .filter(|a| counts_for(a))
        .map(|a| a.token.0.clone());
    let Some(token) = token else { return };
    let Some(news) = call(&token, None).await else {
        return;
    };
    account.with_mut(|account| {
        if let Some(account) = still(account, &token) {
            account.news.get_or_insert(news);
        }
    });
}

/// Tells the Worker once that `view` was opened, when `shown` says its list
/// is on screen, so a list that didn't load stays new.
pub fn use_opened(token: String, view: View, shown: impl Fn() -> bool + 'static) {
    let account = try_use_context::<SessionState>().map(|s| s.account);
    let mut told = use_signal(|| false);
    use_effect(move || {
        if !shown() || *told.peek() {
            return;
        }
        told.set(true);
        let token = token.clone();
        // Not `spawn`: the answer still counts if they open another view.
        dioxus::core::spawn_forever(async move {
            let news = call(&token, Some(view)).await;
            if let (Some(news), Some(mut account)) = (news, account) {
                account.with_mut(|account| {
                    if let Some(account) = still(account, &token) {
                        account.news = Some(news);
                    }
                });
            }
        });
    });
}

/// The mark on something new in a list.
#[component]
pub fn NewMark(#[props(default = "New")] words: &'static str) -> Element {
    rsx! { span { class: "news-mark", "{words}" } }
}

/// The admin's line on what waits for them, above every page.
#[component]
pub fn AdminNews() -> Element {
    let news = try_use_context::<SessionState>()
        .and_then(|s| s.account.read().as_ref().and_then(|a| a.news))
        .unwrap_or_default();
    rsx! { AdminNewsLine { news } }
}

/// [`AdminNews`], for `news`.
#[component]
pub fn AdminNewsLine(news: News) -> Element {
    rsx! {
        if let Some(words) = news.for_admin() {
            p { class: "feedback-notice admin-news", "{words}" }
        }
    }
}
