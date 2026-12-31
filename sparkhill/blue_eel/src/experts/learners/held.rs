//! Learners shared with an expert or educator through a guardian's approval
//! (sparkhill decision 0006 item 5, rights phase 3; decision 0008 item 7):
//! the expert's follow link, which they hand to a family so a guardian can
//! approve one learner on `/join`, and the learners they hold, each
//! opened with **Open**, which the Worker writes into the learner's
//! history and answers with the practice the grant kept
//! (`practice.rs`). An educator's are on My students
//! (`components/students.rs`), which reuses [`FormSteps`] for a learner who
//! waits for the signed form. [`HeldList`] only renders what it is given, so the SSR tests
//! check it natively; [`HeldGrants`] loads it and sends what the expert
//! does. While sharing is off the Worker answers 503 and this part shows
//! nothing, so the page reads as before.

use dioxus::prelude::*;

use super::client;
use super::practice::PracticeView;
use crate::components::grants::{CallYou, DownloadForm, FAMILY_SEES, GrantCodeCard};
use crate::experts::feedback::date;
use crate::grants::consent_form;
use crate::grants::wire::{GRANTS_PATH, GrantsAction, GrantsPage, Held, Kind, Scope};
use crate::grants::{kind_word, scope_list};

/// What an expert's follow link asks for: progress and drawings, the most
/// their grant carries. The guardian still sees each before approving.
const FOLLOW_SCOPES: [Scope; 2] = [Scope::Progress, Scope::Drawings];

/// The held grants and follow link for the expert with `token`. `on` turns true once the Worker answers, so the page
/// drops the words for sharing that is off.
#[component]
pub fn HeldGrants(token: String, on: Signal<bool>) -> Element {
    let mut on = on;
    let mut page = use_signal(|| None::<Result<GrantsPage, String>>);
    let mut error = use_signal(|| None::<String>);
    let loader = token.clone();
    use_future(move || {
        let token = loader.clone();
        async move {
            let url = crate::experts::api_url(GRANTS_PATH);
            let first = client::call::<GrantsPage>(&url, &token, None).await;
            on.set(first.is_ok());
            page.set(Some(first));
        }
    });
    let on_action = EventHandler::new(move |action: GrantsAction| {
        let token = token.clone();
        spawn(async move {
            error.set(None);
            let url = crate::experts::api_url(GRANTS_PATH);
            let body = serde_json::to_string(&action).ok();
            match client::call::<GrantsPage>(&url, &token, body).await {
                Ok(next) => page.set(Some(Ok(next))),
                Err(words) => error.set(Some(words)),
            }
        });
    });
    let loaded = page.read().clone();
    rsx! {
        if let Some(Ok(page)) = loaded {
            HeldList { page, error: error(), on_action }
        }
    }
}

/// The follow link, a code just made, the learner just opened and the
/// learners held, for `page`. `error` is the last action's refusal.
#[component]
pub fn HeldList(
    page: GrantsPage,
    error: Option<String>,
    on_action: EventHandler<GrantsAction>,
) -> Element {
    let name = use_signal(String::new);
    rsx! {
        section { class: "held-grants", "aria-labelledby": "held-title",
            h2 { id: "held-title", "Shared by their guardian" }
            if let Some(words) = error {
                p { class: "learners-failed", role: "alert", "{words}" }
            }
            if page.held.is_empty() {
                p { class: "learners-quiet",
                    "No guardian shares a learner with you yet. Make your follow link and hand it to a learner's guardian: they open it, sign in, pick the learner and approve. Nothing is shared before they do."
                }
            }
            if let Some(code) = page.code.clone() {
                GrantCodeCard { code }
            } else {
                CallYou { name, sees: FAMILY_SEES }
                button {
                    class: "manage-button",
                    onclick: move |_| on_action.call(GrantsAction::FollowLink {
                        kind: Kind::Expert,
                        scopes: FOLLOW_SCOPES.to_vec(),
                        name: name().trim().to_owned(),
                    }),
                    "Make my follow link"
                }
            }
            if let Some(opened) = page.opened.clone() {
                PracticeView { held: opened, practice: page.practice.clone().unwrap_or_default() }
            }
            for held in page.held {
                HeldCard { key: "{held.id}", held, on_action }
            }
        }
    }
}

/// One learner shared with this adult, or waiting for the signed form.
/// `children` is what else the page offers for them.
#[component]
pub fn HeldCard(held: Held, on_action: EventHandler<GrantsAction>, children: Element) -> Element {
    if held.waiting_for_form {
        return rsx! { WaitingForForm { held, on_action, children } };
    }
    let open = held.id.clone();
    let stop = held.id.clone();
    let kind = kind_word(held.kind);
    let scopes = scope_list(&held.scopes);
    let ends = date::day(held.expires_at);
    rsx! {
        article { class: "manage-card held-card",
            h3 { "{held.nickname}" }
            p { class: "manage-note", "Shared with you as an {kind}: {scopes}, until {ends}." }
            {children}
            div { class: "learner-hide",
                button {
                    class: "manage-button",
                    aria_label: "Open {held.nickname}",
                    onclick: move |_| on_action.call(GrantsAction::Open { grant: open.clone() }),
                    "Open"
                }
                button {
                    class: "manage-link-button",
                    aria_label: "Stop following {held.nickname}",
                    onclick: move |_| on_action.call(GrantsAction::Revoke { grant: stop.clone() }),
                    "Stop following"
                }
            }
        }
    }
}

/// A guardian approved sharing and the grant waits for the signed
/// consent form (Jim, 2026-12-21): the expert downloads it, gets the
/// guardian to sign it outside Blue Eel, and uploads it here. Only then
/// is the learner shared.
#[component]
fn WaitingForForm(held: Held, on_action: EventHandler<GrantsAction>, children: Element) -> Element {
    let scopes = scope_list(&held.scopes);
    let ends = date::day(held.expires_at);
    rsx! {
        article { class: "manage-card held-card held-waiting-form",
            h3 { "{held.nickname}" }
            p { class: "manage-note",
                "A guardian wants to share {held.nickname} with you: {scopes}. Get their signed consent form, then upload it here. Nothing is shared until you do, and the request ends by itself on {ends}."
            }
            FormSteps {
                grant: held.id,
                nickname: held.nickname,
                kind: held.kind,
                scopes: held.scopes,
                on_action,
            }
            {children}
        }
    }
}

/// Getting the consent form for the waiting share `grant` signed: download
/// it, have the guardian sign it, and upload it; or decline.
#[component]
pub fn FormSteps(
    grant: String,
    nickname: String,
    kind: Kind,
    scopes: Vec<Scope>,
    on_action: EventHandler<GrantsAction>,
) -> Element {
    let mut refused = use_signal(|| None::<&'static str>);
    let mut reading = use_signal(|| false);
    let stop = grant.clone();
    let on_pick = move |event: FormEvent| {
        let grant = grant.clone();
        let picked = event.files().into_iter().next();
        spawn(async move {
            refused.set(None);
            let Some(file) = picked else { return };
            if usize::try_from(file.size()).unwrap_or(usize::MAX)
                > crate::grants::wire::MAX_FORM_BYTES
            {
                refused.set(Some(consent_form::TOO_BIG));
                return;
            }
            reading.set(true);
            let bytes = file
                .read_bytes()
                .await
                .map(|b| b.to_vec())
                .unwrap_or_default();
            reading.set(false);
            match consent_form::encode(&bytes) {
                Ok(form) => on_action.call(GrantsAction::ConfirmConsent { grant, form }),
                Err(words) => refused.set(Some(words)),
            }
        });
    };
    rsx! {
        ol { class: "held-form-steps",
            li { "Download the consent form and give it to the guardian." }
            li { "They print it, read it and sign it." }
            li { "Upload a scan (PDF) or a photo (JPEG or PNG) of the signed form, up to 1 MB." }
        }
        if let Some(words) = refused() {
            p { class: "learners-failed", role: "alert", "{words}" }
        }
        div { class: "learner-hide",
            DownloadForm {
                nickname: nickname.clone(),
                grantee: None,
                kind,
                scopes,
                class: "manage-link-button".to_owned(),
            }
            label { class: "manage-button held-form-pick",
                if reading() { "Reading the form…" } else { "Upload the signed form" }
                input {
                    r#type: "file",
                    class: "tracings-input",
                    accept: ".pdf,application/pdf,image/jpeg,image/png",
                    aria_label: "Upload the signed consent form for {nickname}",
                    disabled: reading(),
                    onchange: on_pick,
                }
            }
            button {
                class: "manage-link-button",
                aria_label: "Decline sharing {nickname}",
                onclick: move |_| on_action.call(GrantsAction::Revoke { grant: stop.clone() }),
                "Decline"
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const GRANTS: &str = include_str!("../../../../blue_eel_manage_worker/tests/grants-wire.json");

    #[derive(serde::Deserialize)]
    struct Wire {
        page: GrantsPage,
    }

    fn page() -> GrantsPage {
        serde_json::from_str::<Wire>(GRANTS)
            .unwrap_or_else(|e| panic!("tests/grants-wire.json: {e}"))
            .page
    }

    #[component]
    fn Harness(page: GrantsPage) -> Element {
        rsx! { HeldList { page, error: None, on_action: |_| {} } }
    }

    fn render(page: GrantsPage) -> String {
        let mut dom = VirtualDom::new_with_props(Harness, HarnessProps { page });
        dom.rebuild_in_place();
        dioxus_ssr::render(&dom).replace("&#39;", "'")
    }

    #[test]
    fn a_held_learner_opens_and_stops() {
        let html = render(page());
        assert!(html.contains("<h3>Kit</h3>"));
        assert!(html.contains(
            "Shared with you as an educator: progress, programs and practice sessions, until"
        ));
        assert!(html.contains(">Open</button>") && html.contains(">Stop following</button>"));
    }

    #[test]
    fn a_share_waiting_for_its_form_asks_for_the_signed_form_first() {
        let html = render(page());
        assert!(html.contains("A guardian wants to share Robin with you: progress and drawings."));
        assert!(html.contains("Get their signed consent form, then upload it here."));
        assert!(html.contains(">Download the consent form</button>"));
        assert!(html.contains("Upload the signed form"));
        assert!(html.contains(r#"accept=".pdf,application/pdf,image/jpeg,image/png""#));
        // Not openable while it waits: one Open, for Kit.
        assert_eq!(html.matches(">Open</button>").count(), 1);
    }

    #[test]
    fn an_opened_learner_shows_what_the_grant_kept() {
        let mut opened = page();
        opened.opened = Some(opened.held[0].clone());
        opened.practice = Some(crate::experts::learners::wire::Practice::default());
        let html = render(opened);
        assert!(html.contains("Kit's practice"), "{html}");
        assert!(html.contains("Nothing practiced since the share started."));
        assert!(!html.contains("joins here once"));
    }

    #[test]
    fn with_nobody_shared_the_expert_gets_their_follow_link() {
        let mut empty = page();
        empty.held.clear();
        empty.code = None;
        let html = render(empty.clone());
        assert!(html.contains("Make your follow link and hand it to a learner's guardian"));
        assert!(html.contains(">Make my follow link</button>"));
        assert!(
            !html.contains("type the email"),
            "no more typing the expert's email"
        );
        empty.code = page().code;
        let html = render(empty);
        assert!(html.contains("Your follow link"));
        assert!(html.contains("/join#code=ABCDEFGHJK"));
        assert!(!html.contains(">Make my follow link</button>"));
    }
}
