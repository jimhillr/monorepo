//! The route components for an expert's views (sparkhill decision 0007
//! item 2): each is the experts' page at its own address, so Back and
//! links work, and the left bar marks the one that is open.

use super::ExpertsAt;
use super::agents::AskedCode;
use super::views::Page;
use dioxus::prelude::*;

#[component]
pub fn StartHere() -> Element {
    rsx! { ExpertsAt { page: Page::Start } }
}

#[component]
pub fn Questions() -> Element {
    rsx! { ExpertsAt { page: Page::Questions } }
}

#[component]
pub fn Flags() -> Element {
    rsx! { ExpertsAt { page: Page::Flags } }
}

#[component]
pub fn Usage() -> Element {
    rsx! { ExpertsAt { page: Page::Usage } }
}

/// `code` is the one in an agent's approve link, or empty.
#[component]
pub fn AgentAccess(code: String) -> Element {
    let mut asked = use_context_provider(|| AskedCode(Signal::new(code.clone()))).0;
    use_effect(use_reactive!(|(code,)| asked.set(code)));
    rsx! { ExpertsAt { page: Page::Agents } }
}

#[component]
pub fn SharedLearners() -> Element {
    rsx! { ExpertsAt { page: Page::Learners } }
}

#[component]
pub fn Tracings() -> Element {
    rsx! { ExpertsAt { page: Page::Tracings } }
}

#[component]
pub fn Feedback() -> Element {
    rsx! { ExpertsAt { page: Page::Feedback } }
}

#[component]
pub fn Lettering() -> Element {
    rsx! { ExpertsAt { page: Page::Letters } }
}

#[component]
pub fn ContactSheets() -> Element {
    rsx! { ExpertsAt { page: Page::Sheets } }
}

#[component]
pub fn SetupLinks() -> Element {
    rsx! { ExpertsAt { page: Page::Setup } }
}

#[component]
pub fn PracticeLab() -> Element {
    rsx! { ExpertsAt { page: Page::Lab } }
}

/// The admin's Support inbox (user feedback phase 6).
#[component]
pub fn SupportInbox() -> Element {
    rsx! { ExpertsAt { page: Page::Support } }
}

/// The admin's inbox of what people sent with Send feedback.
#[component]
pub fn FeedbackInbox() -> Element {
    rsx! { ExpertsAt { page: Page::Inbox } }
}

/// The admin's home: what waits for them in each inbox.
#[component]
pub fn AdminInbox() -> Element {
    rsx! { ExpertsAt { page: Page::Admin } }
}
