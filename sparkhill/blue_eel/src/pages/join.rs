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
//! an expert's or educator's follow link, seeing what sharing keeps
//! first; an expert or educator accepts a guardian's share link
//! (`pages/join/grants.rs`, rights phase 3).
//!
//! The words are the learner notice's `[[invitation]]` entries
//! (`../docs/privacy/learner-notice.toml`, compiled in by `build.rs`), so
//! the page says what the notice says. The kinds are the second
//! guardian and, from rights phase 3, follow and share a learner;
//! schools add the claim.

use crate::Route;
use crate::actor::save_role_js;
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
use grants::{AcceptShare, ApproveFollow};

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
    INVITATIONS
        .iter()
        .find(|w| w.kind == kind_name(invitation.kind))
        .copied()
}

const CARD: &str = "background: white; border: 2px solid #178CA4; border-radius: 12px; padding: 12px 16px; display: flex; flex-direction: column; gap: 8px;";
const BUTTON: &str = "background-color: #0E7A80; color: white; border: none; padding: 12px 16px; border-radius: 8px; font-size: 1.05rem; cursor: pointer; min-height: 44px;";
const QUIET_BUTTON: &str = "background: white; color: #0E7A80; border: 2px solid #0E7A80; padding: 10px 14px; border-radius: 8px; font-size: 1rem; cursor: pointer; min-height: 44px;";
const INPUT: &str = "font-size: 1.1rem; padding: 10px; border: 2px solid #178CA4; border-radius: 8px; letter-spacing: 0.08em;";
const NOTE: &str = "margin: 0; font-size: 0.9rem; color: #3D5A6C;";
const FAILED: &str = "margin: 0; color: #9B1C1C;";

/// What the Worker said about the code, and the device's clock then.
type Looked = (String, Result<Invitation, String>, u64);

#[component]
pub fn Join() -> Element {
    let state = use_context::<SessionState>();
    let token = (state.phase)().guardian_token().map(str::to_owned);
    rsx! {
        PageHead { head: page_head::JOIN }
        section {
            class: "join",
            "aria-labelledby": "join-title",
            style: "max-width: 560px; margin: 0 auto; color: #072A40; display: flex; flex-direction: column; gap: 14px; line-height: 1.5;",
            h1 { id: "join-title", style: "margin: 0; color: #178CA4; font-size: 1.4rem;", "Invitation" }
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
                            InvitationKind::SecondGuardian | InvitationKind::SchoolLearner => rsx! { Respond { token, code } },
                            InvitationKind::FollowLearner => rsx! { ApproveFollow { token, code } },
                            InvitationKind::ShareLearner => rsx! { AcceptShare { token, code } },
                        }
                    } else {
                        SignInHere {
                            purpose: "To accept or decline, sign in with your jimhillr account. Nothing is shared until you accept.",
                            back: Route::Join {},
                        }
                    }
                } else {
                    p { role: "alert", style: FAILED, "This invitation needs a newer Blue Eel. Reload the page and try again." }
                }
            },
            Some((_, Err(words), _)) => rsx! {
                p { role: "alert", style: FAILED, "{words}" }
                TypeCode { on_code }
            },
            None if opening => rsx! {
                p { role: "status", style: NOTE, "Opening the invitation…" }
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
        article { class: "invitation", style: CARD, "aria-labelledby": "invitation-title",
            h2 { id: "invitation-title", style: "margin: 0; font-size: 1.2rem;", "{words.title}" }
            p { style: "margin: 0;", "{words.asks}" }
            h3 { style: "margin: 0; font-size: 1rem;", "If you accept" }
            ul { style: "margin: 0;",
                for (i, line) in words.shares.iter().enumerate() { li { key: "{i}", "{line}" } }
            }
            h3 { style: "margin: 0; font-size: 1rem;", "Never shared" }
            ul { style: "margin: 0;",
                for (i, line) in words.never.iter().enumerate() { li { key: "{i}", "{line}" } }
            }
            p { style: "margin: 0; font-weight: 600;", "{ends}" }
        }
    }
}

/// Typing the short code, when no link carried one or it didn't work.
#[component]
fn TypeCode(on_code: EventHandler<String>) -> Element {
    let mut text = use_signal(String::new);
    rsx! {
        form {
            style: CARD,
            onsubmit: move |e: FormEvent| {
                e.prevent_default();
                if let Some(code) = typed(&text()) {
                    on_code.call(code);
                }
            },
            label { style: "display: flex; flex-direction: column; gap: 6px; font-weight: 600;",
                "The code you were given"
                input {
                    r#type: "text",
                    name: "invitation-code",
                    autocomplete: "off",
                    autocapitalize: "characters",
                    maxlength: 14,
                    placeholder: "K7M2-QX9P-WR",
                    style: INPUT,
                    value: "{text}",
                    oninput: move |e| text.set(e.value()),
                }
            }
            p { style: NOTE, "Ten letters and digits. Spaces and dashes don't matter." }
            button { r#type: "submit", style: BUTTON, disabled: typed(&text()).is_none(), "Open the invitation" }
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
    let mut role = use_context::<SessionState>().role;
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
                    role.set(Some("guardian".to_owned()));
                    let _ = eval(&save_role_js("guardian"));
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
            p { role: "status", style: CARD,
                "You declined. Nothing was shared, and the invitation ends by itself. Let whoever sent it know if you'd like them to."
            }
            Link { to: Route::Home {}, style: "color: #0E7A80; font-weight: 600;", "Back to Blue Eel" }
        };
    }
    let loaded = page.read().clone();
    rsx! {
        match loaded {
            None => rsx! { p { role: "status", style: NOTE, "Checking your account…" } },
            Some(Err(words)) => rsx! { p { role: "alert", style: FAILED, "{words}" } },
            Some(Ok(page)) if !page.adult.as_ref().is_some_and(|a| a.guardian) => rsx! {
                p { style: "margin: 0; font-weight: 600;", "First, one question: guardians on Blue Eel are adults." }
                GuardianPanel { page, error: error(), busy: busy(), on_action: on_adult }
            },
            Some(Ok(_)) => rsx! {
                if let Some(words) = error() {
                    p { role: "alert", style: FAILED, "{words}" }
                }
                div { style: "display: flex; gap: 12px; flex-wrap: wrap;",
                    button { r#type: "button", style: BUTTON, disabled: busy(), onclick: accept, "Accept" }
                    button { r#type: "button", style: QUIET_BUTTON, disabled: busy(), onclick: decline, "Decline" }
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
            InvitationKind::SchoolLearner,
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
