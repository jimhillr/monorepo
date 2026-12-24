//! **Set up your family** (sparkhill decision 0008 item 5): a guardian's
//! first run, one page with four steps that ends in practice.
//!
//! 1. About you: the neutral adult question (decision 0006 item 2).
//! 2. What Blue Eel keeps: the learner notice (decision 0006 item 6), whose
//!    version the answer carries, so steps 1 and 2 are sent together.
//! 3. Your first learner: a nickname and a picture, and, when this device
//!    holds guest practice, **Bring over the practice already on this
//!    device** (`carry_over.rs`), off until the guardian picks when more
//!    than one guest name has practice.
//! 4. Start practicing: the session form with that learner picked.
//!
//! My learners shows it to a newcomer and to a guardian with no learner
//! yet (`my_learners.rs`), and the guardian's home afterwards.

use crate::carry_over;
use crate::components::learner_session::Picture;
use crate::components::my_learners::{AddLearner, NoticeList, start};
use crate::guardian_mode::wire::{GuardianAction, GuardianPage, NoticeItem, Role};
use dioxus::prelude::*;
use std::num::ParseIntError;

/// The step a guardian is on, from what the Worker said.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// About you and what Blue Eel keeps, answered together.
    AboutYou,
    /// Their first learner.
    FirstLearner,
    /// Start practicing.
    Start,
}

impl Step {
    /// Where `page` is: no guardian yet, no learner yet, or ready.
    #[must_use]
    pub fn of(page: &GuardianPage) -> Step {
        if !page.adult.as_ref().is_some_and(|a| a.guardian) {
            Step::AboutYou
        } else if page.learners.is_empty() {
            Step::FirstLearner
        } else {
            Step::Start
        }
    }
}

/// What the third step says once the learner is added: whether guest
/// practice came over, as [`carry_over::copy_js`] counted it.
#[must_use]
pub fn brought_line(brought: Option<usize>) -> Option<&'static str> {
    match brought? {
        0 => Some("There was nothing new to bring over: this learner already had practice here."),
        _ => Some(
            "The practice already on this device is now theirs too. It was copied on this device; nothing was sent.",
        ),
    }
}

/// The four steps for `page`. See [`super::my_learners::GuardianPanel`]
/// for the rest.
#[component]
pub fn SetUpFamily(
    page: GuardianPage,
    guests: Vec<String>,
    brought: Option<usize>,
    busy: bool,
    on_action: EventHandler<GuardianAction>,
    on_bring: EventHandler<Option<String>>,
    on_done: EventHandler<()>,
) -> Element {
    let step = Step::of(&page);
    let educator = page.adult.as_ref().is_some_and(|a| a.educator);
    let first = page.learners.first().cloned();
    rsx! {
        section { class: "set-up-family eel-stack eel-gap-12", "aria-labelledby": "set-up-title",
            h2 { id: "set-up-title", class: "eel-title eel-title-2", "Set up your family" }
            p { class: "eel-note",
                "Four short steps, then your learner practices. A learner is a nickname and a picture you pick, never an account."
            }
            if step == Step::AboutYou {
                AdultQuestion { notice: page.notice, items: page.notice_items.clone(), educator, busy, on_action }
            } else {
                p { class: "set-up-done eel-done", "Step 1 of 4, about you: done." }
                details { class: "eel-card",
                    summary { "Step 2 of 4, what Blue Eel keeps: read" }
                    NoticeList { items: page.notice_items.clone() }
                }
            }
            match (step, first.clone()) {
                (Step::AboutYou, _) => rsx! {
                    h3 { class: "eel-step", "Step 3 of 4: Your first learner" }
                    p { class: "eel-note eel-later", "After the first two steps." }
                },
                (Step::FirstLearner, _) => rsx! {
                    AddLearner { busy, on_action, title: "Step 3 of 4: Your first learner", guests, on_bring }
                },
                (Step::Start, Some(learner)) => rsx! {
                    p { class: "set-up-done eel-done eel-with-picture",
                        Picture { name: learner.avatar.clone(), size: 28 }
                        "Step 3 of 4, your first learner: {learner.nickname} is added."
                    }
                    if let Some(line) = brought_line(brought) {
                        p { role: "status", class: "eel-note", "{line}" }
                    }
                },
                (Step::Start, None) => rsx! {},
            }
            section { class: "eel-card", "aria-labelledby": "set-up-start",
                h3 { id: "set-up-start", class: "eel-step", "Step 4 of 4: Start practicing" }
                if let Some(learner) = first {
                    p { class: "eel-plain",
                        "Pick what {learner.nickname} practices and for how long, then hand them the tablet. Until the time is up only practice is open."
                    }
                    button {
                        r#type: "button",
                        class: "eel-button",
                        onclick: move |_| start(&learner.id),
                        "Start {learner.nickname}'s session"
                    }
                    button {
                        r#type: "button",
                        class: "eel-button-quiet",
                        onclick: move |_| on_done.call(()),
                        "Go to My learners"
                    }
                } else {
                    p { class: "eel-note eel-later", "Once your first learner is added." }
                }
            }
        }
    }
}

/// The year to send from what was `typed`: none for an adult already
/// `confirmed` in another role, who is asked it only once.
///
/// # Errors
///
/// When a newcomer typed something that isn't a year.
pub fn answered(confirmed: bool, typed: &str) -> Result<Option<u16>, ParseIntError> {
    if confirmed {
        return Ok(None);
    }
    typed.trim().parse().map(Some)
}

/// The neutral adult question's one field, for either role. Its words say
/// to check the year, whatever it is, and never hint which one passes.
#[component]
pub fn BirthYear(year: Signal<String>, wrong: bool) -> Element {
    rsx! {
        label { class: "eel-field",
            "What year were you born?"
            input {
                r#type: "text",
                name: "birth-year",
                inputmode: "numeric",
                autocomplete: "off",
                maxlength: 4,
                class: "eel-input",
                value: "{year}",
                oninput: move |e| year.set(e.value()),
            }
        }
        if wrong {
            p { role: "alert", class: "eel-failed", "Type the year as four digits." }
        }
        p { class: "eel-note", "Check it before you continue: you can't change it afterwards. We use it once and never keep it." }
    }
}

/// Steps 1 and 2: the neutral adult question (a year of birth with no
/// hint which answer passes, never kept), then the notice, sent together
/// with the notice's version. An educator already confirmed they are an
/// adult, so they aren't asked the year again.
#[component]
fn AdultQuestion(
    notice: u32,
    items: Vec<NoticeItem>,
    educator: bool,
    busy: bool,
    on_action: EventHandler<GuardianAction>,
) -> Element {
    let year = use_signal(String::new);
    let mut wrong = use_signal(|| false);
    rsx! {
        form {
            class: "eel-stack eel-gap-12",
            onsubmit: move |e: FormEvent| {
                e.prevent_default();
                match answered(educator, &year()) {
                    Ok(birth_year) => {
                        wrong.set(false);
                        on_action.call(GuardianAction::ConfirmAdult { role: Role::Guardian, birth_year, notice });
                    }
                    Err(_) => wrong.set(true),
                }
            },
            div { class: "eel-card",
                h3 { class: "eel-step", "Step 1 of 4: About you" }
                if educator {
                    p { class: "eel-plain", "You already confirmed you are an adult who teaches, so there is nothing to fill in here. To add learners of your own, confirm below that you are their parent or legal guardian too." }
                } else {
                    BirthYear { year, wrong: wrong() }
                }
            }
            div { class: "eel-card", "aria-labelledby": "notice-title",
                h3 { id: "notice-title", class: "eel-step", "Step 2 of 4: What Blue Eel keeps" }
                p { class: "eel-plain", "Before you start, read what we keep. Continuing says you are a learner's parent or legal guardian and agree to it." }
                NoticeList { items }
                p { class: "eel-note", "Notice version {notice}." }
                button { r#type: "submit", class: "eel-button", disabled: busy, "Agree and continue" }
            }
        }
    }
}

/// **Bring over the practice already on this device**: a tick box when
/// one guest name has practice, or a choice of each (none picked) when
/// several do, so a shared tablet never hands one child's practice to
/// another by default.
#[component]
pub fn BringOver(
    guests: Vec<String>,
    from: Option<String>,
    on_pick: EventHandler<Option<String>>,
) -> Element {
    if let [only] = guests.as_slice() {
        let only = only.clone();
        let label = carry_over::label(&only);
        return rsx! {
            label { class: "bring-over eel-check",
                input {
                    r#type: "checkbox",
                    name: "bring-over",
                    checked: from.is_some(),
                    onchange: move |e: FormEvent| on_pick.call(e.checked().then(|| only.clone())),
                }
                span {
                    strong { "Bring over the practice already on this device" }
                    br {}
                    "{label}, copied to this learner on this device. Nothing is sent."
                }
            }
        };
    }
    rsx! {
        fieldset { class: "bring-over eel-group eel-stack eel-gap-6",
            legend { class: "eel-legend", "Bring over the practice already on this device" }
            p { class: "eel-note", "More than one name has practice here. Pick this learner's, if any; it is copied on this device and nothing is sent." }
            for name in guests {
                label { key: "{name}",
                    input {
                        r#type: "radio",
                        name: "bring-over",
                        value: "{name}",
                        checked: from.as_deref() == Some(name.as_str()),
                        onchange: {
                            let name = name.clone();
                            move |_| on_pick.call(Some(name.clone()))
                        },
                    }
                    " {carry_over::label(&name)}"
                }
            }
            label {
                input {
                    r#type: "radio",
                    name: "bring-over",
                    value: "",
                    checked: from.is_none(),
                    onchange: move |_| on_pick.call(None),
                }
                " Don't bring any over"
            }
        }
    }
}
