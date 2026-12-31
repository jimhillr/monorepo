//! The experts' pages, inside Blue Eel itself (standards decision 0044,
//! one app per product; `auth_sdk` decision 0006, admin is an in-app
//! role). Blue Eel's domain experts review the letters at each lettering
//! version, leave feedback, upload tracings, make setup links and see the
//! learners who shared with them; the admin also appoints the experts.
//! They used to be a separate management app; they are now the `/experts`
//! page of the one app.
//!
//! An expert signs in with Blue Eel's one sign-in (sparkhill decision
//! 0008 item 3, [`crate::learner_session::sign_in_js`]); the account's
//! roles say they are an expert (`crate::account`), and the token stays
//! in the app's memory. The API Worker decides
//! everything: it checks the token and Blue Eel's access schema on every
//! call, from Blue Eel's origin (`LEARNER_ORIGINS`), so these pages only
//! show what it answered.

pub mod access;
mod admin_changes;
mod admin_inbox;
mod agents;
mod agreement;
mod ask;
mod feedback;
mod glyph;
pub mod lab;
pub(crate) mod learners;
mod letters;
pub mod practice_note;
mod questions;
pub mod routes;
pub(crate) mod setup;
mod sheets;
mod split;
pub(crate) mod start;
mod tracings;
mod usage;
mod views;
pub mod whats_new;

use crate::components::learner_session::{SessionState, sign_in};
use crate::learner_session as session;
use access::Access;
use dioxus::document::eval;
use dioxus::prelude::*;
use sparkhill_tracing::letters::{LetterSet, Letters};
use sparkhill_tracing::setup_link::Setup;
use views::Page;

/// The experts' stylesheet, served from `public/assets/` and linked only
/// on this page, on the design system's tokens (DS-001).
/// Also My students's, whose shares use the same cards (`components/my_students.rs`).
pub const EXPERTS_CSS: &str = "/assets/experts.css";

/// The Practice lab set up for something, not saved until the expert
/// saves it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LabSeed {
    pub setup: Setup,
    /// What the lab says about it.
    pub words: &'static str,
}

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
    /// The modes a question or Start here asks to try, for the Practice
    /// lab to start from (expert feedback phases 1 and 3).
    pub lab_seed: Signal<Option<LabSeed>>,
    /// Whether the expert opened practice from the Practice lab on this
    /// page load, so the practice pages offer **Note on this practice**
    /// (expert feedback phase 2).
    pub trying: Signal<bool>,
}

impl ExpertState {
    #[must_use]
    pub fn new() -> ExpertState {
        ExpertState {
            access: Signal::new(None),
            letters: Signal::new(Letters::of(LetterSet::LATEST)),
            setup_seed: Signal::new(None),
            lab_seed: Signal::new(None),
            trying: Signal::new(false),
        }
    }
}

impl Default for ExpertState {
    fn default() -> Self {
        Self::new()
    }
}

/// The full address of `path` on the API Worker, which answers
/// Blue Eel's origin.
#[must_use]
pub fn api_url(path: &str) -> String {
    format!("{}{path}", crate::share::API_ORIGIN)
}

/// The `/experts` page: the admin's Experts page, and where anyone else
/// signed in asks to be an expert.
#[component]
pub fn Experts() -> Element {
    rsx! { ExpertsAt { page: Page::Experts } }
}

/// An expert's page at its own address (decision 0007 item 2): what the
/// page is for and a Sign in button that comes back to it, until someone
/// is signed in (decision 0008 item 9), then what the Worker says this
/// adult may do. Never while a learner session runs.
#[component]
pub fn ExpertsAt(page: Page) -> Element {
    let state = try_use_context::<SessionState>();
    let locked = state.is_some_and(|s| (s.phase)().locked());
    let access = try_use_context::<ExpertState>().and_then(|s| (s.access)());
    // The address as it is, so an agent's approve link keeps its code.
    let router = try_use_context::<dioxus::router::RouterContext>();
    // The pages are on the design system: the shell turns its look on
    // while this route is open (`main.rs`).
    let on_sign_in = EventHandler::new(move |()| {
        if let Some(state) = state {
            let here = router.as_ref().map_or_else(
                || page.route().to_string(),
                dioxus::router::RouterContext::full_route_string,
            );
            sign_in(state.problem, &here);
        }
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
                div { class: "manage-main",
                    section { class: "manage-card",
                        h1 { "A learner is practicing" }
                        p { "The experts' pages open once the learner session on this device ends." }
                    }
                }
            } else {
                split::ExpertsPart {
                    part: split::Part::Pages(split::Frame { access: access.unwrap_or(Access::SignedOut), page, on_sign_in, on_sign_out }),
                }
            }
        }
    }
}
