use crate::Route;
use crate::components::page_head::{self, PageHead};
use dioxus::prelude::*;

/// Congratulations page - shown when all expressions have been mastered
#[component]
pub fn Congratulations() -> Element {
    rsx! {
        PageHead { head: page_head::CONGRATULATIONS.head }
        div {
            class: "page congratulations eel-centered",
            h1 {
                class: "text-muted eel-said",
                strong { "Congratulations." }
                " You have graduated!"
            }
            Link {
                to: Route::Home {},
                class: "btn-primary",
                "Start Over"
            }
        }
    }
}
