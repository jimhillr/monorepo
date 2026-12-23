//! The class's pictures on a tablet their teacher handed over (sparkhill
//! decision 0002 item 4, decision 0006 item 10;
//! [`Phase::Picking`](crate::learner_session::Phase)). A learner taps
//! their picture, then their own three pictures if the class has picture
//! codes on, and their timed session starts on their program. It is made
//! to be used without reading: big pictures, one step at a time, and a way
//! back from each.
//!
//! The Worker checks the three pictures; this screen never has them.

use crate::components::learner_session::{Picture, SessionState};
use crate::learner_session::{self as session, HandedOver, Learner};
use crate::pages::start_session::{Start, begin, program_of};
use crate::{SettingsSaved, programs};
use dioxus::prelude::*;
use sparkhill_tracing::avatars::AVATARS;

const GRID: &str =
    "display: grid; grid-template-columns: repeat(auto-fill, minmax(112px, 1fr)); gap: 12px;";
const TILE: &str = "display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 6px; min-height: 112px; padding: 10px; background: white; border: 3px solid #178CA4; border-radius: 16px; color: #072A40; font: inherit; font-size: 1.1rem; font-weight: 700; cursor: pointer; overflow-wrap: anywhere;";
const BACK: &str = "align-self: flex-start; background: white; color: #0E7A80; border: 2px solid #0E7A80; padding: 10px 16px; min-height: 44px; border-radius: 8px; font-size: 1rem; cursor: pointer;";
const TITLE: &str = "margin: 0; color: #0B5563; font-size: 1.6rem;";
const DOT: &str = "width: 28px; height: 28px; border-radius: 50%; border: 3px solid #178CA4; box-sizing: border-box;";

/// How many pictures a learner taps after their own.
const CODE: usize = 3;

/// The pictures of `class`, which the teacher with `token` handed the
/// tablet to.
#[component]
pub fn ClassPictures(token: String, class: HandedOver) -> Element {
    let state = use_context::<SessionState>();
    let saves = try_use_context::<SettingsSaved>().map(|s| s.0);
    let nav = navigator();
    let mut who = use_signal(|| None::<Learner>);
    let mut tapped = use_signal(Vec::<String>::new);
    let mut busy = use_signal(|| false);
    let mut wrong = use_signal(|| None::<String>);
    let minutes = class.minutes;
    let start = use_callback(move |chosen: Learner| {
        let token = token.clone();
        spawn(async move {
            busy.set(true);
            wrong.set(None);
            let pictures = tapped();
            let action = session::school_start_action(&chosen.id, minutes, &pictures);
            let started = match programs::send(&token, None).await {
                Ok(page) => {
                    let start = Start::at_school(program_of(&chosen.id, &page.learners).as_ref());
                    begin(token, chosen, &action, start, state, saves).await
                }
                Err(words) => Err(words),
            };
            match started {
                Ok(route) => {
                    nav.push(route);
                }
                Err(words) => {
                    tapped.set(Vec::new());
                    busy.set(false);
                    wrong.set(Some(words));
                }
            }
        });
    });
    let codes = class.codes;
    let mut on_who = move |learner: Learner| {
        wrong.set(None);
        tapped.set(Vec::new());
        if codes {
            who.set(Some(learner));
        } else {
            start.call(learner);
        }
    };
    let picked = who();
    rsx! {
        section {
            class: "class-pictures",
            "aria-label": "{class.name}",
            style: "max-width: 760px; margin: 0 auto; color: #072A40; display: flex; flex-direction: column; gap: 16px;",
            if let Some(learner) = picked {
                h1 { style: "{TITLE} display: flex; align-items: center; gap: 12px;",
                    Picture { name: learner.avatar.clone(), size: 56, decorative: true }
                    "{learner.nickname}, tap your three pictures"
                }
                Tapped { count: tapped.read().len() }
                Problem { words: wrong() }
                div { style: GRID,
                    for picture in AVATARS {
                        button {
                            key: "{picture.name}",
                            r#type: "button",
                            class: "code-picture",
                            style: TILE,
                            aria_label: picture.label,
                            disabled: busy(),
                            onclick: {
                                let learner = learner.clone();
                                move |_| {
                                    if tapped.read().len() < CODE {
                                        tapped.write().push(picture.name.to_owned());
                                    }
                                    if tapped.read().len() == CODE {
                                        start.call(learner.clone());
                                    }
                                }
                            },
                            Picture { name: picture.name, size: 72, decorative: true }
                        }
                    }
                }
                button {
                    r#type: "button",
                    style: BACK,
                    disabled: busy(),
                    onclick: move |_| {
                        who.set(None);
                        tapped.set(Vec::new());
                        wrong.set(None);
                    },
                    "That's not me"
                }
            } else {
                h1 { style: TITLE, "Tap your picture" }
                Problem { words: wrong() }
                div { style: GRID,
                    for learner in class.learners.clone() {
                        button {
                            key: "{learner.id}",
                            r#type: "button",
                            class: "class-picture",
                            style: TILE,
                            disabled: busy(),
                            onclick: {
                                let learner = learner.clone();
                                move |_| on_who(learner.clone())
                            },
                            Picture { name: learner.avatar.clone(), size: 72, decorative: true }
                            "{learner.nickname}"
                        }
                    }
                }
            }
        }
    }
}

/// How many of the three are tapped, as dots: which ones stays between
/// the learner and the tablet.
#[component]
fn Tapped(count: usize) -> Element {
    rsx! {
        div { class: "code-dots", role: "status", style: "display: flex; align-items: center; gap: 10px;",
            for n in 0..CODE {
                span {
                    key: "{n}",
                    aria_hidden: "true",
                    style: if n < count { "{DOT} background: #178CA4;" } else { "{DOT} background: white;" },
                }
            }
            span { "{count} of {CODE}" }
        }
    }
}

/// Why the session didn't start.
#[component]
fn Problem(words: Option<String>) -> Element {
    rsx! {
        if let Some(words) = words {
            p { role: "alert", style: "margin: 0; color: #9B1C1C; font-size: 1.1rem; font-weight: 600;", "{words}" }
        }
    }
}

#[cfg(test)]
mod tests;
