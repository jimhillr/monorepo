use crate::components::page_head::{self, PageHead};
use crate::components::practice::Practice;
use crate::state::AppState;
use dioxus::prelude::*;

/// Letter tracing practice page
#[component]
pub fn Letter() -> Element {
    let state = use_signal(|| AppState::new("letter"));
    rsx! {
        PageHead { head: page_head::LETTER.head }
        Practice { state, level: "letter".to_string() }
    }
}
