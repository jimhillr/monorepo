//! What only a grown-up opens, as its own download (SPRK-013): My
//! learners, Data, Sharing, My class, Your account, the session form,
//! invitations, personas, the runway bar's preview, the seasonal touch and the help desk's
//! forms, with everything they need. A learner practicing with no account
//! never opens any of it, so the release keeps it out of the first visit's
//! wasm (`crate::parts`). Each page's title, heading and sign-in
//! button stay in the main file and show at once; only what is under them
//! is fetched, the first time a grown-up opens one.

use crate::account::Account;
use crate::components::class_pictures::ClassPictures;
use crate::components::learner_data::LearnerData;
use crate::components::my_class::MyClass;
use crate::components::my_learners::MyLearners;
use crate::components::persona_bar::{Banner, PersonasPanel, Switcher};
use crate::components::share_panel::AskForm;
use crate::components::your_account::{AccountCards, ClosedAccount};
use crate::help_desk::{desk, product};
use crate::learner_session::HandedOver;
use crate::pages::join::Invited;
use crate::pages::sharing::Learners as Sharing;
use crate::pages::start_session::SessionForm;
use auth_sdk_access_ui::ui::SignIn;
use dioxus::prelude::*;
use feedback_dioxus::{AskForHelp, Created, FeedbackForm, MyRequests, SupportLink};

/// What the grown-ups' part draws.
#[derive(Clone, Debug, PartialEq)]
pub enum Part {
    /// The guardian's session form, under Start a session.
    SessionForm {
        token: String,
    },
    MyLearners {
        token: String,
    },
    Data {
        token: String,
    },
    Sharing {
        token: String,
    },
    MyClass {
        token: String,
    },
    /// The class's pictures on a tablet a teacher handed over.
    ClassPictures {
        token: String,
        class: HandedOver,
    },
    /// What an invitation asks, under the page's heading.
    Join {
        token: Option<String>,
    },
    /// Asking to share the learner in session, under Practice settings.
    AskToShare {
        shown: String,
        session: String,
        token: String,
    },
    /// The Personas page's choices.
    Personas {
        token: String,
    },
    /// The account menu's persona switcher.
    Switcher {
        token: String,
    },
    /// The bar on every page while a persona is on.
    PersonaBanner,
    /// The runway bar, for someone the admin turned it on for.
    HealthBar,
    /// The seasonal touch, for someone it is on for.
    Seasonal,
    /// Deleting the account, or only what Blue Eel keeps about it.
    YourAccount {
        account: Box<Account>,
    },
    /// All an account its owner deleted is shown.
    ClosedAccount {
        sign_in: SignIn,
    },
    /// Send feedback's form, opened from `page`.
    SendFeedback {
        page: String,
    },
    /// Ask for help's form, then the questions this browser keeps.
    AskForHelp {
        page: String,
    },
    /// What a private support link opens.
    SupportLink,
}

/// The one way in to everything the part holds. Each is its own component,
/// so its hooks live in its own scope, not in [`GrownUpsPart`]'s.
fn draw(part: Part) -> Element {
    match part {
        Part::SessionForm { token } => rsx! { SessionForm { token } },
        Part::MyLearners { token } => rsx! { MyLearners { token } },
        Part::Data { token } => rsx! { LearnerData { token } },
        Part::Sharing { token } => rsx! { Sharing { token } },
        Part::MyClass { token } => rsx! { MyClass { token } },
        Part::ClassPictures { token, class } => rsx! { ClassPictures { token, class } },
        Part::Join { token } => rsx! { Invited { token } },
        Part::AskToShare {
            shown,
            session,
            token,
        } => rsx! { AskForm { shown, session, token } },
        Part::Personas { token } => rsx! { PersonasPanel { token } },
        Part::Switcher { token } => rsx! { Switcher { token } },
        Part::PersonaBanner => rsx! { Banner {} },
        Part::HealthBar => rsx! { crate::health::Bar {} },
        Part::Seasonal => rsx! { design_system_dioxus::SeasonalTouch { on: true } },
        Part::YourAccount { account } => rsx! { AccountCards { account: *account } },
        Part::ClosedAccount { sign_in } => rsx! { ClosedAccount { sign_in } },
        Part::SendFeedback { page } => rsx! { FeedbackForm { product: product(), page } },
        Part::AskForHelp { page } => rsx! {
            AskForHelp { desk: desk(), page }
            MyRequests {}
        },
        Part::SupportLink => rsx! { SupportLink { desk: desk(), link: private_link() } },
    }
}

/// The private link this page was opened with, or nothing for the one in
/// the page's own address.
fn private_link() -> Option<Created> {
    #[cfg(feature = "native")]
    return crate::native::links::private_link();
    #[cfg(not(feature = "native"))]
    None
}

/// The part, fetched from its own wasm file on first use.
#[cfg(all(feature = "split", target_arch = "wasm32"))]
static GROWN_UPS: wasm_split::LazyLoader<Part, Element> =
    wasm_split::lazy_loader!(extern "grown_ups" fn draw(part: Part) -> Element);

/// `part` once its download has arrived, and a short note until then, or
/// nothing when `quiet`.
#[cfg(all(feature = "split", target_arch = "wasm32"))]
#[component]
pub fn GrownUpsPart(part: Part, #[props(default)] quiet: bool) -> Element {
    let loaded = use_resource(|| async { GROWN_UPS.load().await });
    match loaded() {
        Some(true) => GROWN_UPS
            .call(part)
            .unwrap_or_else(|_| crate::parts::failed()),
        _ if quiet => rsx! {},
        Some(false) => crate::parts::failed(),
        None => crate::parts::loading(),
    }
}

/// Unsplit, the part is in the one module already.
#[cfg(not(all(feature = "split", target_arch = "wasm32")))]
#[component]
pub fn GrownUpsPart(part: Part, #[props(default)] quiet: bool) -> Element {
    let _ = quiet;
    draw(part)
}
