//! My learners, in guardian mode (`guardian_mode.rs`, sparkhill decision
//! 0006 item 13), the guardian's home (decision 0008 item 5). A newcomer,
//! or a guardian with no learner yet, gets **Set up your family** here
//! (`set_up_family.rs`): about you, what Blue Eel keeps, your first
//! learner, start practicing. Afterwards the page lists the guardian's
//! learners, each with **Start**, which opens the session form with that
//! learner's last choices filled in, then adding one, and inviting or
//! joining as a second guardian. [`GuardianPanel`] only renders what it is
//! given, so the SSR tests check it natively; [`MyLearners`] loads it and
//! sends what the guardian does.

use crate::Route;
use crate::carry_over;
use crate::components::grants::GuardianGrants;
use crate::components::learner_session::Picture;
use crate::components::set_up_family::{BringOver, SetUpFamily};
use crate::guardian_mode::wire::{
    Code, GUARDIAN_PATH, GuardianAction, GuardianPage, LearnerProfile, MAX_GUARDIANS, MAX_LEARNERS,
    NoticeItem,
};
use crate::guardian_mode::{self, Loaded, invitation};
use crate::learner_session::{Answer, call_path_js};
use crate::pages::start_session;
use dioxus::document::eval;
use dioxus::prelude::*;
use sparkhill_tracing::avatars::AVATARS;

pub(crate) const CARD: &str = "background: white; border: 2px solid #178CA4; border-radius: 12px; padding: 12px 14px; display: flex; flex-direction: column; gap: 8px;";
pub(crate) const BUTTON: &str = "background-color: #0E7A80; color: white; border: none; padding: 10px 14px; border-radius: 8px; font-size: 1rem; cursor: pointer; align-self: flex-start; min-height: 44px;";
pub(crate) const QUIET_BUTTON: &str = "background: white; color: #0E7A80; border: 2px solid #0E7A80; padding: 8px 12px; border-radius: 8px; font-size: 0.95rem; cursor: pointer; align-self: flex-start; min-height: 44px;";
pub(crate) const FIELD: &str = "display: flex; flex-direction: column; gap: 4px; font-weight: 600;";
pub(crate) const INPUT: &str =
    "font-size: 1rem; padding: 8px; border: 2px solid #178CA4; border-radius: 8px;";
pub(crate) const NOTE: &str = "margin: 0; font-size: 0.9rem; color: #3D5A6C;";
pub(crate) const FAILED: &str = "margin: 0; color: #9B1C1C;";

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

/// Whether `page` starts with Set up your family: the adult hasn't
/// confirmed they are a guardian, or has no learner yet.
#[must_use]
pub fn needs_set_up(page: &GuardianPage) -> bool {
    !page.adult.as_ref().is_some_and(|a| a.guardian) || page.learners.is_empty()
}

/// The learner in `after` that isn't in `before`: the one just added.
#[must_use]
pub fn added(before: &GuardianPage, after: &GuardianPage) -> Option<LearnerProfile> {
    after
        .learners
        .iter()
        .find(|l| !before.learners.iter().any(|b| b.id == l.id))
        .cloned()
}

/// Opens the session form with the learner `id` picked and their last
/// choices filled in (`pages/start_session.rs`).
pub(crate) fn start(id: &str) {
    eval(&start_session::pick_js(id));
    navigator().push(Route::StartSession {});
}

/// My learners for the guardian with `token`: loads the page once, then
/// sends each action and shows the Worker's answer. On the first run it
/// also finds the guest practice on this device and, when the guardian
/// asks, copies it to the learner they add (`carry_over.rs`).
#[component]
pub fn MyLearners(token: String) -> Element {
    let mut page = use_signal(|| None::<Result<GuardianPage, String>>);
    let mut error = use_signal(|| None::<String>);
    let mut busy = use_signal(|| false);
    let mut setting_up = use_signal(|| None::<bool>);
    let mut guests = use_signal(Vec::<String>::new);
    let mut bring = use_signal(|| None::<String>);
    let mut brought = use_signal(|| None::<usize>);
    let loading = token.clone();
    use_future(move || {
        let token = loading.clone();
        async move {
            let names = eval(&carry_over::names_js())
                .join::<String>()
                .await
                .unwrap_or_default();
            guests.set(carry_over::parse_names(&names));
            let first = send(&token, None).await;
            if let Ok(p) = &first {
                setting_up.set(Some(needs_set_up(p)));
            }
            page.set(Some(first));
        }
    });
    let grants_token = token.clone();
    let on_action = EventHandler::new(move |action: GuardianAction| {
        let token = token.clone();
        spawn(async move {
            busy.set(true);
            error.set(None);
            let before = page.read().clone().and_then(Result::ok);
            match send(&token, Some(&action)).await {
                Ok(next) => {
                    let new = before.as_ref().and_then(|b| added(b, &next));
                    if let (Some(from), Some(learner)) = (bring(), new) {
                        let copied = eval(&carry_over::copy_js(&from, &learner.id))
                            .join::<String>()
                            .await
                            .unwrap_or_default();
                        brought.set(Some(copied.parse().unwrap_or(0)));
                    }
                    page.set(Some(Ok(next)));
                }
                Err(words) => error.set(Some(words)),
            }
            busy.set(false);
        });
    });
    let loaded: Loaded = page.read().clone();
    rsx! {
        match loaded {
            Some(Ok(page)) => rsx! {
                // Requests to share a learner come first (decision 0008
                // item 9); nothing shows while none wait or sharing is off.
                if !setting_up().unwrap_or(false) {
                    GuardianGrants {
                        token: grants_token,
                        learners: page.learners.clone(),
                        notice_items: page.notice_items.clone(),
                        only_waiting: true,
                    }
                }
                GuardianPanel {
                    page,
                    error: error(),
                    busy: busy(),
                    on_action,
                    setting_up: setting_up().unwrap_or(false),
                    guests: guests(),
                    brought: brought(),
                    on_bring: move |from: Option<String>| bring.set(from),
                    on_done: move |()| setting_up.set(Some(false)),
                }
            },
            Some(Err(words)) => rsx! { p { role: "alert", style: FAILED, "{words}" } },
            None => rsx! { p { role: "status", style: NOTE, "Loading your learners…" } },
        }
    }
}

/// Everything on My learners for `page`. `error` is the last action's
/// refusal, and `busy` whether one is on its way. While `setting_up`, the
/// page is Set up your family, which offers to bring over `guests`'
/// practice (`on_bring` says whose) and says how much was `brought`;
/// `on_done` leaves it for the guardian's home.
#[component]
pub fn GuardianPanel(
    page: GuardianPage,
    error: Option<String>,
    busy: bool,
    on_action: EventHandler<GuardianAction>,
    #[props(default)] setting_up: bool,
    #[props(default)] guests: Vec<String>,
    #[props(default)] brought: Option<usize>,
    #[props(default)] on_bring: EventHandler<Option<String>>,
    #[props(default)] on_done: EventHandler<()>,
) -> Element {
    let guardian = page.adult.as_ref().is_some_and(|a| a.guardian);
    let setting_up = setting_up || !guardian;
    rsx! {
        section {
            class: "my-learners",
            "aria-label": "My learners",
            style: "display: flex; flex-direction: column; gap: 12px;",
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
            if setting_up {
                SetUpFamily { page, guests, brought, busy, on_action, on_bring, on_done }
            } else {
                p { style: NOTE,
                    "Press Start on a learner to hand them the tablet for a set time. A learner is a nickname and a picture you pick, never an account."
                }
                for learner in page.learners.clone() {
                    LearnerCard { key: "{learner.id}", learner, busy, on_action }
                }
                if page.learners.len() < MAX_LEARNERS {
                    AddLearner { busy, on_action }
                }
                JoinAsGuardian {}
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
        h3 { style: "margin: 0; font-size: 1rem;", "What we keep when you add a learner" }
        ul { style: "margin: 0;",
            for (i, says) in now.into_iter().enumerate() { li { key: "{i}", "{says}" } }
        }
        if !sharing.is_empty() {
            h3 { style: "margin: 0; font-size: 1rem;", "Only if you later share a learner's practice" }
            ul { style: "margin: 0;",
                for (i, says) in sharing.into_iter().enumerate() { li { key: "{i}", "{says}" } }
            }
        }
    }
}

/// One learner: their picture and nickname, **Start** for their session,
/// and inviting a second guardian.
#[component]
fn LearnerCard(
    learner: LearnerProfile,
    busy: bool,
    on_action: EventHandler<GuardianAction>,
) -> Element {
    let others = if learner.guardians > 1 {
        "You and one other guardian look after them."
    } else {
        "You look after them."
    };
    let invite_id = learner.id.clone();
    let start_id = learner.id.clone();
    rsx! {
        article { class: "learner-card", style: CARD,
            h2 { style: "margin: 0; font-size: 1.1rem; display: flex; align-items: center; gap: 8px;",
                Picture { name: learner.avatar.clone(), size: 36 }
                "{learner.nickname}"
            }
            p { style: NOTE, "{others}" }
            button {
                r#type: "button",
                style: BUTTON,
                aria_label: "Start {learner.nickname}'s session",
                onclick: move |_| start(&start_id),
                "Start"
            }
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

/// Add a learner: a nickname and one of Blue Eel's pictures. On the first
/// run, `title` names the step, and it offers to bring over `guests'`
/// practice; `on_bring` says whose, just before the learner is added.
#[component]
pub(crate) fn AddLearner(
    busy: bool,
    on_action: EventHandler<GuardianAction>,
    #[props(default = "Add a learner".to_owned())] title: String,
    #[props(default)] guests: Vec<String>,
    #[props(default)] on_bring: EventHandler<Option<String>>,
) -> Element {
    let mut nickname = use_signal(String::new);
    let picked = use_signal(|| AVATARS[0].name);
    let preselected = carry_over::preselected(&guests);
    let mut from = use_signal(|| preselected);
    rsx! {
        form {
            style: CARD,
            onsubmit: move |e: FormEvent| {
                e.prevent_default();
                on_bring.call(from());
                on_action.call(GuardianAction::AddLearner { nickname: nickname().trim().to_owned(), avatar: picked().to_owned() });
                nickname.set(String::new());
            },
            h2 { style: "margin: 0; font-size: 1rem;", "{title}" }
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
            PickPicture { picked }
            if !guests.is_empty() {
                BringOver { guests, from: from(), on_pick: move |picked: Option<String>| from.set(picked) }
            }
            button { r#type: "submit", style: BUTTON, disabled: busy || nickname().trim().is_empty(), "Add learner" }
        }
    }
}

/// Which of Blue Eel's pictures a learner taps to start, set in `picked`:
/// for a guardian's learner, and a teacher's at school
/// (`components/schools/class_card.rs`).
#[component]
pub(crate) fn PickPicture(picked: Signal<&'static str>) -> Element {
    let mut picked = picked;
    rsx! {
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
                    Picture { name: a.name, size: 28, decorative: true }
                    "{a.label}"
                }
            }
        }
    }
}

/// Join a learner as their second guardian: invitations open on `/join`
/// (sparkhill decision 0008 item 8), where a typed code works too.
#[component]
fn JoinAsGuardian() -> Element {
    rsx! {
        section { style: CARD, "aria-label": "Join as a second guardian",
            h2 { style: "margin: 0; font-size: 1rem;", "Join as a second guardian" }
            p { style: "margin: 0;", "Another guardian sent you a link or a code? Open the link, or type the code on the invitation page." }
            // A plain link, so the panel renders outside a router too.
            a { href: "/join", style: QUIET_BUTTON, "Open an invitation" }
        }
    }
}

/// An invite code just made, shown once: the invitation's link, its QR
/// code and the short code to type (sparkhill decision 0008 item 8).
#[component]
fn CodeCard(code: Code) -> Element {
    let spaced = guardian_mode::spaced(&code.code);
    let link = invitation::link(&code.code);
    let qr = invitation::qr_path(&link);
    rsx! {
        section { style: CARD, "aria-label": "Invitation for a second guardian",
            h2 { style: "margin: 0; font-size: 1rem;", "Invitation for a second guardian" }
            p { style: "margin: 0;", "Send the other guardian this link, show them the QR code, or read them the code. They see what joining shares before they sign in with their own jimhillr account, then accept or decline. It works once, for 14 days." }
            if let Some((size, path)) = qr {
                svg {
                    class: "invitation-qr",
                    role: "img",
                    "aria-label": "QR code of the invitation link",
                    "viewBox": "0 0 {size} {size}",
                    "shape-rendering": "crispEdges",
                    style: "width: 180px; height: 180px;",
                    rect { width: "{size}", height: "{size}", fill: "#ffffff" }
                    path { d: "{path}", fill: "#000000" }
                }
            }
            p { style: "margin: 0; overflow-wrap: anywhere;", code { class: "invitation-link", "{link}" } }
            p { style: NOTE, "Or type this code at blue-eel.jimhillr.com/join:" }
            p { style: "margin: 0; font-size: 1.4rem; font-weight: 700; letter-spacing: 0.1em;", "{spaced}" }
        }
    }
}

#[cfg(test)]
mod flow_tests;
