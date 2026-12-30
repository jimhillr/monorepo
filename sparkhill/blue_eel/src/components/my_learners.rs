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
use crate::components::my_class::copy_js;
use crate::components::new_notice::NewNotice;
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
    // Whose second guardian the code on the page invites: the Worker's
    // answer has the code only, so the link never carries a nickname.
    let mut invited = use_signal(|| None::<String>);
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
                    if let GuardianAction::InviteGuardian { learner } = &action {
                        let found = next.learners.iter().find(|l| l.id == *learner);
                        invited.set(found.map(|l| l.nickname.clone()));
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
                // item 9); nothing shows while none wait or sharing is off, or
                // until the guardian agrees to a changed notice.
                if !setting_up().unwrap_or(false) && page.agree_again.is_none() {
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
                    invited: invited(),
                    on_bring: move |from: Option<String>| bring.set(from),
                    on_done: move |()| setting_up.set(Some(false)),
                }
            },
            Some(Err(words)) => rsx! { p { role: "alert", class: "eel-failed", "{words}" } },
            None => rsx! { p { role: "status", class: "eel-note", "Loading your learners…" } },
        }
    }
}

/// Everything on My learners for `page`. `error` is the last action's
/// refusal, and `busy` whether one is on its way. While `setting_up`, the
/// page is Set up your family, which offers to bring over `guests`'
/// practice (`on_bring` says whose) and says how much was `brought`;
/// `on_done` leaves it for the guardian's home. `invited` is the nickname of
/// the learner `page`'s code invites a second guardian for. A guardian who agreed to an
/// older notice gets the changed one instead, until they agree.
#[component]
pub fn GuardianPanel(
    page: GuardianPage,
    error: Option<String>,
    busy: bool,
    on_action: EventHandler<GuardianAction>,
    #[props(default)] setting_up: bool,
    #[props(default)] guests: Vec<String>,
    #[props(default)] brought: Option<usize>,
    #[props(default)] invited: Option<String>,
    #[props(default)] on_bring: EventHandler<Option<String>>,
    #[props(default)] on_done: EventHandler<()>,
) -> Element {
    let guardian = page.adult.as_ref().is_some_and(|a| a.guardian);
    let setting_up = setting_up || !guardian;
    rsx! {
        section {
            class: "my-learners eel-stack eel-gap-12",
            "aria-label": "My learners",
            if !page.open {
                p { role: "status", class: "eel-card",
                    "Guardian accounts aren't open where you are yet. Nothing you could add is kept until they are."
                }
            }
            if let Some(words) = error {
                p { role: "alert", class: "eel-failed", "{words}" }
            }
            if let Some(code) = page.code.clone() {
                CodeCard { key: "{code.code}", code, invited }
            }
            if let Some(changed) = page.agree_again.clone().filter(|_| guardian) {
                NewNotice {
                    changed,
                    notice: page.notice,
                    items: page.notice_items.clone(),
                    busy,
                    on_action,
                }
            } else if setting_up {
                SetUpFamily { page, guests, brought, busy, on_action, on_bring, on_done }
            } else {
                p { class: "eel-note",
                    "Press Start on a learner to hand them the tablet for a set time. A learner is a nickname and a picture you pick, never an account."
                }
                for learner in page.learners.clone() {
                    LearnerCard { key: "{learner.id}", learner, busy, on_action }
                }
                if page.learners.len() < MAX_LEARNERS {
                    AddLearner { busy, on_action }
                }
                JoinAsGuardian {}
                details { class: "eel-card",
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
        h3 { class: "eel-heading eel-heading-3", "What we keep when you add a learner" }
        ul { class: "eel-plain",
            for (i, says) in now.into_iter().enumerate() { li { key: "{i}", "{says}" } }
        }
        if !sharing.is_empty() {
            h3 { class: "eel-heading eel-heading-3", "Only if you later share a learner's practice" }
            ul { class: "eel-plain",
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
        article { class: "learner-card eel-card",
            h2 { class: "eel-heading eel-with-picture",
                Picture { name: learner.avatar.clone(), size: 36 }
                "{learner.nickname}"
            }
            p { class: "eel-note", "{others}" }
            button {
                r#type: "button",
                class: "eel-button",
                aria_label: "Start {learner.nickname}'s session",
                onclick: move |_| start(&start_id),
                "Start"
            }
            if usize::from(learner.guardians) < MAX_GUARDIANS {
                button {
                    r#type: "button",
                    class: "eel-button-quiet",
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
            class: "eel-card",
            onsubmit: move |e: FormEvent| {
                e.prevent_default();
                on_bring.call(from());
                on_action.call(GuardianAction::AddLearner { nickname: nickname().trim().to_owned(), avatar: picked().to_owned() });
                nickname.set(String::new());
            },
            h2 { class: "eel-heading eel-heading-3", "{title}" }
            label { class: "eel-field",
                "Nickname"
                input {
                    r#type: "text",
                    name: "nickname",
                    autocomplete: "off",
                    maxlength: 24,
                    class: "eel-input",
                    value: "{nickname}",
                    oninput: move |e| nickname.set(e.value()),
                }
            }
            p { class: "eel-note", "A first name or a made-up name. Please don't use a full name." }
            PickPicture { picked }
            if !guests.is_empty() {
                BringOver { guests, from: from(), on_pick: move |picked: Option<String>| from.set(picked) }
            }
            button { r#type: "submit", class: "eel-button", disabled: busy || nickname().trim().is_empty(), "Add learner" }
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
        fieldset { class: "eel-group eel-row",
            legend { class: "eel-legend", "Their picture, to tap on the tablet" }
            for a in AVATARS {
                label { key: "{a.name}", class: "eel-picture-choice",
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
        section { class: "eel-card", "aria-label": "Join as a second guardian",
            h2 { class: "eel-heading eel-heading-3", "Join as a second guardian" }
            p { class: "eel-plain", "Another guardian sent you a link or a code? Open the link, or type the code on the invitation page." }
            // A plain link, so the panel renders outside a router too.
            a { href: "/join", class: "eel-button-quiet", "Open an invitation" }
        }
    }
}

/// An invite code just made, shown once: the invitation's link, its QR
/// code and the short code to type (sparkhill decision 0008 item 8). It says
/// which learner it is for, `invited`, so a guardian of several sends each
/// one to the right person.
#[component]
fn CodeCard(code: Code, invited: Option<String>) -> Element {
    let mut copied = use_signal(|| None::<bool>);
    let title = invited.map_or_else(
        || "Invitation for a second guardian".to_owned(),
        |name| format!("Invitation for {name}'s second guardian"),
    );
    let spaced = guardian_mode::spaced(&code.code);
    let link = invitation::link(&code.code);
    let qr = invitation::qr_path(&link);
    let copy = copy_js(&link);
    rsx! {
        section { class: "eel-card", "aria-label": "{title}",
            h2 { class: "eel-heading eel-heading-3", "{title}" }
            p { class: "eel-plain", "Send the other guardian this link, show them the QR code, or read them the code. They see what joining shares before they sign in with their own jimhillr account, then accept or decline. It works once, for 14 days." }
            if let Some((size, path)) = qr {
                svg {
                    class: "invitation-qr eel-qr",
                    role: "img",
                    "aria-label": "QR code of the invitation link",
                    "viewBox": "0 0 {size} {size}",
                    "shape-rendering": "crispEdges",
                    rect { width: "{size}", height: "{size}", fill: "#ffffff" }
                    path { d: "{path}", fill: "#000000" }
                }
            }
            p { class: "eel-plain eel-wrap", code { class: "invitation-link", "{link}" } }
            button { r#type: "button", class: "eel-button-quiet",
                onclick: move |_| {
                    let copy = copy.clone();
                    spawn(async move {
                        let answer = eval(&copy).join::<String>().await;
                        copied.set(Some(answer.is_ok_and(|a| a == "yes")));
                    });
                },
                "Copy the link"
            }
            div { role: "status",
                if copied() == Some(true) {
                    p { class: "eel-done", "Copied." }
                }
            }
            if copied() == Some(false) {
                p { role: "alert", class: "eel-failed", "Blue Eel couldn't copy it here. Select the link and copy it yourself." }
            }
            p { class: "eel-note", "Or type this code at blue-eel.jimhillr.com/join:" }
            p { class: "eel-code", "{spaced}" }
        }
    }
}

#[cfg(test)]
mod flow_tests;
