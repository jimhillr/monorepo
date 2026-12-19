//! The experts' pages, inside Blue Eel itself (standards decision 0044,
//! one app per product; `auth_sdk` decision 0006, admin is an in-app
//! role). Blue Eel's domain experts review the letters at each lettering
//! version, leave feedback, upload tracings, make setup links and see the
//! learners who shared with them; the admin also appoints the experts.
//! They used to be a separate management app; they are now the `/experts`
//! page of the one app.
//!
//! An expert signs in the same way a guardian does
//! ([`crate::learner_session::sign_in_js`] with [`Purpose::Expert`]), and
//! the token stays in the app's memory. The management Worker decides
//! everything: it checks the token and Blue Eel's access schema on every
//! call, from Blue Eel's origin (`LEARNER_ORIGINS`), so these pages only
//! show what it answered.

pub mod access;
mod agreement;
mod feedback;
mod glyph;
pub mod lab;
mod learners;
mod letters;
pub mod routes;
mod setup;
mod sheets;
mod tracings;
mod views;

use crate::components::learner_session::SessionState;
use crate::learner_session::{self as session, Purpose};
use access::{Access, SignedIn};
use dioxus::document::eval;
use dioxus::prelude::*;
use sparkhill_tracing::letters::{LetterSet, Letters};
use sparkhill_tracing::setup_link::Setup;
use views::Page;

/// The experts' stylesheet, served from `public/assets/` and linked only
/// on this page, on the design system's tokens (DS-001).
const EXPERTS_CSS: &str = "/assets/experts.css";

/// Where the experts' sign-in stands, shared by the boot that finishes a
/// sign-in and the page.
#[derive(Clone, Copy)]
pub struct ExpertState {
    /// `None` until someone signs in as an expert on this page load.
    pub access: Signal<Option<Access>>,
    /// The lettering version picked on Letters or Contact sheets, kept as
    /// the expert moves between them.
    pub letters: Signal<Letters>,
    /// The modes the Practice lab sends to Setup links, to start the link
    /// from (decision 0007 item 3).
    pub setup_seed: Signal<Option<Setup>>,
}

impl ExpertState {
    #[must_use]
    pub fn new() -> ExpertState {
        ExpertState {
            access: Signal::new(None),
            letters: Signal::new(Letters::of(LetterSet::LATEST)),
            setup_seed: Signal::new(None),
        }
    }
}

impl Default for ExpertState {
    fn default() -> Self {
        Self::new()
    }
}

/// The full address of `path` on the management Worker, which answers
/// Blue Eel's origin.
#[must_use]
pub fn api_url(path: &str) -> String {
    format!("{}{path}", crate::share::MANAGE_ORIGIN)
}

/// `GET /api/me` with the expert's token: what they may do here.
pub async fn ask_server(who: SignedIn) -> Access {
    let answer = session::Answer::parse(
        &eval(&session::call_path_js("/api/me", &who.token.0, None))
            .join::<String>()
            .await
            .unwrap_or_default(),
    );
    if answer.status == -1 {
        return Access::Unavailable(
            "Blue Eel couldn't reach its server. Check the connection and try again.".into(),
        );
    }
    Access::from_me(u16::try_from(answer.status).unwrap_or(0), &answer.body, who)
}

/// The `/experts` page: where an expert signs in, and the admin's Experts
/// page.
#[component]
pub fn Experts() -> Element {
    rsx! { ExpertsAt { page: Page::Experts } }
}

/// An expert's page at its own address (decision 0007 item 2): the
/// sign-in until they are signed in, then what the Worker says this adult
/// may do. Never while a learner session runs.
#[component]
pub fn ExpertsAt(page: Page) -> Element {
    let locked = try_use_context::<SessionState>().is_some_and(|s| (s.phase)().locked());
    let access = try_use_context::<ExpertState>().and_then(|s| (s.access)());
    // The pages are on the design system: the shell turns its look on
    // while this route is open (`main.rs`).
    let on_sign_in = EventHandler::new(|()| {
        spawn(async {
            let _ = eval(&session::sign_in_js(Purpose::Expert))
                .join::<String>()
                .await;
        });
    });
    let on_sign_out = EventHandler::new(|()| {
        spawn(async {
            let _ = eval(&session::sign_out_js()).join::<String>().await;
        });
    });
    rsx! {
        crate::components::page_head::PageHead { head: page.head() }
        document::Link { rel: "stylesheet", href: EXPERTS_CSS }
        div { class: "experts",
            if locked {
                main { class: "manage-main",
                    section { class: "manage-card",
                        h1 { "A learner is practicing" }
                        p { "The experts' pages open once the learner session on this device ends." }
                    }
                }
            } else {
                views::Shell { access: access.unwrap_or(Access::SignedOut), page, on_sign_in, on_sign_out }
            }
        }
    }
}
