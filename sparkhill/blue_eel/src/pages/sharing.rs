//! Sharing (sparkhill decision 0007 item 3), a guardian's view: share one
//! of their learners with an expert or educator through a grant the
//! guardian approves (decision 0006 item 5, rights phase 3), answer
//! requests, and renew or stop what is shared (`components/grants.rs`).
//! The Worker answers "isn't open yet" while `LEARNER_SHARING` is off.

use crate::Route;
use crate::components::grants::GuardianGrants;
use crate::components::learner_session::SessionState;
use crate::components::page_head::{self, PageHead};
use crate::components::sign_in_here::SignInHere;
use crate::grown_ups::{GrownUpsPart, Part};
use crate::guardian_mode::wire::{GUARDIAN_PATH, GuardianPage};
use crate::guardian_mode::{self};
use crate::learner_session::{Answer, call_path_js};
use dioxus::document::eval;
use dioxus::prelude::*;

#[component]
pub fn Sharing() -> Element {
    let state = use_context::<SessionState>();
    let token = (state.phase)().guardian_token().map(str::to_owned);
    rsx! {
        PageHead { head: page_head::SHARING.head }
        section {
            "aria-labelledby": "sharing-title",
            class: "eel-page",
            h1 { id: "sharing-title", class: "eel-title", "Sharing" }
            if let Some(token) = token {
                GrownUpsPart { part: Part::Sharing { token } }
            } else {
                SignInHere {
                    purpose: "Where a guardian shares one of their learners with an expert or a teacher, answers their requests, and stops sharing. Sign in to see your learners.",
                    back: Route::Sharing {},
                }
            }
        }
    }
}

/// The guardian's learners and the notice's words, then their grants.
#[component]
pub fn Learners(token: String) -> Element {
    let mut page = use_signal(|| None::<Result<GuardianPage, String>>);
    let loading = token.clone();
    use_future(move || {
        let token = loading.clone();
        async move {
            let answer = Answer::parse(
                &eval(&call_path_js(GUARDIAN_PATH, &token, None))
                    .join::<String>()
                    .await
                    .unwrap_or_default(),
            );
            page.set(Some(guardian_mode::read(answer.status, &answer.body)));
        }
    });
    let loaded = page.read().clone();
    rsx! {
        match loaded {
            None => rsx! { p { role: "status", class: "eel-note", "Loading your learners…" } },
            Some(Err(words)) => rsx! { p { role: "alert", class: "eel-failed", "{words}" } },
            Some(Ok(page)) => rsx! {
                if page.learners.is_empty() {
                    p { class: "eel-plain",
                        "You haven't added any learners yet. Add them under "
                        Link { to: crate::Route::MyLearners {}, "My learners" }
                        "."
                    }
                }
                GuardianGrants { token: token.clone(), learners: page.learners, notice_items: page.notice_items }
            },
        }
    }
}
