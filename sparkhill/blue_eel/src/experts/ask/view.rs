//! Ask to join, the request's state, and the agreement once appointed.

use dioxus::document::eval;
use dioxus::prelude::*;

use super::status;
use super::wire::{Action, MAX_NOTE, MyRequest, PATH};
use crate::components::age::AgeFirst;
use crate::components::grants::CallYou;
use crate::experts::access::{Access, Token};
use crate::experts::agreement::{CHANGED, ExpertAgreement, VERSION};
use crate::experts::feedback::date;
use crate::experts::learners::client;
use crate::experts::{start, whats_new};

/// Where the request stands, for the adult signed in with `token`.
/// `email` is the one their sign-in verified, to show who they ask as.
#[component]
pub fn AskToJoin(email: Option<String>, token: Token) -> Element {
    let loader = token.0.clone();
    let loaded = use_resource(move || {
        let token = loader.clone();
        async move { client::call::<MyRequest>(&crate::experts::api_url(PATH), &token, None).await }
    });
    let mut after = use_signal(|| None::<MyRequest>);
    let mut error = use_signal(|| None::<String>);
    let mut sending = use_signal(|| false);
    let on_ask = EventHandler::new(move |ask: Action| {
        let token = token.0.clone();
        spawn(async move {
            sending.set(true);
            error.set(None);
            let body = serde_json::to_string(&ask).ok();
            match client::call::<MyRequest>(&crate::experts::api_url(PATH), &token, body).await {
                Ok(request) => after.set(Some(request)),
                Err(words) => error.set(Some(words)),
            }
            sending.set(false);
        });
    });
    let request = after().map(Ok).or_else(|| loaded.read().clone());
    rsx! {
        AskView { request, email, error: error(), sending: sending(), on_ask }
    }
}

/// The page for `request`: `None` while it loads.
#[component]
pub fn AskView(
    request: Option<Result<MyRequest, String>>,
    email: Option<String>,
    error: Option<String>,
    sending: bool,
    on_ask: EventHandler<Action>,
) -> Element {
    rsx! {
        section { class: "manage-card ask-to-join", "aria-labelledby": "ask-title",
            h1 { id: "ask-title", "Ask to join" }
            p { class: "manage-lead",
                "Blue Eel appoints its experts: reading and handwriting specialists who review its letters and, when a family chooses, a learner's practice. Blue Eel's admin reads every request."
            }
            match request {
                None => rsx! { p { class: "learners-quiet", role: "status", "Loading your request…" } },
                Some(Err(words)) => rsx! { p { class: "learners-failed", role: "alert", "{words}" } },
                Some(Ok(request)) => rsx! {
                    State { request: request.clone() }
                    if matches!(request, MyRequest::None) {
                        AgeFirst { AskForm { email, sending, on_ask } }
                    } else if matches!(request, MyRequest::Declined { .. }) {
                        // They said their age before they asked the first time.
                        AskForm { email, sending, on_ask }
                    }
                },
            }
            if let Some(words) = error {
                p { class: "learners-failed", role: "alert", "{words}" }
            }
        }
    }
}

/// The request's state, in words.
#[component]
fn State(request: MyRequest) -> Element {
    let Some(word) = status(&request) else {
        return rsx! {};
    };
    let (since, words) = match &request {
        MyRequest::Waiting { asked_at, .. } => (
            format!("since {}", date::day(*asked_at)),
            "The admin answers in the app. Sign in again any time to see where it stands.",
        ),
        MyRequest::Declined { declined_at } => (
            format!("on {}", date::day(*declined_at)),
            "The admin didn't appoint you this time. You can ask again below, with more about your work.",
        ),
        MyRequest::Approved { .. } => (
            String::new(),
            "You're one of Blue Eel's experts. Sign in again to start.",
        ),
        MyRequest::None => (String::new(), ""),
    };
    rsx! {
        div { class: "ask-state", role: "status",
            p { class: "ask-status", strong { "{word}" } " {since}" }
            p { "{words}" }
            if let MyRequest::Waiting { note, .. } = &request {
                if !note.is_empty() {
                    p { class: "ask-hint", "What you wrote:" }
                    blockquote { class: "ask-note", "{note}" }
                }
            }
        }
    }
}

/// The note, the name, who sees it and their email, and the button.
#[component]
fn AskForm(email: Option<String>, sending: bool, on_ask: EventHandler<Action>) -> Element {
    let mut note = use_signal(String::new);
    let name = use_signal(String::new);
    let with = email.map_or_else(
        || "the email you signed in with".to_owned(),
        |email| format!("{email}, the email you signed in with"),
    );
    let max = MAX_NOTE.to_string();
    rsx! {
        form { class: "feedback-form ask-form",
            onsubmit: move |event| {
                event.prevent_default();
                on_ask.call(Action::Ask {
                    note: note(),
                    name: name().trim().to_owned(),
                });
            },
            label { r#for: "ask-note", "About you" }
            p { class: "ask-hint", id: "ask-note-hint",
                "A line or two on who you are and your work with reading or handwriting, such as a reading specialist, an occupational therapist or a teacher of young children."
            }
            textarea {
                id: "ask-note",
                rows: "4",
                maxlength: "{max}",
                required: true,
                "aria-describedby": "ask-note-hint",
                value: "{note}",
                oninput: move |e| note.set(e.value()),
            }
            CallYou {
                name,
                sees: "Blue Eel's admin sees it, and {with}. We delete both with the request, however it ends; if you're appointed, the admin keeps a name for you and can look up your email.",
            }
            button { class: "manage-button", r#type: "submit", disabled: sending,
                if sending { "Sending…" } else { "Ask to join" }
            }
        }
    }
}

/// An appointed expert who hasn't accepted the agreement: it comes before
/// anything else (decision 0008 item 7). Accepting opens **Start
/// here**, a new expert's home. One who accepted an older version reads what
/// changed, and accepting opens the page they were on.
#[component]
pub fn AgreementFirst(token: Token) -> Element {
    let mut error = use_signal(|| None::<String>);
    let mut sending = use_signal(|| false);
    // Only inside the router: the app always has one, a test may not.
    let router = try_use_context::<dioxus::router::RouterContext>();
    let nav = router.as_ref().map(|_| navigator());
    let experts = try_use_context::<crate::experts::ExpertState>();
    let session = try_use_context::<crate::components::learner_session::SessionState>();
    // Kept as it was when the page opened: accepting clears it.
    let changed = use_hook(|| {
        session.is_some_and(|s| {
            let account = s.account.peek();
            account
                .as_ref()
                .is_some_and(|a| a.waiting.expert_agreement_changed)
        })
    });
    let on_agree = EventHandler::new(move |()| {
        let token = token.clone();
        spawn(async move {
            sending.set(true);
            error.set(None);
            let body = serde_json::to_string(&Action::Agree { version: VERSION }).ok();
            match client::call::<MyRequest>(&crate::experts::api_url(PATH), &token.0, body).await {
                Ok(MyRequest::Approved { agreed: true }) => {
                    agreed(experts, session, changed);
                    if let Some(nav) = nav.filter(|_| !changed) {
                        nav.push(crate::Route::StartHere {});
                    }
                }
                Ok(_) => error.set(Some(
                    "Blue Eel's server didn't record that. Try again in a minute.".to_owned(),
                )),
                Err(words) => error.set(Some(words)),
            }
            sending.set(false);
        });
    });
    rsx! {
        AgreementView { changed, error: error(), sending: sending(), on_agree }
    }
}

/// Marks the agreement accepted in the experts' state and the account, so
/// the expert's pages open without signing in again. For a new expert, not
/// one accepting a `changed` agreement, it puts Start here in the left bar:
/// another expert may have hidden it on this device.
fn agreed(
    experts: Option<crate::experts::ExpertState>,
    session: Option<crate::components::learner_session::SessionState>,
    changed: bool,
) {
    if let Some(mut experts) = experts.map(|e| e.access) {
        experts.with_mut(|access| {
            if let Some(Access::Expert { agreement, .. }) = access.as_mut() {
                *agreement = false;
            }
        });
    }
    if !changed {
        eval(&start::show_js(true));
    }
    if let Some(mut account) = session.map(|s| s.account) {
        account.with_mut(|account| {
            if let Some(account) = account.as_mut() {
                account.waiting.expert_agreement = false;
                account.waiting.expert_agreement_changed = false;
                account.start_here |= !changed;
            }
        });
        // Not `spawn`: this page goes as soon as the agreement does.
        dioxus::core::spawn_forever(whats_new::load(account));
    }
}

/// The agreement page, as [`AgreementFirst`] shows it: `changed` for an
/// expert who accepted an older version.
#[component]
pub fn AgreementView(
    #[props(default)] changed: bool,
    error: Option<String>,
    sending: bool,
    on_agree: EventHandler<()>,
) -> Element {
    rsx! {
        section { class: "manage-card ask-to-join", "aria-labelledby": "agree-title",
            if changed {
                h1 { id: "agree-title", "The expert agreement changed" }
                div { class: "ask-state", role: "status",
                    p { "{CHANGED}" }
                    p { "Read it and agree to go on. Until you do, Blue Eel takes nothing new from you and no agent reads what you wrote before." }
                }
            } else {
                h1 { id: "agree-title", "Welcome, expert" }
                div { class: "ask-state", role: "status",
                    p { class: "ask-status", strong { "Approved" } }
                    p { "Blue Eel's admin appointed you as one of its domain experts. One step first: the expert agreement." }
                }
            }
        }
        ExpertAgreement {}
        section { class: "manage-card",
            if let Some(words) = error {
                p { class: "learners-failed", role: "alert", "{words}" }
            }
            button {
                class: "manage-button",
                disabled: sending,
                onclick: move |_| on_agree.call(()),
                if sending { "Saving…" } else { "I agree" }
            }
            if !changed {
                p { class: "manage-note", "Then Start here opens: the three things that help Blue Eel most." }
            }
        }
    }
}
