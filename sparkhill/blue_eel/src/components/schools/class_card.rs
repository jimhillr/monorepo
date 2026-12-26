//! One class at a school: its learners, adding one, the code a guardian
//! claims one with, clearing one from the tablet, and taking one out.

use super::class_practice::ClassPractice;
use super::{Answer, Confirm, Desk, LinkQr};
use crate::components::learner_data::clear_tablet::ClearTablet;
use crate::components::learner_data::date;
use crate::components::learner_session::Picture;
use crate::components::my_learners::PickPicture;
use crate::guardian_mode::{invitation, spaced};
use crate::schools::wire::{
    ClaimCode, Class, ClassLearner, ClassProgress, MAX_CLASS_LEARNERS, SchoolsAction,
};
use dioxus::prelude::*;
use sparkhill_tracing::avatars::AVATARS;

/// `class`, with `code` if one was just made and `progress` if it was just
/// opened. `open` is whether the
/// school's terms are agreed to as they are now, so learners may be added and
/// practice.
#[component]
pub fn ClassCard(
    class: Class,
    open: bool,
    code: Option<ClaimCode>,
    progress: Option<ClassProgress>,
    desk: Desk,
) -> Element {
    // Open for a class's first learner, and left as it is after that, so the
    // teacher adds one after another.
    let first = use_hook(|| class.learners.is_empty());
    let ended = class.ends_at <= desk.now;
    let ends = date(class.ends_at);
    let deletes = date(class.delete_at);
    let when = if ended { "Ended on" } else { "Ends on" };
    rsx! {
        section { class: "school-class eel-stack", "aria-label": "{class.name}",
            h4 { class: "eel-heading eel-heading-2", "{class.name}" }
            p { class: "eel-note", "{when} {ends}. Learners no guardian claimed are deleted on {deletes}." }
            if class.learners.is_empty() {
                p { class: "eel-plain", "No learners yet." }
            } else {
                ul { class: "class-list eel-stack",
                    for learner in class.learners.clone() {
                        LearnerRow {
                            key: "{learner.id}",
                            code: code.clone().filter(|c| c.learner == learner.id),
                            learner,
                            class: class.id.clone(),
                            desk: desk.clone(),
                        }
                    }
                }
            }
            Answer { at: class.id.clone(), said: desk.said.clone() }
            if !class.learners.is_empty() {
                ClassPractice {
                    class: class.clone(),
                    open: open && !ended,
                    progress: progress.filter(|p| p.class == class.id),
                    desk: desk.clone(),
                }
            }
            if !ended && open && class.learners.len() < MAX_CLASS_LEARNERS {
                details { class: "add-learner", open: first,
                    summary { class: "eel-summary", "Add a learner to {class.name}" }
                    AddLearner { class: class.clone(), desk }
                }
            } else if !ended && open {
                p { class: "eel-note", "{class.name} has {MAX_CLASS_LEARNERS} learners, the most there is room for." }
            }
        }
    }
}

/// One learner, with what the teacher may do about them.
#[component]
fn LearnerRow(
    learner: ClassLearner,
    class: String,
    code: Option<ClaimCode>,
    desk: Desk,
) -> Element {
    let on_action = desk.on_action;
    let (claim, remove) = (learner.id.clone(), learner.id.clone());
    let name = learner.nickname.clone();
    let says = if learner.claimed {
        format!(
            "{name}'s guardian claimed them, so they keep {name} and everything Blue Eel has about them. Only the link to this class ends. Their practice stays on this tablet unless you clear it first."
        )
    } else {
        format!(
            "No guardian has claimed {name}, so {name} and everything Blue Eel keeps about them are deleted at once, with their practice on this tablet. Another tablet keeps its copy. This can't be undone."
        )
    };
    rsx! {
        li { class: "class-list-learner eel-stack",
            div { class: "eel-row eel-row-center",
                Picture { name: learner.avatar.clone(), size: 32 }
                strong { "{name}" }
                span { class: "eel-note",
                    if learner.claimed { "Claimed by their guardian" } else { "Not claimed yet" }
                }
            }
            if !learner.pictures.is_empty() {
                div { class: "class-list-code eel-row eel-row-center",
                    span { class: "eel-note", "Taps, in this order:" }
                    for (i, picture) in learner.pictures.iter().enumerate() {
                        Picture { key: "{i}", name: picture.clone(), size: 32 }
                    }
                }
            }
            div { class: "eel-row eel-row-center",
                if !learner.claimed {
                    button {
                        r#type: "button",
                        class: "eel-button-quiet",
                        disabled: desk.busy,
                        onclick: move |_| on_action.call(SchoolsAction::ClaimCode { learner: claim.clone() }),
                        "Make a code for {name}'s family"
                    }
                }
                Confirm {
                    ask: "Take out {name}",
                    says,
                    yes: "Yes, take out {name}",
                    busy: desk.busy,
                    on_yes: move |()| on_action.call(SchoolsAction::RemoveLearner { learner: remove.clone() }),
                }
            }
            ClearTablet { id: learner.id.clone(), nickname: learner.nickname.clone(), busy: desk.busy }
            if let Some(code) = code {
                ClaimCard { code, name: learner.nickname, class, desk }
            }
        }
    }
}

/// The code `name`'s guardian claims them with, just made and shown once:
/// its link, QR code and the code to type on `/join`.
#[component]
fn ClaimCard(code: ClaimCode, name: String, class: String, desk: Desk) -> Element {
    let link = invitation::link(&code.code);
    let copied = link.clone();
    let words = spaced(&code.code);
    let ends = date(code.expires_at);
    rsx! {
        section { class: "claim-code eel-card", "aria-label": "Code for {name}'s family",
            p { class: "eel-strong", "Code for {name}'s family" }
            p { class: "eel-plain",
                "Give it only to {name}'s parent or legal guardian. They open the link, sign in and accept, and then {name} is theirs to keep, see, export or delete."
            }
            LinkQr { link: link.clone() }
            p { class: "eel-plain eel-wrap", code { class: "invitation-link", "{link}" } }
            p { class: "eel-note", "Or they type this code at blue-eel.jimhillr.com/join:" }
            p { class: "eel-code", "{words}" }
            p { class: "eel-note", "It works once, until {ends}. Blue Eel shows it only now, so copy it or write it down." }
            button { r#type: "button", class: "eel-button-quiet",
                onclick: move |_| desk.on_copy.call((class.clone(), copied.clone())),
                "Copy the link"
            }
        }
    }
}

/// Add a learner: a nickname and a picture, nothing else.
#[component]
fn AddLearner(class: Class, desk: Desk) -> Element {
    let mut nickname = use_signal(String::new);
    let picked = use_signal(|| AVATARS[0].name);
    // Empty again once they are added, ready for the next.
    use_effect(use_reactive((&class.learners.len(),), move |_| {
        nickname.set(String::new());
    }));
    rsx! {
        form { "aria-label": "Add a learner to {class.name}", class: "eel-stack",
            onsubmit: move |e: FormEvent| {
                e.prevent_default();
                desk.on_action.call(SchoolsAction::AddLearner {
                    class: class.id.clone(),
                    nickname: nickname().trim().to_owned(),
                    avatar: picked().to_owned(),
                });
            },
            label { class: "eel-field",
                "Nickname"
                input {
                    r#type: "text",
                    name: "school-nickname",
                    autocomplete: "off",
                    maxlength: 24,
                    class: "eel-input",
                    value: "{nickname}",
                    oninput: move |e| nickname.set(e.value()),
                }
            }
            p { class: "eel-note", "A first name or a made-up name. Please don't use a full name." }
            PickPicture { picked }
            button { r#type: "submit", class: "eel-button", disabled: desk.busy || nickname().trim().is_empty(), "Add the learner" }
        }
    }
}
