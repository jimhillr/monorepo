use crate::Route;
use crate::components::page_head::{self, PageHead};
use dioxus::prelude::*;

/// Congratulations page - shown when all expressions have been mastered
#[component]
pub fn Congratulations() -> Element {
    rsx! {
        PageHead { head: page_head::CONGRATULATIONS }
        div {
            class: "page congratulations",
            style: "display: flex; flex-direction: column; align-items: center; justify-content: center; min-height: 80vh; gap: 24px; text-align: center;",
            h1 {
                class: "text-muted",
                style: "font-size: 1.4rem; font-weight: 400; color: #555; margin: 0;",
                strong { "Congratulations." }
                " You have graduated!"
            }
            Link {
                to: Route::Home {},
                class: "btn-primary",
                style: "background-color: #11768C; color: white; padding: 12px 32px; border-radius: 8px; font-size: 1.1rem; text-decoration: none;",
                "Start Over"
            }
        }
    }
}
