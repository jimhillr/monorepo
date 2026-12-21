//! Sharing (sparkhill decision 0007 item 3), a guardian's view: share one
//! of their learners' practice with an expert (decision 0005), the share
//! panel that was in the settings panel. Each learner's sharing is kept
//! under the ID their practice is kept under (`progress::session_learner`).

use crate::Route;
use crate::components::learner_session::{SessionState, call};
use crate::components::page_head::{self, PageHead};
use crate::components::share_panel::SharePanel;
use crate::components::sign_in_here::SignInHere;
use crate::learner_session as session;
use crate::progress;
use dioxus::prelude::*;

const FIELD: &str = "font-size: 1.05rem; padding: 10px 12px; border: 2px solid #178CA4; border-radius: 8px; background: white; width: 100%; box-sizing: border-box;";

#[component]
pub fn Sharing() -> Element {
    let state = use_context::<SessionState>();
    let token = (state.phase)().guardian_token().map(str::to_owned);
    rsx! {
        PageHead { head: page_head::SHARING }
        section {
            "aria-labelledby": "sharing-title",
            style: "max-width: 560px; margin: 0 auto; color: #072A40; display: flex; flex-direction: column; gap: 14px;",
            h1 { id: "sharing-title", style: "margin: 0; color: #178CA4; font-size: 1.4rem;", "Sharing" }
            if let Some(token) = token {
                Learners { token }
            } else {
                SignInHere {
                    purpose: "Where a guardian shares one of their learners' practice with one of Blue Eel's experts, and stops sharing. Sign in to see your learners.",
                    back: Route::Sharing {},
                }
            }
        }
    }
}

/// The guardian's learners to pick from, and the picked one's panel.
#[component]
fn Learners(token: String) -> Element {
    let mut learners = use_signal(|| None::<Vec<session::Learner>>);
    let mut picked = use_signal(|| None::<String>);
    let mut problem = use_signal(|| None::<String>);
    use_future(move || {
        let token = token.clone();
        async move {
            let answer = call(&token, None).await;
            match session::page(&answer.body).filter(|_| answer.status == 200) {
                Some(page) => {
                    picked.set(page.learners.first().map(|l| l.id.clone()));
                    learners.set(Some(page.learners));
                }
                None => problem.set(Some(session::problem(answer.status, &answer.body))),
            }
        }
    });
    let all = learners().unwrap_or_default();
    let shown = picked().and_then(|id| all.iter().find(|l| l.id == id).cloned());
    rsx! {
        if let Some(words) = problem() {
            p { class: "session-problem", role: "status", style: "margin: 0; color: #9B1C1C;", "{words}" }
        }
        if learners().is_some_and(|l| l.is_empty()) {
            p { style: "margin: 0;",
                "You haven't added any learners yet. Add them under "
                Link { to: crate::Route::MyLearners {}, "My learners" }
                "."
            }
        }
        if all.len() > 1 {
            label { style: "display: flex; flex-direction: column; gap: 6px; font-weight: 600;",
                "Learner"
                select {
                    name: "learner",
                    style: FIELD,
                    onchange: move |e| picked.set(Some(e.value())),
                    for l in all.clone() {
                        option { key: "{l.id}", value: "{l.id}", selected: picked().as_deref() == Some(l.id.as_str()), "{l.nickname}" }
                    }
                }
            }
        }
        if let Some(l) = shown {
            SharePanel { key: "{l.id}", learner: progress::session_learner(&l.id), name: l.nickname.clone() }
        }
    }
}
