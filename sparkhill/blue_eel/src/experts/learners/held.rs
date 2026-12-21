//! Learners shared with an expert through a guardian's approval (sparkhill
//! decision 0006 item 5, rights phase 3; decision 0008 item 7): the
//! expert's follow link, which they hand to a family so a guardian can
//! approve one learner on `/join`, and the learners they hold, each
//! opened with **Open**, which the Worker writes into the learner's
//! history. [`HeldList`] only renders what it is given, so the SSR tests
//! check it natively; [`HeldGrants`] loads it and sends what the expert
//! does. While sharing is off the Worker answers 503 and this part shows
//! nothing, so the page reads as before.

use dioxus::prelude::*;

use super::client;
use crate::components::grants::GrantCodeCard;
use crate::experts::feedback::date;
use crate::grants::wire::{GRANTS_PATH, GrantsAction, GrantsPage, Held, Kind, Scope};
use crate::grants::{kind_word, scope_list};

/// What an expert's follow link asks for: progress and drawings, the
/// most an expert's grant carries. The guardian still sees both before
/// approving.
const FOLLOW_SCOPES: [Scope; 2] = [Scope::Progress, Scope::Drawings];

/// The held grants and follow link for the expert with `token`. `on`
/// turns true once the Worker answers, so the page drops the words for
/// sharing that is off.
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
                button {
                    class: "manage-button",
                    onclick: move |_| on_action.call(GrantsAction::FollowLink { kind: Kind::Expert, scopes: FOLLOW_SCOPES.to_vec() }),
                    "Make my follow link"
                }
            }
            if let Some(opened) = page.opened.clone() {
                p { class: "manage-note", role: "status",
                    "You opened {opened.nickname}. Their practice joins here once Blue Eel keeps practice for families that choose it; until then their guardian's approval shows you their nickname and picture."
                }
            }
            for held in page.held {
                HeldCard { key: "{held.id}", held, on_action }
            }
        }
    }
}

#[component]
fn HeldCard(held: Held, on_action: EventHandler<GrantsAction>) -> Element {
    let open = held.id.clone();
    let stop = held.id.clone();
    let kind = kind_word(held.kind);
    let scopes = scope_list(&held.scopes);
    let ends = date::day(held.expires_at);
    rsx! {
        article { class: "manage-card held-card",
            h3 { "{held.nickname}" }
            p { class: "manage-note", "Shared with you as an {kind}: {scopes}, until {ends}." }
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
        assert!(html.contains("Shared with you as an educator: progress, until"));
        assert!(html.contains(">Open</button>") && html.contains(">Stop following</button>"));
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
