//! `/join` for the three grant invitations, after sign-in (sparkhill
//! decision 0006 item 5, rights phase 3; decision 0008 item 8):
//!
//! - **A follow link** from an expert or educator: the guardian answers
//!   the adult question if they haven't, picks one of their learners,
//!   reads what sharing keeps, and approves (`accept_follow`). Nothing is
//!   shared before.
//! - **A share link** from a guardian: the expert or educator accepts it
//!   (`accept_share`), and the page it is on opens: an expert's Learners
//!   shared with me, or an educator's My students. The Worker refuses anyone
//!   who isn't an appointed expert past the agreement or an adult who
//!   confirmed they teach.

use super::send;
use crate::Route;
use crate::account::Role;
use crate::components::grants::{CallThem, CallYou, FAMILY_SEES, SharingKeeps};
use crate::components::learner_session::SessionState;
use crate::components::my_learners::GuardianPanel;
use crate::grants;
use crate::grants::wire::{GrantsAction, GrantsPage, Kind};
use crate::guardian_mode::invitation;
use crate::guardian_mode::wire::{GuardianAction, GuardianPage};
use dioxus::document::eval;
use dioxus::prelude::*;

/// What a guardian sees after declining: nothing was shared.
#[component]
fn Declined() -> Element {
    rsx! {
        p { role: "status", class: "eel-card eel-card-2",
            "You declined. Nothing was shared, and the invitation ends by itself. Let whoever sent it know if you'd like them to."
        }
        Link { to: Route::Home {}, class: "eel-way-back", "Back to Blue Eel" }
    }
}

/// A guardian answers an expert's or educator's follow link for one
/// learner.
#[component]
pub fn Approve(token: String, code: String) -> Element {
    let state = use_context::<SessionState>();
    let mut page = use_signal(|| None::<Result<GuardianPage, String>>);
    let mut error = use_signal(|| None::<String>);
    let mut busy = use_signal(|| false);
    let mut declined = use_signal(|| false);
    let mut picked = use_signal(String::new);
    let mut agreed = use_signal(|| false);
    let label = use_signal(String::new);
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
            None => rsx! { p { role: "status", class: "eel-note", "Checking your account…" } },
            Some(Err(words)) => rsx! { p { role: "alert", class: "eel-failed", "{words}" } },
            Some(Ok(page)) if !page.adult.as_ref().is_some_and(|a| a.guardian) || page.learners.is_empty() => rsx! {
                p { class: "eel-strong",
                    "First, set up your family: guardians on Blue Eel are adults, and your child's profile is yours. Then you share one learner."
                }
                GuardianPanel { page, error: error(), busy: busy(), on_action: on_adult }
            },
            Some(Ok(page)) => rsx! {
                if let Some(words) = error() {
                    p { role: "alert", class: "eel-failed", "{words}" }
                }
                if page.learners.len() > 1 {
                    label { class: "eel-field",
                        "Which learner?"
                        select {
                            name: "learner",
                            class: "eel-input",
                            onchange: move |e| picked.set(e.value()),
                            for l in page.learners.clone() {
                                option { key: "{l.id}", value: "{l.id}", selected: picked() == l.id, "{l.nickname}" }
                            }
                        }
                    }
                } else if let Some(l) = page.learners.first() {
                    p { class: "eel-plain", "For {l.nickname}." }
                }
                CallThem { label, hint: "Leave it empty to use the name they gave. Blue Eel shows it instead of their email, and you can change it under Sharing." }
                SharingKeeps { items: page.notice_items.clone() }
                label { class: "eel-check",
                    input {
                        r#type: "checkbox",
                        name: "agree",
                        checked: agreed(),
                        onchange: move |e| agreed.set(e.checked()),
                    }
                    "I'm their parent or legal guardian, I've read what sharing keeps, and I approve it."
                }
                div { class: "eel-row eel-gap-12",
                    button {
                        r#type: "button",
                        class: "eel-button eel-button-2",
                        disabled: busy() || !agreed() || picked().is_empty(),
                        onclick: move |_| {
                            let token = token.clone();
                            let action = GrantsAction::AcceptFollow {
                                code: code.clone(),
                                learner: picked(),
                                label: label().trim().to_owned(),
                                notice: page.notice,
                            };
                            spawn(async move {
                                busy.set(true);
                                error.set(None);
                                match grants::send(&token, Some(&action)).await {
                                    Ok(_) => {
                                        let _ = eval(&invitation::forget_js());
                                        state.open_as(Role::Guardian);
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
                        class: "eel-button-quiet eel-button-quiet-2",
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

/// Who the share just accepted is for. The link doesn't say before it is
/// accepted; the Worker's answer lists it among the shares waiting for
/// their signed form, which all wait equally long, so it ends last.
fn accepted_as(page: &GrantsPage) -> Option<Kind> {
    page.held
        .iter()
        .filter(|h| h.waiting_for_form)
        .max_by_key(|h| h.expires_at)
        .map(|h| h.kind)
}

/// The role a share of `kind` opens Blue Eel as, and the page it is on.
const fn place(kind: Kind) -> (Role, Route) {
    match kind {
        Kind::Expert => (Role::Expert, Route::SharedLearners {}),
        Kind::Educator => (Role::Educator, Route::MyStudents {}),
    }
}

/// An expert or educator accepts a guardian's share link.
#[component]
pub fn AcceptShare(token: String, code: String) -> Element {
    let state = use_context::<SessionState>();
    let mut error = use_signal(|| None::<String>);
    let mut busy = use_signal(|| false);
    let mut declined = use_signal(|| false);
    let name = use_signal(String::new);
    if declined() {
        return rsx! { Declined {} };
    }
    let accept = move |_| {
        let token = token.clone();
        let action = GrantsAction::AcceptShare {
            code: code.clone(),
            name: name().trim().to_owned(),
        };
        spawn(async move {
            busy.set(true);
            error.set(None);
            match grants::send(&token, Some(&action)).await {
                Ok(page) => {
                    let _ = eval(&invitation::forget_js());
                    let (role, route) = place(accepted_as(&page).unwrap_or(Kind::Expert));
                    state.open_as(role);
                    navigator().push(route);
                }
                Err(words) => error.set(Some(words)),
            }
            busy.set(false);
        });
    };
    rsx! {
        if let Some(words) = error() {
            p { role: "alert", class: "eel-failed", "{words}" }
        }
        p { class: "eel-note", "Only Blue Eel's experts, and adults who confirmed they teach, can accept." }
        CallYou { name, sees: FAMILY_SEES }
        div { class: "eel-row eel-gap-12",
            button { r#type: "button", class: "eel-button eel-button-2", disabled: busy(), onclick: accept, "Accept" }
            button {
                r#type: "button",
                class: "eel-button-quiet eel-button-quiet-2",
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
