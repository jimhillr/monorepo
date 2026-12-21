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
use crate::components::my_learners::{
    AddLearner, BUTTON, CARD, FAILED, FIELD, INPUT, NOTE, NoticeList, QUIET_BUTTON, start,
};
use crate::guardian_mode::wire::{GuardianAction, GuardianPage, NoticeItem, Role};
use dioxus::prelude::*;

const STEP: &str = "margin: 0; font-size: 1.05rem; color: #072A40;";
const DONE: &str = "margin: 0; color: #0E7A80; font-weight: 600;";
const LATER: &str = "margin: 0; font-size: 0.9rem; color: #3D5A6C; font-style: italic;";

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
        section { class: "set-up-family", "aria-labelledby": "set-up-title",
            style: "display: flex; flex-direction: column; gap: 12px;",
            h2 { id: "set-up-title", style: "margin: 0; color: #178CA4; font-size: 1.25rem;", "Set up your family" }
            p { style: NOTE,
                "Four short steps, then your learner practices. A learner is a nickname and a picture you pick, never an account."
            }
            if step == Step::AboutYou {
                AdultQuestion { notice: page.notice, items: page.notice_items.clone(), educator, busy, on_action }
            } else {
                p { class: "set-up-done", style: DONE, "Step 1 of 4, about you: done." }
                details { style: CARD,
                    summary { "Step 2 of 4, what Blue Eel keeps: read" }
                    NoticeList { items: page.notice_items.clone() }
                }
            }
            match (step, first.clone()) {
                (Step::AboutYou, _) => rsx! {
                    h3 { style: STEP, "Step 3 of 4: Your first learner" }
                    p { style: LATER, "After the first two steps." }
                },
                (Step::FirstLearner, _) => rsx! {
                    AddLearner { busy, on_action, title: "Step 3 of 4: Your first learner", guests, on_bring }
                },
                (Step::Start, Some(learner)) => rsx! {
                    p { class: "set-up-done", style: "{DONE} display: flex; align-items: center; gap: 8px;",
                        Picture { name: learner.avatar.clone(), size: 28 }
                        "Step 3 of 4, your first learner: {learner.nickname} is added."
                    }
                    if let Some(line) = brought_line(brought) {
                        p { role: "status", style: NOTE, "{line}" }
                    }
                },
                (Step::Start, None) => rsx! {},
            }
            section { style: CARD, "aria-labelledby": "set-up-start",
                h3 { id: "set-up-start", style: STEP, "Step 4 of 4: Start practicing" }
                if let Some(learner) = first {
                    p { style: "margin: 0;",
                        "Pick what {learner.nickname} practices and for how long, then hand them the tablet. Until the time is up only practice is open."
                    }
                    button {
                        r#type: "button",
                        style: BUTTON,
                        onclick: move |_| start(&learner.id),
                        "Start {learner.nickname}'s session"
                    }
                    button {
                        r#type: "button",
                        style: QUIET_BUTTON,
                        onclick: move |_| on_done.call(()),
                        "Go to My learners"
                    }
                } else {
                    p { style: LATER, "Once your first learner is added." }
                }
            }
        }
    }
}

/// Steps 1 and 2: the neutral adult question (a year of birth with no
/// hint which answer passes, never kept), then the notice, sent together
/// with the notice's version.
#[component]
fn AdultQuestion(
    notice: u32,
    items: Vec<NoticeItem>,
    educator: bool,
    busy: bool,
    on_action: EventHandler<GuardianAction>,
) -> Element {
    let mut year = use_signal(String::new);
    let mut wrong = use_signal(|| false);
    rsx! {
        form {
            style: "display: flex; flex-direction: column; gap: 12px;",
            onsubmit: move |e: FormEvent| {
                e.prevent_default();
                match year().trim().parse::<u16>() {
                    Ok(birth_year) => {
                        wrong.set(false);
                        on_action.call(GuardianAction::ConfirmAdult { role: Role::Guardian, birth_year, notice });
                    }
                    Err(_) => wrong.set(true),
                }
            },
            div { style: CARD,
                h3 { style: STEP, "Step 1 of 4: About you" }
                if educator {
                    p { style: "margin: 0;", "You confirmed you are an educator. To add learners of your own, confirm you are their parent or legal guardian too." }
                }
                label { style: FIELD,
                    "What year were you born?"
                    input {
                        r#type: "text",
                        name: "birth-year",
                        inputmode: "numeric",
                        autocomplete: "off",
                        maxlength: 4,
                        style: INPUT,
                        value: "{year}",
                        oninput: move |e| year.set(e.value()),
                    }
                }
                if wrong() {
                    p { role: "alert", style: FAILED, "Type the year as four digits." }
                }
                p { style: NOTE, "We use it once and never keep it." }
            }
            div { style: CARD, "aria-labelledby": "notice-title",
                h3 { id: "notice-title", style: STEP, "Step 2 of 4: What Blue Eel keeps" }
                p { style: "margin: 0;", "Before you start, read what we keep. Continuing says you are a learner's parent or legal guardian and agree to it." }
                NoticeList { items }
                p { style: NOTE, "Notice version {notice}." }
                button { r#type: "submit", style: BUTTON, disabled: busy, "Agree and continue" }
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
            label { class: "bring-over", style: "display: flex; gap: 8px; align-items: flex-start;",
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
        fieldset { class: "bring-over", style: "border: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: 6px;",
            legend { style: "font-weight: 600; margin-bottom: 6px;", "Bring over the practice already on this device" }
            p { style: NOTE, "More than one name has practice here. Pick this learner's, if any; it is copied on this device and nothing is sent." }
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
