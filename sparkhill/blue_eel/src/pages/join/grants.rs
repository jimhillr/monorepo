//! `/join` for the two grant invitations, after sign-in (sparkhill
//! decision 0006 item 5, rights phase 3; decision 0008 item 8):
//!
//! - **A follow link** from an expert or educator: the guardian answers
//!   the adult question if they haven't, picks one of their learners,
//!   reads what sharing keeps, and approves (`accept_follow`). Nothing is
//!   shared before.
//! - **A share link** from a guardian: the expert or educator accepts it
//!   (`accept_share`), and Learners shared with me opens. The Worker
//!   refuses anyone who isn't an appointed expert past the agreement or
//!   an adult who confirmed they teach.

use super::{BUTTON, CARD, FAILED, NOTE, QUIET_BUTTON, send};
use crate::Route;
use crate::components::grants::SharingKeeps;
use crate::components::my_learners::{FIELD, GuardianPanel, INPUT};
use crate::grants;
use crate::grants::wire::GrantsAction;
use crate::guardian_mode::invitation;
use crate::guardian_mode::wire::{GuardianAction, GuardianPage};
use dioxus::document::eval;
use dioxus::prelude::*;

/// What a guardian sees after declining: nothing was shared.
#[component]
fn Declined() -> Element {
    rsx! {
        p { role: "status", style: CARD,
            "You declined. Nothing was shared, and the invitation ends by itself. Let whoever sent it know if you'd like them to."
        }
        Link { to: Route::Home {}, style: "color: #0E7A80; font-weight: 600;", "Back to Blue Eel" }
    }
}

/// A guardian answers an expert's or educator's follow link for one
/// learner.
#[component]
pub fn ApproveFollow(token: String, code: String) -> Element {
    let mut page = use_signal(|| None::<Result<GuardianPage, String>>);
    let mut error = use_signal(|| None::<String>);
    let mut busy = use_signal(|| false);
    let mut declined = use_signal(|| false);
    let mut picked = use_signal(String::new);
    let mut agreed = use_signal(|| false);
    let loading = token.clone();
    use_future(move || {
        let token = loading.clone();
        async move {
            let first = send(&token, None).await;
            if let Ok(p) = &first {
                picked.set(p.learners.first().map(|l| l.id.clone()).unwrap_or_default());
            }
            page.set(Some(first));
        }
    });
    let asking = token.clone();
    let on_adult = EventHandler::new(move |action: GuardianAction| {
        let token = asking.clone();
        spawn(async move {
            busy.set(true);
            error.set(None);
            match send(&token, Some(&action)).await {
                Ok(next) => {
                    picked.set(
                        next.learners
                            .first()
                            .map(|l| l.id.clone())
                            .unwrap_or_default(),
                    );
                    page.set(Some(Ok(next)));
                }
                Err(words) => error.set(Some(words)),
            }
            busy.set(false);
        });
    });
    if declined() {
        return rsx! { Declined {} };
    }
    let loaded = page.read().clone();
    rsx! {
        match loaded {
            None => rsx! { p { role: "status", style: NOTE, "Checking your account…" } },
            Some(Err(words)) => rsx! { p { role: "alert", style: FAILED, "{words}" } },
            Some(Ok(page)) if !page.adult.as_ref().is_some_and(|a| a.guardian) || page.learners.is_empty() => rsx! {
                p { style: "margin: 0; font-weight: 600;", "First, set up your family: guardians on Blue Eel are adults, and the request is for one of your learners." }
                GuardianPanel { page, error: error(), busy: busy(), on_action: on_adult }
            },
            Some(Ok(page)) => rsx! {
                if let Some(words) = error() {
                    p { role: "alert", style: FAILED, "{words}" }
                }
                if page.learners.len() > 1 {
                    label { style: FIELD,
                        "Which learner?"
                        select {
                            name: "learner",
                            style: INPUT,
                            onchange: move |e| picked.set(e.value()),
                            for l in page.learners.clone() {
                                option { key: "{l.id}", value: "{l.id}", selected: picked() == l.id, "{l.nickname}" }
                            }
                        }
                    }
                } else if let Some(l) = page.learners.first() {
                    p { style: "margin: 0;", "For {l.nickname}." }
                }
                SharingKeeps { items: page.notice_items.clone() }
                label { style: "display: flex; gap: 8px; align-items: flex-start;",
                    input {
                        r#type: "checkbox",
                        name: "agree",
                        checked: agreed(),
                        onchange: move |e| agreed.set(e.checked()),
                    }
                    "I'm their parent or legal guardian, I've read what sharing keeps, and I approve it."
                }
                div { style: "display: flex; gap: 12px; flex-wrap: wrap;",
                    button {
                        r#type: "button",
                        style: BUTTON,
                        disabled: busy() || !agreed() || picked().is_empty(),
                        onclick: move |_| {
                            let token = token.clone();
                            let action = GrantsAction::AcceptFollow { code: code.clone(), learner: picked(), notice: page.notice };
                            spawn(async move {
                                busy.set(true);
                                error.set(None);
                                match grants::send(&token, Some(&action)).await {
                                    Ok(_) => {
                                        let _ = eval(&invitation::forget_js());
                                        navigator().push(Route::Sharing {});
                                    }
                                    Err(words) => error.set(Some(words)),
                                }
                                busy.set(false);
                            });
                        },
                        "Approve"
                    }
                    button {
                        r#type: "button",
                        style: QUIET_BUTTON,
                        disabled: busy(),
                        onclick: move |_| {
                            let _ = eval(&invitation::forget_js());
                            declined.set(true);
                        },
                        "Decline"
                    }
                }
            },
        }
    }
}

/// An expert or educator accepts a guardian's share link.
#[component]
pub fn AcceptShare(token: String, code: String) -> Element {
    let mut error = use_signal(|| None::<String>);
    let mut busy = use_signal(|| false);
    let mut declined = use_signal(|| false);
    if declined() {
        return rsx! { Declined {} };
    }
    let accept = move |_| {
        let token = token.clone();
        let action = GrantsAction::AcceptShare { code: code.clone() };
        spawn(async move {
            busy.set(true);
            error.set(None);
            match grants::send(&token, Some(&action)).await {
                Ok(_) => {
                    let _ = eval(&invitation::forget_js());
                    navigator().push(Route::SharedLearners {});
                }
                Err(words) => error.set(Some(words)),
            }
            busy.set(false);
        });
    };
    rsx! {
        if let Some(words) = error() {
            p { role: "alert", style: FAILED, "{words}" }
        }
        p { style: NOTE, "Only Blue Eel's experts, and adults who confirmed they teach, can accept." }
        div { style: "display: flex; gap: 12px; flex-wrap: wrap;",
            button { r#type: "button", style: BUTTON, disabled: busy(), onclick: accept, "Accept" }
            button {
                r#type: "button",
                style: QUIET_BUTTON,
                disabled: busy(),
                onclick: move |_| {
                    let _ = eval(&invitation::forget_js());
                    declined.set(true);
                },
                "Decline"
            }
        }
    }
}
