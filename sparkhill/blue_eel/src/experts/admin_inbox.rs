//! The admin's **Inbox**, their home (standards decision 0055 item 8): the
//! page every product mounts from `access_admin_area`, with how many wait
//! in each of Blue Eel's inboxes. The counts come from `/api/me` with the
//! sign-in, and are read again each time the page opens.

use access_admin_area::ui::{AdminInbox, Place};
use access_admin_area::{Attention, Inbox};
use dioxus::document::eval;
use dioxus::prelude::*;

use crate::Route;
use crate::account;
use crate::components::learner_session::SessionState;
use crate::learner_session::{Answer, call_path_js};

/// The inboxes Blue Eel has. Privacy requests join when they move here
/// (../../../../design_system/issues/privacy-inbox-as-a-library.md).
const INBOXES: [Inbox; 5] = [
    Inbox::Support,
    Inbox::Answers,
    Inbox::Notes,
    Inbox::Feedback,
    Inbox::Access,
];

/// The page `inbox` opens; `None` for one Blue Eel doesn't have.
fn route(inbox: Inbox) -> Option<Route> {
    match inbox {
        Inbox::Privacy => None,
        Inbox::Support => Some(Route::SupportInbox {}),
        Inbox::Answers => Some(Route::Questions {}),
        Inbox::Notes => Some(Route::Feedback {}),
        Inbox::Feedback => Some(Route::FeedbackInbox {}),
        Inbox::Access => Some(Route::Experts {}),
    }
}

/// Asks the Worker what waits now. `None` when it can't be read: the page
/// then keeps the last counts.
async fn counts(token: &str) -> Option<Attention> {
    let answer = Answer::parse(
        &eval(&call_path_js(account::PATH, token, None))
            .join::<String>()
            .await
            .unwrap_or_default(),
    );
    account::attention(answer.status, &answer.body)
}

/// The Inbox, for the admin signed in with `token`.
#[component]
pub fn InboxPage(token: String) -> Element {
    let account = try_use_context::<SessionState>().map(|s| s.account);
    let attention =
        account.and_then(|a| a.read().as_ref().and_then(|a| a.waiting.attention.clone()));
    use_effect(move || {
        let token = token.clone();
        spawn(async move {
            let (Some(mut account), Some(now)) = (account, counts(&token).await) else {
                return;
            };
            account.with_mut(|account| {
                if let Some(account) = account.as_mut().filter(|a| a.token.0 == token) {
                    account.waiting.attention = Some(now);
                }
            });
        });
    });
    let places: Vec<Place> = INBOXES
        .into_iter()
        .filter_map(|inbox| {
            let href = route(inbox)?.to_string();
            Some(Place { inbox, href })
        })
        .collect();
    rsx! {
        AdminInbox {
            product: "Blue Eel",
            places,
            attention,
            on_open: |inbox| {
                if let Some(route) = route(inbox) {
                    navigator().push(route);
                }
            },
        }
    }
}
