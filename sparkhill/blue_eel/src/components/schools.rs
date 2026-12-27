//! Your schools, on My class (sparkhill decision 0002 item 6, decision
//! 0006 item 10; rights phase 6), for an educator the admin turned the
//! `school_accounts` flag on for. They add a school after agreeing to the
//! school notice's terms, or join one with another teacher's code; add its
//! classes, each with its school year, and their learners; give a family
//! the list of what is kept and the code that claims their child; hand the
//! tablet to a class and see how it is doing (`class_practice.rs`); invite
//! another teacher; clear a learner from the tablet; delete a school year;
//! and leave or end the school. A learner this deletes leaves the tablet too (`forget.rs`).
//!
//! [`SchoolsPanel`] only renders what it is given, so the tests check it
//! natively; [`MySchools`] asks whether schools are open, loads them and
//! sends what the educator does (`schools.rs`). An answer shows beside
//! what was pressed ([`Said`]), since the page can be long.

mod adding;
mod class_card;
mod class_practice;
mod home_list;
mod school_card;
#[cfg(test)]
mod tests;

use crate::components::learner_data::clear_deleted;
use crate::components::learner_session::{SessionState, now};
use crate::components::my_class::copy_js;
use crate::guardian_mode::invitation;
use crate::learner_session::{HandedOver, Phase};
use crate::schools::wire::{MAX_SCHOOLS, SchoolsAction, SchoolsPage};
use crate::schools::{self, TOP};
use adding::{AddSchool, JoinSchool};
pub use class_practice::letter_words;
use dioxus::document::eval;
use dioxus::prelude::*;
use home_list::HomeList;
use school_card::SchoolCard;

/// The answer to the last thing the educator did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Said {
    /// Where it shows: a school's or class's ID, or [`TOP`].
    pub at: String,
    pub words: String,
    /// Whether it is a refusal.
    pub failed: bool,
}

/// A school year the educator confirmed deleting.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct YearOver {
    /// The school's ID.
    pub school: String,
    pub year: String,
    /// The IDs of its classes the question named.
    pub classes: Vec<String>,
}

/// What every part of the panel needs to act and answer.
#[derive(Debug, Clone, PartialEq)]
pub struct Desk {
    /// The device's clock, in seconds.
    pub now: u64,
    pub busy: bool,
    pub said: Option<Said>,
    pub on_action: EventHandler<SchoolsAction>,
    /// Deletes a school year's classes.
    pub on_delete_year: EventHandler<YearOver>,
    /// Copies the second text, answering at the first's place.
    pub on_copy: EventHandler<(String, String)>,
    pub on_print: EventHandler<()>,
    /// Hands the tablet to a class, for one of its learners to start.
    pub on_hand_over: EventHandler<HandedOver>,
}

/// The call that prints the list that goes home, alone (`page.print` in
/// `device.js`).
#[must_use]
pub fn print_js() -> String {
    crate::device::call("page.print", ("home-list",))
}

/// The IDs of the learners `action` is about to delete, from the schools as
/// they are now: since `page` was read a guardian may have claimed one,
/// whose practice stays, or another teacher added one.
async fn to_delete(token: &str, page: &SchoolsPage, action: &SchoolsAction) -> Vec<String> {
    if !matches!(
        action,
        SchoolsAction::RemoveLearner { .. } | SchoolsAction::EndSchool { .. }
    ) {
        return Vec::new();
    }
    match schools::send(token, None).await {
        Ok(fresh) => schools::deletes(&fresh, action),
        Err(_) => schools::deletes(page, action),
    }
}

/// Deletes `classes` one call each, since D1 takes only so much in one, and
/// shows the schools as they are after each. A class already gone, as when
/// another teacher deleted it, is no failure. Answers how many are left and
/// why it stopped, if it did.
async fn delete_classes(
    token: &str,
    classes: &[String],
    state: Option<SessionState>,
    mut page: Signal<Option<Result<SchoolsPage, String>>>,
) -> (usize, Option<String>) {
    // Fresh, as in `to_delete`.
    let mut now = match schools::send(token, None).await {
        Ok(fresh) => fresh,
        Err(refusal) => return (classes.len(), Some(refusal.words)),
    };
    for (n, class) in classes.iter().enumerate() {
        if !schools::has_class(&now, class) {
            continue;
        }
        let action = SchoolsAction::DeleteClass {
            class: class.clone(),
        };
        let deleted = schools::deletes(&now, &action);
        match schools::send(token, Some(&action)).await {
            Ok(after) => {
                clear_deleted(&deleted, state).await;
                now = after;
                page.set(Some(Ok(now.clone())));
            }
            Err(refusal) => return (classes.len() - n, Some(refusal.words)),
        }
    }
    page.set(Some(Ok(now)));
    (0, None)
}

/// The schools of the educator with `token`; nothing at all while schools
/// aren't open for them. `on_changed` hears each change made.
#[component]
pub fn MySchools(token: String, on_changed: EventHandler<()>) -> Element {
    let mut page = use_signal(|| None::<Result<SchoolsPage, String>>);
    let mut said = use_signal(|| None::<Said>);
    let mut busy = use_signal(|| false);
    let mut clock = use_signal(|| 0_u64);
    let state = try_use_context::<SessionState>();
    let loading = token.clone();
    use_future(move || {
        let token = loading.clone();
        async move {
            if schools::open(&token).await {
                clock.set(now().await);
                page.set(Some(schools::send(&token, None).await.map_err(|r| r.words)));
            }
        }
    });
    let acting = token.clone();
    let on_action = use_callback(move |action: SchoolsAction| {
        let token = acting.clone();
        spawn(async move {
            let Some(Ok(before)) = page.peek().clone() else {
                return;
            };
            busy.set(true);
            said.set(None);
            let deleted = to_delete(&token, &before, &action).await;
            let at = schools::place(&before, &action);
            match schools::send(&token, Some(&action)).await {
                Ok(after) => {
                    clear_deleted(&deleted, state).await;
                    let words = schools::done(&before, &action, &after);
                    page.set(Some(Ok(after)));
                    said.set(Some(Said {
                        at,
                        words,
                        failed: false,
                    }));
                    on_changed.call(());
                }
                Err(refusal) => {
                    if refusal.stale
                        && let Ok(fresh) = schools::send(&token, None).await
                    {
                        page.set(Some(Ok(fresh)));
                    }
                    said.set(Some(Said {
                        at,
                        words: refusal.words,
                        failed: true,
                    }));
                }
            }
            busy.set(false);
        });
    });
    let deleting = token.clone();
    let on_delete_year = use_callback(move |over: YearOver| {
        let token = deleting.clone();
        spawn(async move {
            busy.set(true);
            said.set(None);
            let (left, refused) = delete_classes(&token, &over.classes, state, page).await;
            said.set(Some(Said {
                at: over.school,
                words: schools::year_done(&over.year, left, refused.as_deref()),
                failed: refused.is_some(),
            }));
            on_changed.call(());
            busy.set(false);
        });
    });
    let on_copy = use_callback(move |(at, text): (String, String)| {
        spawn(async move {
            let copied = eval(&copy_js(&text))
                .join::<String>()
                .await
                .is_ok_and(|answer| answer == "yes");
            let words = if copied {
                "Copied."
            } else {
                "Blue Eel couldn't copy it here. Select the words and copy them yourself."
            };
            said.set(Some(Said {
                at,
                words: words.to_owned(),
                failed: !copied,
            }));
        });
    });
    let on_print = use_callback(move |()| {
        eval(&print_js());
    });
    let handing = token.clone();
    let on_hand_over = use_callback(move |class: HandedOver| {
        if let Some(mut state) = state {
            state.problem.set(None);
            state.phase.set(Phase::Picking {
                token: handing.clone(),
                class,
            });
        }
    });
    let loaded = page.read().clone();
    rsx! {
        match loaded {
            None => rsx! {},
            Some(Err(words)) => rsx! { p { role: "alert", class: "eel-failed", "{words}" } },
            Some(Ok(page)) => rsx! {
                SchoolsPanel {
                    page,
                    desk: Desk { now: clock(), busy: busy(), said: said(), on_action, on_delete_year, on_copy, on_print, on_hand_over },
                }
            },
        }
    }
}

/// The schools on `page`, then adding or joining one, then the list that
/// goes home.
#[component]
pub fn SchoolsPanel(page: SchoolsPage, desk: Desk) -> Element {
    let first_run = page.schools.is_empty();
    rsx! {
        section { class: "class-schools eel-stack eel-gap-12", "aria-labelledby": "schools-title",
            h2 { id: "schools-title", class: "eel-title eel-title-3", "Your schools" }
            p { class: "eel-note",
                "With your school's consent, you can add your class's learners yourself: a nickname and a picture each, and nothing else. A family can claim their child with a code from you."
            }
            Answer { at: TOP, said: desk.said.clone() }
            for school in page.schools.clone() {
                SchoolCard { key: "{school.id}", school, page: page.clone(), desk: desk.clone() }
            }
            if page.schools.len() < MAX_SCHOOLS {
                details { class: "add-school eel-card", open: first_run,
                    summary { class: "eel-summary", "Add a school" }
                    AddSchool { page: page.clone(), desk: desk.clone() }
                }
                details { class: "join-school eel-card",
                    summary { class: "eel-summary", "Join a school with another teacher's code" }
                    JoinSchool { page: page.clone(), desk: desk.clone() }
                }
            } else {
                p { class: "eel-note", "You act for {MAX_SCHOOLS} schools, the most there is room for. Leave or end one to add another." }
            }
            if !first_run {
                HomeList { home: page.home.clone(), desk }
            }
        }
    }
}

/// What the page answers at `at`, if the last answer belongs there. The
/// `status` is always on the page, so a screen reader hears it change.
#[component]
fn Answer(at: String, said: Option<Said>) -> Element {
    let here = said.filter(|s| s.at == at && !s.words.is_empty());
    let (told, failed): (Option<String>, Option<String>) = match here {
        Some(s) if s.failed => (None, Some(s.words)),
        Some(s) => (Some(s.words), None),
        None => (None, None),
    };
    rsx! {
        div { role: "status",
            if let Some(words) = told {
                p { class: "schools-said eel-done", "{words}" }
            }
        }
        if let Some(words) = failed {
            p { role: "alert", class: "eel-failed", "{words}" }
        }
    }
}

/// A step that can't be undone: `ask`, which names who or what it is
/// about, opens it, `says` tells what goes,
/// and only `yes` does it.
#[component]
fn Confirm(
    ask: String,
    says: String,
    yes: String,
    busy: bool,
    on_yes: EventHandler<()>,
) -> Element {
    let mut open = use_signal(|| false);
    rsx! {
        button {
            r#type: "button",
            class: "eel-button-quiet",
            aria_expanded: "{open}",
            onclick: move |_| open.toggle(),
            "{ask}"
        }
        if open() {
            div { class: "schools-confirm eel-stack", role: "group", aria_label: "{ask}",
                p { class: "eel-plain", "{says}" }
                div { class: "eel-row eel-row-center",
                    button {
                        r#type: "button",
                        class: "eel-button-end",
                        disabled: busy,
                        onclick: move |_| {
                            open.set(false);
                            on_yes.call(());
                        },
                        "{yes}"
                    }
                    button {
                        r#type: "button",
                        class: "eel-button-quiet",
                        onclick: move |_| open.set(false),
                        "Cancel"
                    }
                }
            }
        }
    }
}

/// The QR code of the invitation link `link`.
#[component]
fn LinkQr(link: String) -> Element {
    let Some((size, path)) = invitation::qr_path(&link) else {
        return rsx! {};
    };
    rsx! {
        svg {
            class: "invitation-qr eel-qr",
            role: "img",
            "aria-label": "QR code of the link",
            "viewBox": "0 0 {size} {size}",
            "shape-rendering": "crispEdges",
            rect { width: "{size}", height: "{size}", fill: "#ffffff" }
            path { d: "{path}", fill: "#000000" }
        }
    }
}
