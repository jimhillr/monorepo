//! The Guardian page: loads what the Worker keeps for the signed-in adult
//! and sends what they do. [`GuardianPanel`] only renders what it is
//! given, so the SSR tests check it natively.

use dioxus::prelude::*;
use sparkhill_tracing::avatars::{AVATARS, avatar};
use sparkhill_tracing::pair_link;

use super::wire::{
    Adult, Code, GUARDIAN_PATH, GuardianAction, GuardianPage, LearnerProfile, MAX_GUARDIANS,
    MAX_LEARNERS, NoticeItem, Role,
};
use crate::feedback::date;
use crate::learners::client;
use crate::setup::{BLUE_EEL, qr_path};

/// What the Worker answered, once it has.
pub type Loaded = Option<Result<GuardianPage, String>>;

/// Asks the Worker for the Guardian page once, with the adult's `token`.
/// While `GUARDIAN_SIGN_UP` is off it answers 503, and the page stays
/// hidden ([`open`]).
pub fn use_guardian(token: String) -> Signal<Loaded> {
    let mut page = use_signal(|| None);
    use_future(move || {
        let token = token.clone();
        async move {
            let url = crate::api_url(GUARDIAN_PATH);
            page.set(Some(client::call::<GuardianPage>(&url, &token, None).await));
        }
    });
    page
}

/// Whether the Worker answered with a Guardian page: sign-up is switched
/// on. Anything else (off, an error, not loaded yet) shows nothing.
#[must_use]
pub fn open(loaded: &Loaded) -> bool {
    matches!(loaded, Some(Ok(_)))
}

/// The page, for the adult with `token`, from what [`use_guardian`] loaded.
#[component]
pub fn GuardianView(token: String, page: Signal<Loaded>) -> Element {
    let mut error = use_signal(|| None::<String>);
    let mut busy = use_signal(|| false);
    let on_action = EventHandler::new(move |action: GuardianAction| {
        let token = token.clone();
        let mut page = page;
        spawn(async move {
            busy.set(true);
            error.set(None);
            let body = serde_json::to_string(&action).ok();
            let url = crate::api_url(GUARDIAN_PATH);
            match client::call::<GuardianPage>(&url, &token, body).await {
                Ok(next) => page.set(Some(Ok(next))),
                Err(words) => error.set(Some(words)),
            }
            busy.set(false);
        });
    });
    let loaded = page.read().clone();
    rsx! {
        match loaded {
            Some(Ok(page)) => rsx! { GuardianPanel { page, error: error(), busy: busy(), on_action } },
            Some(Err(words)) => rsx! { p { class: "learners-failed", role: "alert", "{words}" } },
            None => rsx! { p { class: "learners-quiet", role: "status", "Loading your learners…" } },
        }
    }
}

/// Everything on the page for `page`. `error` is the last action's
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
        section { class: "guardian", "aria-labelledby": "guardian-title",
            h1 { id: "guardian-title", "My learners" }
            p { class: "manage-lead",
                "If you are a learner's parent or legal guardian, add them here and pair the tablets they practice on. A learner is a nickname and a picture you pick, never an account."
            }
            if !page.open {
                p { class: "manage-card guardian-closed", role: "status",
                    "Guardian accounts aren't open where you are yet. Nothing you could add is kept until they are."
                }
            }
            if let Some(words) = error {
                p { class: "learners-failed", role: "alert", "{words}" }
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
                details { class: "manage-card guardian-notice",
                    summary { "What Blue Eel keeps" }
                    NoticeList { items: page.notice_items.clone() }
                }
            }
        }
    }
}

/// The learner notice, item by item: what guardians' own records keep,
/// then what is kept only while a learner shares.
#[component]
fn NoticeList(items: Vec<NoticeItem>) -> Element {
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
        h3 { "What we keep when you add a learner" }
        ul { class: "guardian-notice-items",
            for (i, says) in now.into_iter().enumerate() { li { key: "{i}", "{says}" } }
        }
        if !sharing.is_empty() {
            h3 { "Only if you later share a learner's practice" }
            ul { class: "guardian-notice-items",
                for (i, says) in sharing.into_iter().enumerate() { li { key: "{i}", "{says}" } }
            }
        }
    }
}

/// The notice, then the neutral adult question (decision 0006 item 2):
/// a year of birth with no hint which answer passes, never kept.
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
        section { class: "manage-card guardian-notice", "aria-labelledby": "notice-title",
            h2 { id: "notice-title", "Before you start" }
            if educator {
                p { "You confirmed you are an educator. To add learners of your own, confirm you are their parent or legal guardian too." }
            }
            NoticeList { items }
            p { class: "manage-note", "Notice version {notice}." }
        }
        form {
            class: "manage-card guardian-question",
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
            fieldset {
                legend { "Which are you here as?" }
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
            label { class: "guardian-field",
                "What year were you born?"
                input {
                    r#type: "text",
                    name: "birth-year",
                    inputmode: "numeric",
                    autocomplete: "off",
                    maxlength: 4,
                    value: "{year}",
                    oninput: move |e| year.set(e.value()),
                }
            }
            if wrong() {
                p { class: "learners-failed", role: "alert", "Type the year as four digits." }
            }
            p { class: "manage-note", "We use it once and never keep it." }
            button { class: "manage-button", r#type: "submit", disabled: busy, "Continue" }
        }
    }
}

/// One learner: their picture and nickname, their devices, and what a
/// guardian can do for them.
#[component]
fn LearnerCard(
    learner: LearnerProfile,
    busy: bool,
    on_action: EventHandler<GuardianAction>,
) -> Element {
    let mut device = use_signal(String::new);
    let picture = avatar(&learner.avatar);
    let emoji = picture.map_or("", |a| a.emoji);
    let label = picture.map_or("", |a| a.label);
    let others = if learner.guardians > 1 {
        "You and one other guardian look after them."
    } else {
        "You look after them."
    };
    let id = learner.id.clone();
    let invite_id = learner.id.clone();
    rsx! {
        article { class: "manage-card guardian-learner",
            h2 {
                span { class: "guardian-avatar", role: "img", "aria-label": "{label}", "{emoji}" }
                " {learner.nickname}"
            }
            p { class: "manage-note", "{others}" }
            if learner.devices.is_empty() {
                p { class: "learners-quiet", "No device is paired yet." }
            } else {
                ul { class: "guardian-devices",
                    for d in learner.devices.clone() {
                        DeviceRow { key: "{d.id}", learner: learner.id.clone(), device: d, busy, on_action }
                    }
                }
            }
            form {
                class: "guardian-pair",
                onsubmit: move |e: FormEvent| {
                    e.prevent_default();
                    on_action.call(GuardianAction::PairDevice { learner: id.clone(), device: device().trim().to_owned() });
                },
                label { class: "guardian-field",
                    "Pair a device"
                    input {
                        r#type: "text",
                        name: "device",
                        placeholder: "Kitchen tablet",
                        autocomplete: "off",
                        maxlength: 32,
                        value: "{device}",
                        oninput: move |e| device.set(e.value()),
                    }
                }
                button { class: "manage-button", r#type: "submit", disabled: busy || device().trim().is_empty(), "Make a pairing code" }
            }
            if usize::from(learner.guardians) < MAX_GUARDIANS {
                button {
                    class: "manage-button guardian-invite",
                    disabled: busy,
                    onclick: move |_| on_action.call(GuardianAction::InviteGuardian { learner: invite_id.clone() }),
                    "Invite another guardian"
                }
            }
        }
    }
}

#[component]
fn DeviceRow(
    learner: String,
    device: super::wire::Device,
    busy: bool,
    on_action: EventHandler<GuardianAction>,
) -> Element {
    let short = device.id.clone();
    rsx! {
        li {
            span { "{device.name}" }
            span { class: "manage-note",
                " · paired {date::day(device.paired_at)} · last used {date::day(device.last_seen_day * 86_400)}"
            }
            button {
                class: "manage-button guardian-unpair",
                disabled: busy,
                "aria-label": "Unpair {device.name}",
                onclick: move |_| on_action.call(GuardianAction::Unpair { learner: learner.clone(), device: short.clone() }),
                "Unpair"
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
            class: "manage-card guardian-add",
            onsubmit: move |e: FormEvent| {
                e.prevent_default();
                on_action.call(GuardianAction::AddLearner { nickname: nickname().trim().to_owned(), avatar: picked().to_owned() });
                nickname.set(String::new());
            },
            h2 { "Add a learner" }
            label { class: "guardian-field",
                "Nickname"
                input {
                    r#type: "text",
                    name: "nickname",
                    autocomplete: "off",
                    maxlength: 24,
                    value: "{nickname}",
                    oninput: move |e| nickname.set(e.value()),
                }
            }
            p { class: "manage-note", "A first name or a made-up name. Please don't use a full name." }
            fieldset { class: "guardian-avatars",
                legend { "Their picture, to tap on the tablet" }
                for a in AVATARS {
                    label { key: "{a.name}", class: "guardian-avatar-choice",
                        input {
                            r#type: "radio",
                            name: "avatar",
                            value: "{a.name}",
                            checked: picked() == a.name,
                            onchange: move |_| picked.set(a.name),
                        }
                        span { class: "guardian-avatar", "aria-hidden": "true", "{a.emoji}" }
                        " {a.label}"
                    }
                }
            }
            button { class: "manage-button", r#type: "submit", disabled: busy || nickname().trim().is_empty(), "Add learner" }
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
            class: "manage-card guardian-join",
            onsubmit: move |e: FormEvent| {
                e.prevent_default();
                on_action.call(GuardianAction::AcceptInvite { code: code().trim().to_owned() });
                code.set(String::new());
            },
            h2 { "Join as a second guardian" }
            label { class: "guardian-field",
                "The invite code another guardian gave you"
                input {
                    r#type: "text",
                    name: "invite-code",
                    autocomplete: "off",
                    maxlength: 14,
                    value: "{code}",
                    oninput: move |e| code.set(e.value()),
                }
            }
            button { class: "manage-button", r#type: "submit", disabled: busy || pair_link::code(&code()).is_none(), "Join" }
        }
    }
}

/// A code just made, shown once: a pairing code as a QR code of a Blue
/// Eel pairing link, an invite code as text to pass on.
#[component]
fn CodeCard(code: Code) -> Element {
    let spaced = pair_link::spaced(&code.code);
    if code.kind != "pair" {
        return rsx! {
            section { class: "manage-card guardian-code", "aria-label": "Invite code",
                h2 { "Invite code" }
                p { class: "guardian-code-text", "{spaced}" }
                p { "Give this code to the other guardian. They sign in here with their own jimhillr account and type it under Join as a second guardian. It works once, for 14 days." }
            }
        };
    }
    let link = pair_link::link(BLUE_EEL, &code.code);
    let qr = qr_path(&link);
    rsx! {
        section { class: "manage-card setup-link guardian-code", "aria-label": "Pairing code",
            if let Some((size, path)) = qr {
                svg {
                    class: "setup-qr",
                    role: "img",
                    "aria-label": "QR code of the pairing link",
                    "viewBox": "0 0 {size} {size}",
                    "shape-rendering": "crispEdges",
                    rect { width: "{size}", height: "{size}", fill: "#ffffff" }
                    path { d: "{path}", fill: "#000000" }
                }
            }
            div { class: "setup-link-words",
                h2 { "Pairing code {spaced}" }
                p { "Scan the code with the learner's tablet, or open this link on it:" }
                p { code { class: "setup-link-text", "{link}" } }
                p { class: "manage-note",
                    "It works once, for the next 10 minutes. Blue Eel then shows the learner's picture to tap."
                }
            }
        }
    }
}
