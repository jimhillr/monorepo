//! A class's practice on My class (sparkhill decision 0006 item 10): the
//! teacher hands this tablet to the class (`components/class_pictures.rs`),
//! turns its picture codes on or off, and sees how each learner is doing
//! in its sessions, never a drawing.

use super::{COLUMN, Desk, ROW, SUMMARY};
use crate::components::learner_data::date;
use crate::components::my_learners::{BUTTON, CARD, NOTE, QUIET_BUTTON};
use crate::experts::learners::wire::LetterProgress;
use crate::learner_session::{HandedOver, Learner};
use crate::pages::start_session::default_length;
use crate::schools::wire::{Class, ClassProgress, SESSION_LENGTHS, SchoolsAction};
use dioxus::prelude::*;

const CHOICE: &str = "display: flex; align-items: center; gap: 6px; padding: 8px 12px; min-height: 44px; box-sizing: border-box; border: 2px solid #178CA4; border-radius: 8px; background: white;";

/// How a learner did on one letter or word, in plain words.
#[must_use]
pub fn letter_words(letter: &LetterProgress) -> String {
    let tries = if letter.tries == 1 { "try" } else { "tries" };
    format!(
        "{}: {} of {} {tries} passed, last on {}",
        letter.expression,
        letter.passes,
        letter.tries,
        date(letter.last_at)
    )
}

/// Practicing in `class` and how it is doing. `open` is whether its
/// learners may start sessions: the class hasn't ended and the school's
/// terms are agreed to as they are now.
#[component]
pub fn ClassPractice(
    class: Class,
    open: bool,
    progress: Option<ClassProgress>,
    desk: Desk,
) -> Element {
    let on_action = desk.on_action;
    let id = class.id.clone();
    rsx! {
        if open {
            details { class: "class-practice",
                summary { style: SUMMARY, "Practice in {class.name}" }
                HandOver { class: class.clone(), desk: desk.clone() }
            }
        }
        div { style: ROW,
            button {
                r#type: "button",
                style: QUIET_BUTTON,
                disabled: desk.busy,
                onclick: move |_| on_action.call(SchoolsAction::ClassProgress { class: id.clone() }),
                "See how {class.name} is doing"
            }
        }
        if let Some(progress) = progress {
            Progress { class, progress }
        }
    }
}

/// Whether the class's learners tap three pictures too.
fn codes_on(class: &Class) -> bool {
    class.learners.iter().any(|l| !l.pictures.is_empty())
}

/// How long, then the class's pictures; and the picture codes.
#[component]
fn HandOver(class: Class, desk: Desk) -> Element {
    let mut minutes = use_signal(|| default_length(&SESSION_LENGTHS));
    let codes = codes_on(&class);
    let (id, name) = (class.id.clone(), class.name.clone());
    let on_action = desk.on_action;
    rsx! {
        form { "aria-label": "Practice in {name}", style: COLUMN,
            onsubmit: move |e: FormEvent| {
                e.prevent_default();
                desk.on_hand_over.call(HandedOver {
                    name: class.name.clone(),
                    learners: class
                        .learners
                        .iter()
                        .map(|l| Learner {
                            id: l.id.clone(),
                            nickname: l.nickname.clone(),
                            avatar: l.avatar.clone(),
                        })
                        .collect(),
                    minutes: minutes(),
                    codes,
                });
            },
            p { style: "margin: 0;",
                "This tablet shows the class's pictures and nothing of yours. A learner taps theirs and practices their program, or the letters if they have none. When the time is up, Blue Eel signs you out."
            }
            fieldset { style: "{ROW} border: none; margin: 0; padding: 0;",
                legend { style: "font-weight: 600; margin-bottom: 8px; padding: 0;", "How long?" }
                for m in SESSION_LENGTHS {
                    label { key: "{m}", style: CHOICE,
                        input {
                            r#type: "radio",
                            name: "minutes-{id}",
                            value: "{m}",
                            aria_label: "{m} minutes",
                            checked: minutes() == m,
                            onchange: move |_| minutes.set(m),
                        }
                        "{m} minutes"
                    }
                }
            }
            button { r#type: "submit", style: BUTTON, disabled: desk.busy, "Show {name}'s pictures" }
        }
        div { class: "picture-codes", style: "{COLUMN} margin-top: 12px;",
            p { style: NOTE,
                if codes {
                    "Picture codes are on: each learner taps their own picture, then the three beside their name above. It keeps classmates from starting as each other; it isn't a secret from anyone who watches."
                } else {
                    "Picture codes are off: a learner taps only their own picture. Turn them on and each learner also taps three pictures of their own."
                }
            }
            button {
                r#type: "button",
                style: "{QUIET_BUTTON} align-self: flex-start;",
                disabled: desk.busy,
                onclick: {
                    let id = id.clone();
                    move |_| on_action.call(SchoolsAction::PictureCodes { class: id.clone(), on: !codes })
                },
                if codes { "Turn off picture codes for {name}" } else { "Turn on picture codes for {name}" }
            }
        }
    }
}

/// How each learner of `class` did, those who haven't practiced too.
#[component]
fn Progress(class: Class, progress: ClassProgress) -> Element {
    rsx! {
        section { class: "class-progress", style: CARD, "aria-label": "How {class.name} is doing",
            p { style: NOTE,
                "From practice at school only, newest first. Blue Eel keeps no drawings. A learner's guardian who claimed them sees that a teacher looked."
            }
            for learner in class.learners.clone() {
                div { key: "{learner.id}", class: "class-progress-learner", style: COLUMN,
                    strong { "{learner.nickname}" }
                    if let Some(found) = progress.learners.iter().find(|p| p.learner == learner.id) {
                        ul { style: "margin: 0; padding-left: 20px;",
                            for letter in found.letters.iter() {
                                li { key: "{letter.expression}", "{letter_words(letter)}" }
                            }
                        }
                    } else {
                        p { style: "margin: 0;", "Hasn't practiced at school yet." }
                    }
                }
            }
        }
    }
}
