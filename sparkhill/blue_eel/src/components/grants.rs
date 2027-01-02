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
use crate::grants::consent_form::{self, Share};
use crate::grants::wire::{
    Given, GrantCode, GrantsAction, GrantsPage, Kind, MAX_GRANTS, Scope, SignsInWith, Waiting,
};
use crate::grants::{self, called, called_as, kind_word, scope_list, scope_words, scopes_for};
use crate::guardian_mode::invitation;
use crate::guardian_mode::wire::{InvitationKind, LearnerProfile, NoticeItem};
use crate::guardian_mode::{self};
use auth_sdk_access_ui::wire::MAX_NAME;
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
            Some(Err(words)) if !only_waiting => rsx! { p { role: "status", class: "eel-note", "{words}" } },
            Some(Err(_)) => rsx! {},
            None if only_waiting => rsx! {},
            None => rsx! { p { role: "status", class: "eel-note", "Loading what you share…" } },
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
        section { class: "grants eel-stack eel-gap-12", "aria-label": "Sharing",
            if let Some(words) = error.clone() {
                p { role: "alert", class: "eel-failed", "{words}" }
            }
            if let Some(code) = page.code.clone() {
                GrantCodeCard { code }
            }
            if !page.waiting.is_empty() {
                WaitingList { page: page.clone(), notice_items: notice_items.clone(), error: None, busy, on_action }
            }
            GivenList {
                given: page.given.clone(),
                signs_in_with: page.signs_in_with.clone(),
                notice: page.notice,
                busy,
                on_action,
            }
            if learners.is_empty() {
                p { class: "eel-note", "Add a learner under My learners first, then share them here." }
            } else if room.is_empty() {
                p { class: "eel-note", "Each learner shares with at most {MAX_GRANTS} experts or educators. Stop one to share with someone else." }
            } else {
                ShareByEmail { learners: room.clone(), notice: page.notice, notice_items: notice_items.clone(), busy, on_action }
                ShareLinkForm { learners: room, notice: page.notice, notice_items, busy, on_action }
            }
        }
    }
}

/// "What should they call you?" (standards decision 0056): the name an
/// expert or educator gives when they ask, and who will see it and their
/// email.
#[component]
pub fn CallYou(name: Signal<String>, sees: String) -> Element {
    let mut name = name;
    rsx! {
        label { class: "eel-field",
            "What should they call you?"
            input {
                r#type: "text",
                name: "your-name",
                autocomplete: "name",
                maxlength: "{MAX_NAME}",
                class: "eel-input",
                value: "{name}",
                oninput: move |e| name.set(e.value()),
            }
            span { class: "eel-field-hint", "Optional, such as Ms. Rivera. {sees}" }
        }
    }
}

/// Who sees the name and email of an expert or educator who asks a family.
pub const FAMILY_SEES: &str = "The adults who look after the learner see it, and the email you sign in with. We delete both with the request, however it ends; if they share, they keep a name for you and can look up your email.";

/// What a guardian calls an expert or educator, `label`; `hint` says what
/// it starts from.
#[component]
pub fn CallThem(label: Signal<String>, hint: String) -> Element {
    let mut label = label;
    rsx! {
        label { class: "eel-field",
            "What do you call them?"
            input {
                r#type: "text",
                name: "their-label",
                autocomplete: "off",
                maxlength: "{MAX_NAME}",
                class: "eel-input",
                value: "{label}",
                oninput: move |e| label.set(e.value()),
            }
            span { class: "eel-field-hint", "{hint}" }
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
            p { class: "eel-strong", "What sharing keeps" }
            ul { class: "eel-plain",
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
        section { class: "grant-requests eel-card", "aria-labelledby": "grant-requests-title",
            h2 { id: "grant-requests-title", class: "eel-heading", "{heading}" }
            if let Some(words) = error {
                p { role: "alert", class: "eel-failed", "{words}" }
            }
            p { class: "eel-note", "Nothing is shared until you approve and sign Blue Eel's consent form. A request you don't answer ends by itself." }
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
    let label = use_signal(String::new);
    let approve = waiting.id.clone();
    let decline = waiting.id.clone();
    let kind = kind_word(waiting.kind);
    let scopes = scope_list(&waiting.scopes);
    let ends = date(waiting.expires_at);
    rsx! {
        article { class: "grant-request eel-share",
            p { class: "eel-plain",
                "{waiting.email}, as an {kind}, asks to see {waiting.nickname}'s {scopes}. It ends by itself on {ends}."
            }
            CallThem { label, hint: "Optional, such as Ana, school therapist. Without it, Blue Eel shows only that they are an expert or educator." }
            div { class: "eel-row",
                button {
                    r#type: "button",
                    class: "eel-button",
                    disabled: busy,
                    aria_label: "Approve sharing {waiting.nickname} with {waiting.email}",
                    onclick: move |_| on_action.call(GrantsAction::Approve { request: approve.clone(), label: typed(label), notice }),
                    "Approve"
                }
                button {
                    r#type: "button",
                    class: "eel-button-quiet",
                    disabled: busy,
                    aria_label: "Decline sharing {waiting.nickname} with {waiting.email}",
                    onclick: move |_| on_action.call(GrantsAction::Decline { request: decline.clone() }),
                    "Decline"
                }
            }
        }
    }
}

/// What the guardian typed in `label`, without the spaces around it.
fn typed(label: Signal<String>) -> String {
    label.peek().trim().to_owned()
}

/// What each learner is shared with now, with renew and stop, and the
/// email just looked up.
#[component]
pub fn GivenList(
    given: Vec<Given>,
    signs_in_with: Option<SignsInWith>,
    notice: u32,
    busy: bool,
    on_action: EventHandler<GrantsAction>,
) -> Element {
    rsx! {
        section { class: "grants-given eel-card", "aria-labelledby": "grants-given-title",
            h2 { id: "grants-given-title", class: "eel-heading", "Shared now" }
            if given.is_empty() {
                p { class: "eel-plain", "You don't share any learner. Nobody but you and any second guardian sees them." }
            }
            for grant in given {
                GivenCard {
                    key: "{grant.id}",
                    shown: signs_in_with.clone().filter(|s| s.grant == grant.id),
                    grant,
                    notice,
                    busy,
                    on_action,
                }
            }
        }
    }
}

#[component]
fn GivenCard(
    grant: Given,
    shown: Option<SignsInWith>,
    notice: u32,
    busy: bool,
    on_action: EventHandler<GrantsAction>,
) -> Element {
    if grant.waiting_for_form {
        return rsx! { WaitingForForm { grant, busy, on_action } };
    }
    let mut renaming = use_signal(|| false);
    let kind = kind_word(grant.kind);
    let who = called(grant.label.as_deref(), &grant.email, kind).to_owned();
    let who_as = called_as(grant.label.as_deref(), &grant.email, kind);
    let show = grant.id.clone();
    let renew = grant.id.clone();
    let stop = grant.id.clone();
    let scopes = scope_list(&grant.scopes);
    let since = date(grant.approved_at);
    let ends = date(grant.expires_at);
    rsx! {
        article { class: "grant-given eel-share",
            p { class: "eel-plain",
                strong { "{grant.nickname}" }
                " shares {scopes} with {who_as}, since {since}, until {ends}."
            }
            if let Some(shown) = shown {
                p { class: "eel-plain eel-wrap", role: "status", "{signs_in(&who, shown.email.as_deref())}" }
            }
            if renaming() {
                Rename {
                    grant: grant.id.clone(),
                    label: grant.label.clone().unwrap_or_default(),
                    busy,
                    on_action,
                    on_close: move |()| renaming.set(false),
                }
            }
            div { class: "eel-row",
                button {
                    r#type: "button",
                    class: "eel-button-quiet",
                    disabled: busy,
                    aria_label: "Renew sharing {grant.nickname} with {who}",
                    onclick: move |_| on_action.call(GrantsAction::Renew { grant: renew.clone(), notice }),
                    "Renew"
                }
                button {
                    r#type: "button",
                    class: "eel-button-quiet",
                    disabled: busy,
                    aria_label: "Rename {who}",
                    aria_expanded: renaming(),
                    onclick: move |_| renaming.toggle(),
                    "Rename"
                }
                button {
                    r#type: "button",
                    class: "eel-button-quiet",
                    disabled: busy,
                    aria_label: "Show current email of {who}",
                    onclick: move |_| on_action.call(GrantsAction::ShowEmail { grant: show.clone() }),
                    "Show current email"
                }
                button {
                    r#type: "button",
                    class: "eel-button-quiet",
                    disabled: busy,
                    aria_label: "Stop sharing {grant.nickname} with {who}",
                    onclick: move |_| on_action.call(GrantsAction::Revoke { grant: stop.clone() }),
                    "Stop sharing"
                }
            }
        }
    }
}

/// The words for the email just looked up for `who`.
fn signs_in(who: &str, email: Option<&str>) -> String {
    // It starts the sentence: "An expert signs in with".
    let who = who
        .strip_prefix("an ")
        .map_or_else(|| who.to_owned(), |kind| format!("An {kind}"));
    match email {
        Some(email) => format!("{who} signs in with {email} now."),
        None => format!("{who} has no confirmed email now."),
    }
}

/// Changing what the guardian calls whoever holds `grant`.
#[component]
fn Rename(
    grant: String,
    label: String,
    busy: bool,
    on_action: EventHandler<GrantsAction>,
    on_close: EventHandler<()>,
) -> Element {
    let label = use_signal(|| label);
    rsx! {
        form { class: "eel-stack eel-gap-6",
            onsubmit: move |e: FormEvent| {
                e.prevent_default();
                on_action.call(GrantsAction::SetLabel { grant: grant.clone(), label: typed(label) });
                on_close.call(());
            },
            CallThem { label, hint: "Only the adults who look after this learner see it. It can't be an email." }
            div { class: "eel-row",
                button { r#type: "submit", class: "eel-button", disabled: busy, "Save" }
                button { r#type: "button", class: "eel-button-quiet", onclick: move |_| on_close.call(()), "Cancel" }
            }
        }
    }
}

/// A share the guardian approved that waits for the signed consent form
/// (Jim, 2026-12-21): the guardian downloads the form, signs it and gives
/// it to the expert or educator, who uploads it. Nothing is shared before.
#[component]
fn WaitingForForm(grant: Given, busy: bool, on_action: EventHandler<GrantsAction>) -> Element {
    let kind = kind_word(grant.kind);
    let who = called(grant.label.as_deref(), &grant.email, kind).to_owned();
    let stop = grant.id.clone();
    let scopes = scope_list(&grant.scopes);
    let ends = date(grant.expires_at);
    // The request still holds the email, so the guardian can check it is
    // who they think; once the share starts only the name shows.
    let named = who != grant.email;
    let since = date(grant.approved_at);
    rsx! {
        article { class: "grant-given grant-waiting-form eel-share",
            p { class: "eel-plain",
                strong { "{grant.nickname}" }
                " is waiting for the signed form: you approved sharing {scopes} with {who}, an {kind}."
            }
            if named {
                p { class: "eel-plain eel-wrap", "{who} signed in with {grant.email} on {since}." }
            }
            p { class: "eel-note",
                "Download the consent form, print and sign it, and give it to {who}. They upload it to Blue Eel, and only then is anything shared. If they don't by {ends}, it ends by itself."
            }
            div { class: "eel-row",
                DownloadForm {
                    nickname: grant.nickname.clone(),
                    grantee: Some(if named { format!("{who}, {}", grant.email) } else { who.clone() }),
                    kind: grant.kind,
                    scopes: grant.scopes.clone(),
                    class: "eel-button",
                }
                button {
                    r#type: "button",
                    class: "eel-button-quiet",
                    disabled: busy,
                    aria_label: "Stop sharing {grant.nickname} with {who}",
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
) -> Element {
    let mut failed = use_signal(|| false);
    let label = format!("Download the consent form for {nickname}");
    rsx! {
        button {
            r#type: "button",
            class: "{class}",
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
            p { role: "alert", class: "eel-failed", "The form couldn't be saved on this device. Try again, or on another one." }
        }
    }
}

/// Picks one of `learners`, or says who when there is only one.
#[component]
fn PickLearner(learners: Vec<LearnerProfile>, picked: Signal<String>) -> Element {
    let mut picked = picked;
    rsx! {
        if learners.len() > 1 {
            label { class: "eel-field",
                "Learner"
                select {
                    name: "learner",
                    class: "eel-input",
                    onchange: move |e| picked.set(e.value()),
                    for l in learners.clone() {
                        option { key: "{l.id}", value: "{l.id}", selected: picked() == l.id, "{l.nickname}" }
                    }
                }
            }
        } else if let Some(l) = learners.first() {
            p { class: "eel-plain", "Learner: {l.nickname}" }
        }
    }
}

/// Tick boxes for what to share, from `offered`; progress starts ticked.
#[component]
fn PickScopes(offered: Vec<Scope>, scopes: Signal<Vec<Scope>>) -> Element {
    let mut scopes = scopes;
    rsx! {
        fieldset { class: "eel-group eel-stack eel-gap-6",
            legend { class: "eel-legend eel-legend-4", "What to share" }
            for scope in offered {
                label { key: "{grants::scope_name(scope)}", class: "eel-check",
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
        label { class: "eel-check",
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
    let mut label = use_signal(String::new);
    let scopes = use_signal(|| vec![Scope::Progress]);
    let mut agreed = use_signal(|| false);
    let ready = email().contains('@') && !scopes().is_empty() && agreed();
    rsx! {
        form {
            class: "share-by-email eel-card",
            onsubmit: move |e: FormEvent| {
                e.prevent_default();
                on_action.call(GrantsAction::Share {
                    learner: picked(),
                    email: email().trim().to_owned(),
                    label: typed(label),
                    scopes: scopes(),
                    notice,
                });
                email.set(String::new());
                label.set(String::new());
                agreed.set(false);
            },
            h2 { class: "eel-heading", "Share with an expert" }
            p { class: "eel-note", "Blue Eel's experts are people we appointed to help learners trace. Type the email they sign in with. Then sign the consent form Blue Eel gives you and hand it to them: nothing is shared until they upload it." }
            PickLearner { learners, picked }
            label { class: "eel-field",
                "Expert's email"
                input {
                    r#type: "email",
                    name: "expert-email",
                    autocomplete: "off",
                    class: "eel-input",
                    value: "{email}",
                    oninput: move |e| email.set(e.value()),
                }
            }
            CallThem { label, hint: "Optional, such as Ana, school therapist. Without it, Blue Eel shows only that they are an expert." }
            PickScopes { offered: scopes_for(Kind::Expert).to_vec(), scopes }
            Agree { notice_items, agreed }
            button { r#type: "submit", class: "eel-button", disabled: busy || !ready, "Share" }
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
            class: "share-link eel-card",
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
            h2 { class: "eel-heading", "Make a share link" }
            p { class: "eel-note", "For a teacher, or an expert whose email you don't know: they open the link, sign in and accept. It works once, for 14 days. Then they ask you to sign Blue Eel's consent form, and nothing is shared until they upload it." }
            PickLearner { learners, picked }
            fieldset { class: "eel-group eel-row eel-gap-12",
                legend { class: "eel-legend eel-legend-4", "Who it's for" }
                for (k, words) in [(Kind::Educator, "A teacher (educator)"), (Kind::Expert, "One of Blue Eel's experts")] {
                    label { key: "{kind_word(k)}", class: "eel-radio eel-tall",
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
            button { r#type: "submit", class: "eel-button", disabled: busy || !ready, "Make the link" }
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
        section { class: "grant-code eel-card", "aria-label": "{title}",
            h2 { class: "eel-heading", "{title}" }
            p { class: "eel-plain", "{says} It works once, until {ends}." }
            if let Some((size, path)) = qr {
                svg {
                    class: "invitation-qr eel-qr",
                    role: "img",
                    "aria-label": "QR code of the link",
                    "viewBox": "0 0 {size} {size}",
                    "shape-rendering": "crispEdges",
                    rect { width: "{size}", height: "{size}", fill: "#ffffff" }
                    path { d: "{path}", fill: "#000000" }
                }
            }
            p { class: "eel-plain eel-wrap", code { class: "invitation-link", "{link}" } }
            p { class: "eel-note", "Or type this code at blue-eel.jimhillr.com/join:" }
            p { class: "eel-code", "{spaced}" }
        }
    }
}

#[cfg(test)]
mod flow_tests;
#[cfg(test)]
mod tests;
