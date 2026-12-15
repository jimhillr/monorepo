//! My learners, in guardian mode (`guardian_mode.rs`, sparkhill decision
//! 0006 item 13): the notice and the neutral adult question for a
//! newcomer, then the guardian's learners, adding one, and inviting or
//! joining as a second guardian. [`GuardianPanel`] only renders what it is
//! given, so the SSR tests check it natively; [`MyLearners`] loads it and
//! sends what the guardian does.

use crate::guardian_mode::wire::{
    Adult, Code, GUARDIAN_PATH, GuardianAction, GuardianPage, LearnerProfile, MAX_GUARDIANS,
    MAX_LEARNERS, NoticeItem, Role,
};
use crate::guardian_mode::{self, Loaded};
use crate::learner_session::{Answer, call_path_js};
use dioxus::document::eval;
use dioxus::prelude::*;
use sparkhill_tracing::avatars::{AVATARS, avatar};

const CARD: &str = "background: white; border: 2px solid #178CA4; border-radius: 12px; padding: 12px 14px; display: flex; flex-direction: column; gap: 8px;";
const BUTTON: &str = "background-color: #0E7A80; color: white; border: none; padding: 10px 14px; border-radius: 8px; font-size: 1rem; cursor: pointer; align-self: flex-start;";
const QUIET_BUTTON: &str = "background: white; color: #0E7A80; border: 2px solid #0E7A80; padding: 8px 12px; border-radius: 8px; font-size: 0.95rem; cursor: pointer; align-self: flex-start;";
const FIELD: &str = "display: flex; flex-direction: column; gap: 4px; font-weight: 600;";
const INPUT: &str = "font-size: 1rem; padding: 8px; border: 2px solid #178CA4; border-radius: 8px;";
const NOTE: &str = "margin: 0; font-size: 0.9rem; color: #3D5A6C;";
const FAILED: &str = "margin: 0; color: #9B1C1C;";

/// `GET` (no `action`) or `POST` one to the Worker with `token`.
async fn send(token: &str, action: Option<&GuardianAction>) -> Result<GuardianPage, String> {
    let body = action.and_then(|a| serde_json::to_string(a).ok());
    let answer = Answer::parse(
        &eval(&call_path_js(GUARDIAN_PATH, token, body.as_deref()))
            .join::<String>()
            .await
            .unwrap_or_default(),
    );
    guardian_mode::read(answer.status, &answer.body)
}

/// My learners for the guardian with `token`: loads the page once, then
/// sends each action and shows the Worker's answer.
#[component]
pub fn MyLearners(token: String) -> Element {
    let mut page = use_signal(|| None::<Result<GuardianPage, String>>);
    let mut error = use_signal(|| None::<String>);
    let mut busy = use_signal(|| false);
    let loading = token.clone();
    use_future(move || {
        let token = loading.clone();
        async move { page.set(Some(send(&token, None).await)) }
    });
    let on_action = EventHandler::new(move |action: GuardianAction| {
        let token = token.clone();
        spawn(async move {
            busy.set(true);
            error.set(None);
            match send(&token, Some(&action)).await {
                Ok(next) => page.set(Some(Ok(next))),
                Err(words) => error.set(Some(words)),
            }
            busy.set(false);
        });
    });
    let loaded: Loaded = page.read().clone();
    rsx! {
        match loaded {
            Some(Ok(page)) => rsx! { GuardianPanel { page, error: error(), busy: busy(), on_action } },
            Some(Err(words)) => rsx! { p { role: "alert", style: FAILED, "{words}" } },
            None => rsx! { p { role: "status", style: NOTE, "Loading your learners…" } },
        }
    }
}

/// Everything on My learners for `page`. `error` is the last action's
/// refusal, and `busy` whether one is on its way.
#[component]
pub fn GuardianPanel(
    page: GuardianPage,
    error: Option<String>,
    busy: bool,
    on_action: EventHandler<GuardianAction>,
) -> Element {
    let guardian = page.adult.as_ref().is_some_and(|a| a.guardian);
    rsx! {
        section {
            class: "my-learners",
            "aria-labelledby": "my-learners-title",
            style: "display: flex; flex-direction: column; gap: 12px;",
            h3 { id: "my-learners-title", style: "margin: 0; color: #0E7A80;", "My learners" }
            p { style: NOTE,
                "If you are a learner's parent or legal guardian, add them here. A learner is a nickname and a picture you pick, never an account."
            }
            if !page.open {
                p { role: "status", style: CARD,
                    "Guardian accounts aren't open where you are yet. Nothing you could add is kept until they are."
                }
            }
            if let Some(words) = error {
                p { role: "alert", style: FAILED, "{words}" }
            }
            if let Some(code) = page.code.clone() {
                CodeCard { code }
            }
            if !guardian {
                AdultQuestion {
                    notice: page.notice,
                    items: page.notice_items.clone(),
                    adult: page.adult.clone(),
                    busy,
                    on_action,
                }
            } else {
                for learner in page.learners.clone() {
                    LearnerCard { key: "{learner.id}", learner, busy, on_action }
                }
                if page.learners.len() < MAX_LEARNERS {
                    AddLearner { busy, on_action }
                }
                JoinAsGuardian { busy, on_action }
                details { style: CARD,
                    summary { "What Blue Eel keeps" }
                    NoticeList { items: page.notice_items.clone() }
                }
            }
        }
    }
}

/// The learner notice: what guardians' own records keep, then what is
/// kept only while a learner shares.
#[component]
pub fn NoticeList(items: Vec<NoticeItem>) -> Element {
    let now: Vec<String> = items
        .iter()
        .filter(|i| i.level < 2)
        .map(|i| i.says.clone())
        .collect();
    let sharing: Vec<String> = items
        .iter()
        .filter(|i| i.level >= 2)
        .map(|i| i.says.clone())
        .collect();
    rsx! {
        h4 { style: "margin: 0;", "What we keep when you add a learner" }
        ul { style: "margin: 0;",
            for (i, says) in now.into_iter().enumerate() { li { key: "{i}", "{says}" } }
        }
        if !sharing.is_empty() {
            h4 { style: "margin: 0;", "Only if you later share a learner's practice" }
            ul { style: "margin: 0;",
                for (i, says) in sharing.into_iter().enumerate() { li { key: "{i}", "{says}" } }
            }
        }
    }
}

/// The notice, then the neutral adult question (decision 0006 item 2): a
/// year of birth with no hint which answer passes, never kept.
#[component]
fn AdultQuestion(
    notice: u32,
    items: Vec<NoticeItem>,
    adult: Option<Adult>,
    busy: bool,
    on_action: EventHandler<GuardianAction>,
) -> Element {
    let mut year = use_signal(String::new);
    let mut role = use_signal(|| Role::Guardian);
    let mut wrong = use_signal(|| false);
    let educator = adult.is_some_and(|a| a.educator);
    rsx! {
        section { style: CARD, "aria-labelledby": "notice-title",
            h4 { id: "notice-title", style: "margin: 0;", "Before you start" }
            if educator {
                p { style: "margin: 0;", "You confirmed you are an educator. To add learners of your own, confirm you are their parent or legal guardian too." }
            }
            NoticeList { items }
            p { style: NOTE, "Notice version {notice}." }
        }
        form {
            style: CARD,
            onsubmit: move |e: FormEvent| {
                e.prevent_default();
                match year().trim().parse::<u16>() {
                    Ok(birth_year) => {
                        wrong.set(false);
                        on_action.call(GuardianAction::ConfirmAdult { role: role(), birth_year, notice });
                    }
                    Err(_) => wrong.set(true),
                }
            },
            fieldset { style: "border: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: 6px;",
                legend { style: "font-weight: 600;", "Which are you here as?" }
                label {
                    input {
                        r#type: "radio",
                        name: "role",
                        value: "guardian",
                        checked: role() == Role::Guardian,
                        onchange: move |_| role.set(Role::Guardian),
                    }
                    " A learner's parent or legal guardian"
                }
                if !educator {
                    label {
                        input {
                            r#type: "radio",
                            name: "role",
                            value: "educator",
                            checked: role() == Role::Educator,
                            onchange: move |_| role.set(Role::Educator),
                        }
                        " An educator"
                    }
                }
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
            button { r#type: "submit", style: BUTTON, disabled: busy, "Continue" }
        }
    }
}

/// One learner: their picture and nickname, and inviting a second
/// guardian.
#[component]
fn LearnerCard(
    learner: LearnerProfile,
    busy: bool,
    on_action: EventHandler<GuardianAction>,
) -> Element {
    let picture = avatar(&learner.avatar);
    let emoji = picture.map_or("", |a| a.emoji);
    let label = picture.map_or("", |a| a.label);
    let others = if learner.guardians > 1 {
        "You and one other guardian look after them."
    } else {
        "You look after them."
    };
    let invite_id = learner.id.clone();
    rsx! {
        article { style: CARD,
            h4 { style: "margin: 0; font-size: 1.1rem;",
                span { role: "img", "aria-label": "{label}", style: "font-size: 1.6rem;", "{emoji}" }
                " {learner.nickname}"
            }
            p { style: NOTE, "{others}" }
            if usize::from(learner.guardians) < MAX_GUARDIANS {
                button {
                    r#type: "button",
                    style: QUIET_BUTTON,
                    disabled: busy,
                    onclick: move |_| on_action.call(GuardianAction::InviteGuardian { learner: invite_id.clone() }),
                    "Invite another guardian"
                }
            }
        }
    }
}

/// Add a learner: a nickname and one of Blue Eel's pictures.
#[component]
fn AddLearner(busy: bool, on_action: EventHandler<GuardianAction>) -> Element {
    let mut nickname = use_signal(String::new);
    let mut picked = use_signal(|| AVATARS[0].name);
    rsx! {
        form {
            style: CARD,
            onsubmit: move |e: FormEvent| {
                e.prevent_default();
                on_action.call(GuardianAction::AddLearner { nickname: nickname().trim().to_owned(), avatar: picked().to_owned() });
                nickname.set(String::new());
            },
            h4 { style: "margin: 0;", "Add a learner" }
            label { style: FIELD,
                "Nickname"
                input {
                    r#type: "text",
                    name: "nickname",
                    autocomplete: "off",
                    maxlength: 24,
                    style: INPUT,
                    value: "{nickname}",
                    oninput: move |e| nickname.set(e.value()),
                }
            }
            p { style: NOTE, "A first name or a made-up name. Please don't use a full name." }
            fieldset { style: "border: none; margin: 0; padding: 0; display: flex; flex-wrap: wrap; gap: 8px;",
                legend { style: "font-weight: 600; margin-bottom: 6px;", "Their picture, to tap on the tablet" }
                for a in AVATARS {
                    label { key: "{a.name}", style: "display: flex; align-items: center; gap: 4px; padding: 6px 10px; border: 2px solid #178CA4; border-radius: 8px;",
                        input {
                            r#type: "radio",
                            name: "avatar",
                            value: "{a.name}",
                            checked: picked() == a.name,
                            onchange: move |_| picked.set(a.name),
                        }
                        span { "aria-hidden": "true", style: "font-size: 1.4rem;", "{a.emoji}" }
                        " {a.label}"
                    }
                }
            }
            button { r#type: "submit", style: BUTTON, disabled: busy || nickname().trim().is_empty(), "Add learner" }
        }
    }
}

/// Join a learner as their second guardian, with the code the first one
/// made.
#[component]
fn JoinAsGuardian(busy: bool, on_action: EventHandler<GuardianAction>) -> Element {
    let mut code = use_signal(String::new);
    rsx! {
        form {
            style: CARD,
            onsubmit: move |e: FormEvent| {
                e.prevent_default();
                on_action.call(GuardianAction::AcceptInvite { code: code().trim().to_owned() });
                code.set(String::new());
            },
            h4 { style: "margin: 0;", "Join as a second guardian" }
            label { style: FIELD,
                "The invite code another guardian gave you"
                input {
                    r#type: "text",
                    name: "invite-code",
                    autocomplete: "off",
                    maxlength: 14,
                    style: INPUT,
                    value: "{code}",
                    oninput: move |e| code.set(e.value()),
                }
            }
            button { r#type: "submit", style: BUTTON, disabled: busy || guardian_mode::typed(&code()).is_none(), "Join" }
        }
    }
}

/// An invite code just made, shown once, as text to pass on.
#[component]
fn CodeCard(code: Code) -> Element {
    let spaced = guardian_mode::spaced(&code.code);
    rsx! {
        section { style: CARD, "aria-label": "Invite code",
            h4 { style: "margin: 0;", "Invite code" }
            p { style: "margin: 0; font-size: 1.4rem; font-weight: 700; letter-spacing: 0.1em;", "{spaced}" }
            p { style: "margin: 0;", "Give this code to the other guardian. They sign in to Blue Eel with their own jimhillr account, open My learners and type it under Join as a second guardian. It works once, for 14 days." }
        }
    }
}
