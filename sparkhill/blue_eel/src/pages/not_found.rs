use crate::Route;
use crate::components::page_head::{self, PageHead};
use dioxus::prelude::*;

/// Shown for any address the app has no page for, such as a mistyped or
/// old link, as on the live app (its `Error404` page), so a learner never
/// lands on a blank screen. "Go back" goes home.
#[component]
pub fn NotFound(segments: Vec<String>) -> Element {
    // The address isn't shown: it is only what was typed, and the page
    // must read the same for any of them.
    let _ = segments;
    rsx! {
        PageHead { head: page_head::NOT_FOUND.head }
        div {
            class: "page not-found eel-centered",
            SadFace {}
            h1 {
                class: "text-muted eel-said eel-said-2",
                "Sorry, you appear to have turned to the wrong page... "
                strong { "(404)" }
            }
            Link {
                to: Route::Home {},
                class: "btn-primary",
                "Go back"
            }
        }
    }
}

/// A faint sad face in Blue Eel's dark blue, drawn here so the page needs
/// no image file.
#[component]
fn SadFace() -> Element {
    rsx! {
        svg {
            view_box: "0 0 100 100",
            width: "150",
            height: "150",
            class: "sad-face",
            role: "img",
            "aria-label": "Sad face",
            g {
                fill: "none",
                stroke: "#072A40",
                stroke_opacity: "0.2",
                stroke_width: "4",
                stroke_linecap: "round",
                circle { cx: "50", cy: "50", r: "46" }
                circle { cx: "34", cy: "42", r: "5" }
                circle { cx: "66", cy: "42", r: "5" }
                path { d: "M33 74 Q50 62 67 74" }
            }
        }
    }
}
