//! A guardian's grants in guardian mode (sparkhill decision 0006 items 5
//! and 13, rights phase 3): requests waiting for an answer, with approve
//! and decline (shown first on My learners, decision 0008 item 9), what
//! each learner is shared with, with renew and stop, and sharing a learner
//! by an expert's email or with a share link. Before every approval the
//! guardian sees the plain list of what sharing keeps, in the learner
//! notice's own words.
//!
//! The parts only render what they are given, so the SSR tests check them
//! natively; [`GuardianGrants`] loads the page and sends what the guardian
//! does (`grants.rs`).

use crate::components::learner_data::date;
use crate::components::my_learners::{BUTTON, CARD, FAILED, FIELD, INPUT, NOTE, QUIET_BUTTON};
use crate::grants::consent_form::{self, Share};
use crate::grants::wire::{
    Given, GrantCode, GrantsAction, GrantsPage, Kind, MAX_GRANTS, Scope, Waiting,
};
use crate::grants::{self, kind_word, scope_list, scope_words, scopes_for};
use crate::guardian_mode::invitation;
use crate::guardian_mode::wire::{InvitationKind, LearnerProfile, NoticeItem};
use crate::guardian_mode::{self};
use dioxus::prelude::*;

/// The guardian's grants for `token`, with their `learners` and the
/// learner notice's `notice_items`. `only_waiting` shows just the
/// requests waiting, for the top of My learners, and nothing at all when
/// none wait or sharing is off.
#[component]
pub fn GuardianGrants(
    token: String,
    learners: Vec<LearnerProfile>,
    notice_items: Vec<NoticeItem>,
    #[props(default)] only_waiting: bool,
) -> Element {
    let mut page = use_signal(|| None::<Result<GrantsPage, String>>);
    let mut error = use_signal(|| None::<String>);
    let mut busy = use_signal(|| false);
    let loading = token.clone();
    use_future(move || {
        let token = loading.clone();
        async move { page.set(Some(grants::send(&token, None).await)) }
    });
    let on_action = EventHandler::new(move |action: GrantsAction| {
        let token = token.clone();
        spawn(async move {
            busy.set(true);
            error.set(None);
            match grants::send(&token, Some(&action)).await {
                Ok(next) => page.set(Some(Ok(next))),
                Err(words) => error.set(Some(words)),
            }
            busy.set(false);
        });
    });
    let loaded = page.read().clone();
    rsx! {
        match loaded {
            Some(Ok(page)) if only_waiting => rsx! {
                if !page.waiting.is_empty() {
                    WaitingList { page, notice_items, error: error(), busy: busy(), on_action }
                }
            },
            Some(Ok(page)) => rsx! {
                GrantsPanel { page, learners, notice_items, error: error(), busy: busy(), on_action }
            },
            Some(Err(words)) if !only_waiting => rsx! { p { role: "status", style: NOTE, "{words}" } },
            Some(Err(_)) => rsx! {},
            None if only_waiting => rsx! {},
            None => rsx! { p { role: "status", style: NOTE, "Loading what you share…" } },
        }
    }
}

/// The whole Sharing view for `page`: what waits, what is shared, and the
/// two ways to share. `error` is the last action's refusal.
#[component]
pub fn GrantsPanel(
    page: GrantsPage,
    learners: Vec<LearnerProfile>,
    notice_items: Vec<NoticeItem>,
    error: Option<String>,
    busy: bool,
    on_action: EventHandler<GrantsAction>,
) -> Element {
    let room: Vec<LearnerProfile> = learners
        .iter()
        .filter(|l| page.given.iter().filter(|g| g.learner == l.id).count() < MAX_GRANTS)
        .cloned()
        .collect();
    rsx! {
        section { class: "grants", "aria-label": "Sharing", style: "display: flex; flex-direction: column; gap: 12px;",
            if let Some(words) = error.clone() {
                p { role: "alert", style: FAILED, "{words}" }
            }
            if let Some(code) = page.code.clone() {
                GrantCodeCard { code }
            }
            if !page.waiting.is_empty() {
                WaitingList { page: page.clone(), notice_items: notice_items.clone(), error: None, busy, on_action }
            }
            GivenList { given: page.given.clone(), notice: page.notice, busy, on_action }
            if learners.is_empty() {
                p { style: NOTE, "Add a learner under My learners first, then share them here." }
            } else if room.is_empty() {
                p { style: NOTE, "Each learner shares with at most {MAX_GRANTS} experts or educators. Stop one to share with someone else." }
            } else {
                ShareByEmail { learners: room.clone(), notice: page.notice, notice_items: notice_items.clone(), busy, on_action }
                ShareLinkForm { learners: room, notice: page.notice, notice_items, busy, on_action }
            }
        }
    }
}

/// What sharing keeps, from the learner notice: its level 2 items, word
/// for word.
#[component]
pub fn SharingKeeps(items: Vec<NoticeItem>) -> Element {
    let sharing: Vec<String> = items
        .iter()
        .filter(|i| i.level >= 2)
        .map(|i| i.says.clone())
        .collect();
    rsx! {
        div { class: "sharing-keeps",
            p { style: "margin: 0; font-weight: 600;", "What sharing keeps" }
            ul { style: "margin: 0;",
                for (i, says) in sharing.into_iter().enumerate() { li { key: "{i}", "{says}" } }
            }
        }
    }
}

/// Requests waiting for this guardian, oldest first, each with what it
/// would share, approve and decline.
#[component]
pub fn WaitingList(
    page: GrantsPage,
    notice_items: Vec<NoticeItem>,
    error: Option<String>,
    busy: bool,
    on_action: EventHandler<GrantsAction>,
) -> Element {
    let count = page.waiting.len();
    let heading = if count == 1 {
        "1 request waits for you".to_owned()
    } else {
        format!("{count} requests wait for you")
    };
    rsx! {
        section { class: "grant-requests", "aria-labelledby": "grant-requests-title", style: CARD,
            h2 { id: "grant-requests-title", style: "margin: 0; font-size: 1.1rem;", "{heading}" }
            if let Some(words) = error {
                p { role: "alert", style: FAILED, "{words}" }
            }
            p { style: NOTE, "Nothing is shared until you approve and sign Blue Eel's consent form. A request you don't answer ends by itself." }
            for waiting in page.waiting.clone() {
                WaitingCard { key: "{waiting.id}", waiting, notice: page.notice, busy, on_action }
            }
            SharingKeeps { items: notice_items }
        }
    }
}

#[component]
fn WaitingCard(
    waiting: Waiting,
    notice: u32,
    busy: bool,
    on_action: EventHandler<GrantsAction>,
) -> Element {
    let approve = waiting.id.clone();
    let decline = waiting.id.clone();
    let kind = kind_word(waiting.kind);
    let scopes = scope_list(&waiting.scopes);
    let ends = date(waiting.expires_at);
    rsx! {
        article { class: "grant-request", style: "display: flex; flex-direction: column; gap: 6px; border-top: 1px solid #D4E6EA; padding-top: 8px;",
            p { style: "margin: 0;",
                "{waiting.email}, as an {kind}, asks to see {waiting.nickname}'s {scopes}. It ends by itself on {ends}."
            }
            div { style: "display: flex; gap: 8px; flex-wrap: wrap;",
                button {
                    r#type: "button",
                    style: BUTTON,
                    disabled: busy,
                    aria_label: "Approve sharing {waiting.nickname} with {waiting.email}",
                    onclick: move |_| on_action.call(GrantsAction::Approve { request: approve.clone(), notice }),
                    "Approve"
                }
                button {
                    r#type: "button",
                    style: QUIET_BUTTON,
                    disabled: busy,
                    aria_label: "Decline sharing {waiting.nickname} with {waiting.email}",
                    onclick: move |_| on_action.call(GrantsAction::Decline { request: decline.clone() }),
                    "Decline"
                }
            }
        }
    }
}

/// What each learner is shared with now, with renew and stop.
#[component]
pub fn GivenList(
    given: Vec<Given>,
    notice: u32,
    busy: bool,
    on_action: EventHandler<GrantsAction>,
) -> Element {
    rsx! {
        section { class: "grants-given", "aria-labelledby": "grants-given-title", style: CARD,
            h2 { id: "grants-given-title", style: "margin: 0; font-size: 1.1rem;", "Shared now" }
            if given.is_empty() {
                p { style: "margin: 0;", "You don't share any learner. Nobody but you and any second guardian sees them." }
            }
            for grant in given {
                GivenCard { key: "{grant.id}", grant, notice, busy, on_action }
            }
        }
    }
}

#[component]
fn GivenCard(
    grant: Given,
    notice: u32,
    busy: bool,
    on_action: EventHandler<GrantsAction>,
) -> Element {
    if grant.waiting_for_form {
        return rsx! { WaitingForForm { grant, busy, on_action } };
    }
    let renew = grant.id.clone();
    let stop = grant.id.clone();
    let kind = kind_word(grant.kind);
    let scopes = scope_list(&grant.scopes);
    let since = date(grant.approved_at);
    let ends = date(grant.expires_at);
    rsx! {
        article { class: "grant-given", style: "display: flex; flex-direction: column; gap: 6px; border-top: 1px solid #D4E6EA; padding-top: 8px;",
            p { style: "margin: 0;",
                strong { "{grant.nickname}" }
                " shares {scopes} with {grant.email}, an {kind}, since {since}, until {ends}."
            }
            div { style: "display: flex; gap: 8px; flex-wrap: wrap;",
                button {
                    r#type: "button",
                    style: QUIET_BUTTON,
                    disabled: busy,
                    aria_label: "Renew sharing {grant.nickname} with {grant.email}",
                    onclick: move |_| on_action.call(GrantsAction::Renew { grant: renew.clone(), notice }),
                    "Renew"
                }
                button {
                    r#type: "button",
                    style: QUIET_BUTTON,
                    disabled: busy,
                    aria_label: "Stop sharing {grant.nickname} with {grant.email}",
                    onclick: move |_| on_action.call(GrantsAction::Revoke { grant: stop.clone() }),
                    "Stop sharing"
                }
            }
        }
    }
}

/// A share the guardian approved that waits for the signed consent form
/// (Jim, 2026-12-21): the guardian downloads the form, signs it and gives
/// it to the expert or educator, who uploads it. Nothing is shared before.
#[component]
fn WaitingForForm(grant: Given, busy: bool, on_action: EventHandler<GrantsAction>) -> Element {
    let stop = grant.id.clone();
    let kind = kind_word(grant.kind);
    let scopes = scope_list(&grant.scopes);
    let ends = date(grant.expires_at);
    rsx! {
        article { class: "grant-given grant-waiting-form", style: "display: flex; flex-direction: column; gap: 6px; border-top: 1px solid #D4E6EA; padding-top: 8px;",
            p { style: "margin: 0;",
                strong { "{grant.nickname}" }
                " is waiting for the signed form: you approved sharing {scopes} with {grant.email}, an {kind}."
            }
            p { style: NOTE,
                "Download the consent form, print and sign it, and give it to {grant.email}. They upload it to Blue Eel, and only then is anything shared. If they don't by {ends}, it ends by itself."
            }
            div { style: "display: flex; gap: 8px; flex-wrap: wrap;",
                DownloadForm {
                    nickname: grant.nickname.clone(),
                    grantee: Some(grant.email.clone()),
                    kind: grant.kind,
                    scopes: grant.scopes.clone(),
                    style: BUTTON.to_owned(),
                }
                button {
                    r#type: "button",
                    style: QUIET_BUTTON,
                    disabled: busy,
                    aria_label: "Stop sharing {grant.nickname} with {grant.email}",
                    onclick: move |_| on_action.call(GrantsAction::Revoke { grant: stop.clone() }),
                    "Stop sharing"
                }
            }
        }
    }
}

/// A button that downloads the consent form for one share, filled in
/// (`grants/consent_form.rs`). The guardian and the expert or educator
/// get the same words.
#[component]
pub fn DownloadForm(
    nickname: String,
    grantee: Option<String>,
    kind: Kind,
    scopes: Vec<Scope>,
    #[props(default)] class: String,
    #[props(default)] style: String,
) -> Element {
    let mut failed = use_signal(|| false);
    let label = format!("Download the consent form for {nickname}");
    rsx! {
        button {
            r#type: "button",
            class: "{class}",
            style: "{style}",
            aria_label: "{label}",
            onclick: move |_| {
                let nickname = nickname.clone();
                let grantee = grantee.clone();
                let scopes = scopes.clone();
                spawn(async move {
                    let today = date(crate::components::learner_session::now().await);
                    let text = consent_form::fill(&Share {
                        nickname: &nickname,
                        grantee: grantee.as_deref(),
                        kind,
                        scopes: &scopes,
                        today: &today,
                    });
                    let name = consent_form::file_name(&nickname, kind);
                    let done = dioxus::document::eval(&consent_form::download_js(&name, &text))
                        .join::<String>()
                        .await
                        .unwrap_or_default();
                    failed.set(done != "saved");
                });
            },
            "Download the consent form"
        }
        if failed() {
            p { role: "alert", style: FAILED, "The form couldn't be saved on this device. Try another browser." }
        }
    }
}

/// Picks one of `learners`, or says who when there is only one.
#[component]
fn PickLearner(learners: Vec<LearnerProfile>, picked: Signal<String>) -> Element {
    let mut picked = picked;
    rsx! {
        if learners.len() > 1 {
            label { style: FIELD,
                "Learner"
                select {
                    name: "learner",
                    style: INPUT,
                    onchange: move |e| picked.set(e.value()),
                    for l in learners.clone() {
                        option { key: "{l.id}", value: "{l.id}", selected: picked() == l.id, "{l.nickname}" }
                    }
                }
            }
        } else if let Some(l) = learners.first() {
            p { style: "margin: 0;", "Learner: {l.nickname}" }
        }
    }
}

/// Tick boxes for what to share, from `offered`; progress starts ticked.
#[component]
fn PickScopes(offered: Vec<Scope>, scopes: Signal<Vec<Scope>>) -> Element {
    let mut scopes = scopes;
    rsx! {
        fieldset { style: "border: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: 6px;",
            legend { style: "font-weight: 600; margin-bottom: 4px;", "What to share" }
            for scope in offered {
                label { key: "{grants::scope_name(scope)}", style: "display: flex; gap: 8px; align-items: flex-start;",
                    input {
                        r#type: "checkbox",
                        name: "scope",
                        value: "{grants::scope_name(scope)}",
                        checked: scopes().contains(&scope),
                        onchange: move |e| {
                            let mut now = scopes();
                            now.retain(|s| *s != scope);
                            if e.checked() {
                                now.push(scope);
                                now.sort();
                            }
                            scopes.set(now);
                        },
                    }
                    "{scope_words(scope)}"
                }
            }
        }
    }
}

/// The notice and the tick that says the guardian read it.
#[component]
fn Agree(notice_items: Vec<NoticeItem>, agreed: Signal<bool>) -> Element {
    let mut agreed = agreed;
    rsx! {
        SharingKeeps { items: notice_items }
        label { style: "display: flex; gap: 8px; align-items: flex-start;",
            input {
                r#type: "checkbox",
                name: "agree",
                checked: agreed(),
                onchange: move |e| agreed.set(e.checked()),
            }
            "I'm their parent or legal guardian, I've read what sharing keeps, and I approve it."
        }
    }
}

/// Share a learner with one of Blue Eel's experts by the email they sign
/// in with: approved as the guardian sends it.
#[component]
fn ShareByEmail(
    learners: Vec<LearnerProfile>,
    notice: u32,
    notice_items: Vec<NoticeItem>,
    busy: bool,
    on_action: EventHandler<GrantsAction>,
) -> Element {
    let first = learners.first().map(|l| l.id.clone()).unwrap_or_default();
    let picked = use_signal(|| first);
    let mut email = use_signal(String::new);
    let scopes = use_signal(|| vec![Scope::Progress]);
    let mut agreed = use_signal(|| false);
    let ready = email().contains('@') && !scopes().is_empty() && agreed();
    rsx! {
        form {
            class: "share-by-email",
            style: CARD,
            onsubmit: move |e: FormEvent| {
                e.prevent_default();
                on_action.call(GrantsAction::Share {
                    learner: picked(),
                    email: email().trim().to_owned(),
                    scopes: scopes(),
                    notice,
                });
                email.set(String::new());
                agreed.set(false);
            },
            h2 { style: "margin: 0; font-size: 1.1rem;", "Share with an expert" }
            p { style: NOTE, "Blue Eel's experts are people we appointed to help learners trace. Type the email they sign in with. Then sign the consent form Blue Eel gives you and hand it to them: nothing is shared until they upload it." }
            PickLearner { learners, picked }
            label { style: FIELD,
                "Expert's email"
                input {
                    r#type: "email",
                    name: "expert-email",
                    autocomplete: "off",
                    style: INPUT,
                    value: "{email}",
                    oninput: move |e| email.set(e.value()),
                }
            }
            PickScopes { offered: scopes_for(Kind::Expert).to_vec(), scopes }
            Agree { notice_items, agreed }
            button { r#type: "submit", style: BUTTON, disabled: busy || !ready, "Share" }
        }
    }
}

/// Make a link an expert or educator accepts on `/join`, approved now.
#[component]
fn ShareLinkForm(
    learners: Vec<LearnerProfile>,
    notice: u32,
    notice_items: Vec<NoticeItem>,
    busy: bool,
    on_action: EventHandler<GrantsAction>,
) -> Element {
    let first = learners.first().map(|l| l.id.clone()).unwrap_or_default();
    let picked = use_signal(|| first);
    let mut kind = use_signal(|| Kind::Educator);
    let mut scopes = use_signal(|| vec![Scope::Progress]);
    let mut agreed = use_signal(|| false);
    let ready = !scopes().is_empty() && agreed();
    rsx! {
        form {
            class: "share-link",
            style: CARD,
            onsubmit: move |e: FormEvent| {
                e.prevent_default();
                on_action.call(GrantsAction::ShareLink {
                    learner: picked(),
                    kind: kind(),
                    scopes: scopes(),
                    notice,
                });
                agreed.set(false);
            },
            h2 { style: "margin: 0; font-size: 1.1rem;", "Make a share link" }
            p { style: NOTE, "For a teacher, or an expert whose email you don't know: they open the link, sign in and accept. It works once, for 14 days. Then they ask you to sign Blue Eel's consent form, and nothing is shared until they upload it." }
            PickLearner { learners, picked }
            fieldset { style: "border: none; margin: 0; padding: 0; display: flex; gap: 12px; flex-wrap: wrap;",
                legend { style: "font-weight: 600; margin-bottom: 4px;", "Who it's for" }
                for (k, words) in [(Kind::Educator, "A teacher (educator)"), (Kind::Expert, "One of Blue Eel's experts")] {
                    label { key: "{kind_word(k)}", style: "display: flex; gap: 6px; align-items: center; min-height: 44px;",
                        input {
                            r#type: "radio",
                            name: "share-kind",
                            value: "{kind_word(k)}",
                            checked: kind() == k,
                            onchange: move |_| {
                                kind.set(k);
                                let mut now = scopes();
                                now.retain(|s| scopes_for(k).contains(s));
                                scopes.set(now);
                            },
                        }
                        "{words}"
                    }
                }
            }
            PickScopes { offered: scopes_for(kind()).to_vec(), scopes }
            Agree { notice_items, agreed }
            button { r#type: "submit", style: BUTTON, disabled: busy || !ready, "Make the link" }
        }
    }
}

/// A grant link's code just made, shown once: the link, its QR code and
/// the short code to type on `/join`.
#[component]
pub fn GrantCodeCard(code: GrantCode) -> Element {
    let (title, says) = match code.kind {
        InvitationKind::FollowLearner => (
            "Your follow link",
            "Hand this to a learner's guardian. They open it, sign in, pick the learner and approve. Nothing is shared before they do.",
        ),
        _ => (
            "Share link",
            "Send this to the expert or educator, or show them the QR code. They open it, sign in and accept.",
        ),
    };
    let spaced = guardian_mode::spaced(&code.code);
    let link = invitation::link(&code.code);
    let qr = invitation::qr_path(&link);
    let ends = date(code.expires_at);
    rsx! {
        section { class: "grant-code", style: CARD, "aria-label": "{title}",
            h2 { style: "margin: 0; font-size: 1.1rem;", "{title}" }
            p { style: "margin: 0;", "{says} It works once, until {ends}." }
            if let Some((size, path)) = qr {
                svg {
                    class: "invitation-qr",
                    role: "img",
                    "aria-label": "QR code of the link",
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
#[cfg(test)]
mod tests;
