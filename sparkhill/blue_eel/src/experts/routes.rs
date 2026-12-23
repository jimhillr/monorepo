//! The route components for an expert's views (sparkhill decision 0007
//! item 2): each is the experts' page at its own address, so Back and
//! links work, and the left bar marks the one that is open.

use super::ExpertsAt;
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
