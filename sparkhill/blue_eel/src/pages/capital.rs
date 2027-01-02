use crate::components::page_head::{self, PageHead};
use crate::components::practice::Practice;
use crate::state::AppState;
use dioxus::prelude::*;

/// Capital letter tracing practice page, after the words
#[component]
pub fn Capital() -> Element {
    let state = use_signal(|| AppState::new("capital"));
    rsx! {
        PageHead { head: page_head::CAPITAL.head }
        Practice { state, level: "capital".to_string() }
    }
}
