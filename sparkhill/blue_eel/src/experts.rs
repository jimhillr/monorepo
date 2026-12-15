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
mod feedback;
mod glyph;
mod learners;
mod letters;
mod setup;
mod sheets;
mod tracings;
mod views;

use crate::components::learner_session::SessionState;
use crate::learner_session::{self as session, Purpose};
use access::{Access, SignedIn};
use dioxus::document::eval;
use dioxus::prelude::*;

/// The experts' stylesheet, served from `public/assets/` and linked only
/// on this page, on the design system's tokens (DS-001).
const EXPERTS_CSS: &str = "/assets/experts.css";

/// Where the experts' sign-in stands, shared by the boot that finishes a
/// sign-in and the page.
#[derive(Clone, Copy)]
pub struct ExpertState {
    /// `None` until someone signs in as an expert on this page load.
    pub access: Signal<Option<Access>>,
}

impl ExpertState {
    #[must_use]
    pub fn new() -> ExpertState {
        ExpertState {
            access: Signal::new(None),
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

/// The `/experts` page: the sign-in, then the pages for what the Worker
/// says this adult may do. Never while a learner session runs.
#[component]
pub fn Experts() -> Element {
    let locked = try_use_context::<SessionState>().is_some_and(|s| (s.phase)().locked());
    let access = try_use_context::<ExpertState>().and_then(|s| (s.access)());
    // The pages are on the design system: its look while this page is
    // open, and the learner's own look again after.
    let saves = try_use_context::<crate::SettingsSaved>().map(|s| s.0);
    use_effect(|| {
        eval(&crate::look::apply_js(true));
    });
    use_drop(move || {
        if let Some(mut saves) = saves {
            saves += 1;
        }
    });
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
        crate::components::page_head::PageHead { head: crate::components::page_head::EXPERTS }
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
                views::Shell { access: access.unwrap_or(Access::SignedOut), on_sign_in, on_sign_out }
            }
        }
    }
}
