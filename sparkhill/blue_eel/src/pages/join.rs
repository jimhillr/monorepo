//! `/join`, the one invitation page (sparkhill decision 0008 item 8). A
//! link, a QR code or a typed short code opens it. Before sign-in it shows
//! only the kind of invitation, what accepting would share, what it never
//! shares and when it ends by itself, never a name, a learner or an email;
//! then **Sign in**, which also makes an account and comes back here, then
//! accept or decline. A new account that came from an invitation skips the
//! welcome question: the invitation already says why they came.
//!
//! After sign-in, each kind is answered its own way: a second guardian
//! accepts the guardian's code; a guardian picks one learner and approves
//! or an expert's or educator's follow link,
//! seeing what sharing keeps first; an expert or educator accepts a guardian's share link
//! (`pages/join/grants.rs`, rights phase 3). Each then opens the page
//! their share is on, in the role they accepted it as.
//!
//! The words are the learner notice's `[[invitation]]` entries
//! (`../docs/privacy/learner-notice.toml`, compiled in by `build.rs`), so
//! the page says what the notice says. The kinds are the second
//! guardian, follow and share a learner (rights phase 3), and join a
//! teacher's class (decision 0006 item 10).

use crate::Route;
use crate::account::Role;
use crate::components::learner_session::{SessionState, now};
use crate::components::my_learners::GuardianPanel;
use crate::components::page_head::{self, PageHead};
use crate::components::sign_in_here::SignInHere;
use crate::grown_ups::{GrownUpsPart, Part};
use crate::guardian_mode::invitation::{self, kind_name};
use crate::guardian_mode::wire::{
    GUARDIAN_PATH, GuardianAction, GuardianPage, Invitation, InvitationKind,
};
use crate::guardian_mode::{self, typed};
use crate::learner_session::{Answer, call_path_js};
use dioxus::document::eval;
use dioxus::prelude::*;

#[cfg(test)]
mod flow_tests;
mod grants;
use grants::{AcceptShare, Approve};

include!(concat!(env!("OUT_DIR"), "/invitations.rs"));

/// One invitation's words, from the learner notice.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InvitationWords {
    /// As the Worker spells the kind.
    pub kind: &'static str,
    pub title: &'static str,
    pub asks: &'static str,
    pub shares: &'static [&'static str],
    pub never: &'static [&'static str],
    /// How many days it works.
    pub days: u32,
}

/// The notice's words for `invitation`'s kind.
#[must_use]
pub fn words_for(invitation: &Invitation) -> Option<InvitationWords> {
    words_of(invitation.kind)
}

/// The notice's words for `kind`.
#[must_use]
pub fn words_of(kind: InvitationKind) -> Option<InvitationWords> {
    INVITATIONS
        .iter()
        .find(|w| w.kind == kind_name(kind))
        .copied()
}

/// What the Worker said about the code, and the device's clock then.
type Looked = (String, Result<Invitation, String>, u64);

#[component]
pub fn Join() -> Element {
    let state = use_context::<SessionState>();
    let token = (state.phase)().guardian_token().map(str::to_owned);
    rsx! {
        PageHead { head: page_head::JOIN.head }
        section {
            class: "join eel-page eel-page-words",
            "aria-labelledby": "join-title",
            h1 { id: "join-title", class: "eel-title", "Invitation" }
            GrownUpsPart { part: Part::Join { token } }
        }
    }
}

/// Everything under the page's heading: the invitation the code opens, or
/// where to type one.
#[component]
pub fn Invited(token: Option<String>) -> Element {
    // `None` until the address and this tab's storage are read.
    let mut code = use_signal(|| None::<String>);
    use_future(move || async move {
        let held = eval(&invitation::take_js())
            .join::<String>()
            .await
            .unwrap_or_default();
        code.set(Some(held));
    });
    let looked = use_resource(move || async move {
        let code = typed(&code()?)?;
        let answer = Answer::parse(
            &eval(&invitation::preview_js(&code))
                .join::<String>()
                .await
                .unwrap_or_default(),
        );
        let read = invitation::read(answer.status, &answer.body);
        Some::<Looked>((code, read, now().await))
    });
    let on_code = EventHandler::new(move |typed: String| {
        let _ = eval(&invitation::keep_js(&typed));
        code.set(Some(typed));
    });
    let shown: Option<Looked> = looked.read().clone().flatten();
    let opening = code().as_deref().and_then(typed).is_some() && shown.is_none();
    rsx! {
        match shown {
            Some((code, Ok(invitation), now)) => rsx! {
                if let Some(words) = words_for(&invitation) {
                    InvitationCard { words, ends: invitation::ends(invitation.expires_at, now) }
                    if let Some(token) = token {
                        match invitation.kind {
                            InvitationKind::SecondGuardian => rsx! { Respond { token, code } },
                            InvitationKind::FollowLearner => rsx! {
                                Approve { token, code }
                            },
                            InvitationKind::ShareLearner => rsx! { AcceptShare { token, code } },
                        }
                    } else {
                        SignInHere {
                            purpose: "To accept or decline, sign in with your jimhillr account. Nothing is shared until you accept.",
                            back: Route::Join {},
                        }
                    }
                } else {
                    p { role: "alert", class: "eel-failed", "This invitation needs a newer Blue Eel. Reload the page and try again." }
                }
            },
            Some((_, Err(words), _)) => rsx! {
                p { role: "alert", class: "eel-failed", "{words}" }
                TypeCode { on_code }
            },
            None if opening => rsx! {
                p { role: "status", class: "eel-note", "Opening the invitation…" }
            },
            None if code().is_some() => rsx! { TypeCode { on_code } },
            None => rsx! {},
        }
    }
}

/// What an invitation of one kind asks, shares, never shares and when it
/// ends: everything `/join` shows before sign-in.
#[component]
pub fn InvitationCard(words: InvitationWords, ends: String) -> Element {
    rsx! {
        article { class: "invitation eel-card eel-card-2", "aria-labelledby": "invitation-title",
            h2 { id: "invitation-title", class: "eel-plain eel-title-3", "{words.title}" }
            p { class: "eel-plain", "{words.asks}" }
            h3 { class: "eel-heading eel-heading-3", "If you accept" }
            ul { class: "eel-plain",
                for (i, line) in words.shares.iter().enumerate() { li { key: "{i}", "{line}" } }
            }
            h3 { class: "eel-heading eel-heading-3", "Never shared" }
            ul { class: "eel-plain",
                for (i, line) in words.never.iter().enumerate() { li { key: "{i}", "{line}" } }
            }
            p { class: "eel-strong", "{ends}" }
        }
    }
}

/// Typing the short code, when no link carried one or it didn't work.
#[component]
fn TypeCode(on_code: EventHandler<String>) -> Element {
    let mut text = use_signal(String::new);
    rsx! {
        form {
            class: "eel-card eel-card-2",
            onsubmit: move |e: FormEvent| {
                e.prevent_default();
                if let Some(code) = typed(&text()) {
                    on_code.call(code);
                }
            },
            label { class: "eel-field eel-field-6",
                "The code you were given"
                input {
                    r#type: "text",
                    name: "invitation-code",
                    autocomplete: "off",
                    autocapitalize: "characters",
                    maxlength: 14,
                    placeholder: "K7M2-QX9P-WR",
                    class: "eel-input eel-input-code",
                    value: "{text}",
                    oninput: move |e| text.set(e.value()),
                }
            }
            p { class: "eel-note", "Ten letters and digits. Spaces and dashes don't matter." }
            button { r#type: "submit", class: "eel-button eel-button-2", disabled: typed(&text()).is_none(), "Open the invitation" }
        }
    }
}

/// `GET` (no `action`) or `POST` one to the guardian route with `token`.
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

/// Signed in: the adult question first if they haven't answered it as a
/// guardian (they may be new), then **Accept** or **Decline**.
#[component]
fn Respond(token: String, code: String) -> Element {
    let state = use_context::<SessionState>();
    let mut page = use_signal(|| None::<Result<GuardianPage, String>>);
    let mut error = use_signal(|| None::<String>);
    let mut busy = use_signal(|| false);
    let mut declined = use_signal(|| false);
    let loading = token.clone();
    use_future(move || {
        let token = loading.clone();
        async move { page.set(Some(send(&token, None).await)) }
    });
    let asking = token.clone();
    let on_adult = EventHandler::new(move |action: GuardianAction| {
        let token = asking.clone();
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
    let accept = move |_| {
        let token = token.clone();
        let action = GuardianAction::AcceptInvite { code: code.clone() };
        spawn(async move {
            busy.set(true);
            error.set(None);
            match send(&token, Some(&action)).await {
                Ok(_) => {
                    let _ = eval(&invitation::forget_js());
                    state.open_as(Role::Guardian);
                    navigator().push(Route::MyLearners {});
                }
                Err(words) => error.set(Some(words)),
            }
            busy.set(false);
        });
    };
    let decline = move |_| {
        let _ = eval(&invitation::forget_js());
        declined.set(true);
    };
    if declined() {
        return rsx! {
            p { role: "status", class: "eel-card eel-card-2",
                "You declined. Nothing was shared, and the invitation ends by itself. Let whoever sent it know if you'd like them to."
            }
            Link { to: Route::Home {}, class: "eel-way-back", "Back to Blue Eel" }
        };
    }
    let loaded = page.read().clone();
    rsx! {
        match loaded {
            None => rsx! { p { role: "status", class: "eel-note", "Checking your account…" } },
            Some(Err(words)) => rsx! { p { role: "alert", class: "eel-failed", "{words}" } },
            Some(Ok(page)) if !page.adult.as_ref().is_some_and(|a| a.guardian) => rsx! {
                p { class: "eel-strong", "First, one question: guardians on Blue Eel are adults." }
                GuardianPanel { page, error: error(), busy: busy(), on_action: on_adult }
            },
            Some(Ok(_)) => rsx! {
                if let Some(words) = error() {
                    p { role: "alert", class: "eel-failed", "{words}" }
                }
                div { class: "eel-row eel-gap-12",
                    button { r#type: "button", class: "eel-button eel-button-2", disabled: busy(), onclick: accept, "Accept" }
                    button { r#type: "button", class: "eel-button-quiet eel-button-quiet-2", disabled: busy(), onclick: decline, "Decline" }
                }
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::guardian_mode::wire::InvitationKind;

    #[component]
    fn Card(words: InvitationWords) -> Element {
        rsx! { InvitationCard { words, ends: "It ends by itself in 14 days." } }
    }

    fn render(words: InvitationWords) -> String {
        let mut dom = VirtualDom::new_with_props(Card, CardProps { words });
        dom.rebuild_in_place();
        dioxus_ssr::render(&dom).replace("&#39;", "'")
    }

    /// The page shows the learner notice's words for every kind the Worker
    /// can answer, word for word (decision 0008 item 8).
    #[test]
    fn the_page_says_what_the_notice_says_for_every_kind() {
        for kind in [
            InvitationKind::SecondGuardian,
            InvitationKind::FollowLearner,
            InvitationKind::ShareLearner,
        ] {
            let invitation = Invitation {
                kind,
                expires_at: 0,
            };
            let words = words_for(&invitation).expect("the notice has this kind");
            let html = render(words);
            for line in [words.title, words.asks]
                .into_iter()
                .chain(words.shares.iter().copied())
                .chain(words.never.iter().copied())
            {
                assert!(html.contains(line), "{line}\n{html}");
            }
            assert!(html.contains("It ends by itself in 14 days."));
            assert_eq!(words.days, 14, "every invitation's code lives 14 days");
        }
    }

    /// Before sign-in the card names no person, learner or email: only
    /// what the notice says, which names none.
    #[test]
    fn the_words_name_no_one() {
        for words in INVITATIONS {
            let html = render(words);
            assert!(!html.contains('@'), "{html}");
            assert!(!html.contains("Robin"), "{html}");
        }
    }
}
