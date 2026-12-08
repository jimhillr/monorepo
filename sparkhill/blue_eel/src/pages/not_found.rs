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
        PageHead { head: page_head::NOT_FOUND }
        div {
            class: "page not-found",
            style: "display: flex; flex-direction: column; align-items: center; justify-content: center; min-height: 80vh; gap: 24px; text-align: center;",
            SadFace {}
            h1 {
                class: "text-muted",
                style: "font-size: 1.2rem; font-weight: 400; color: #555; margin: 0;",
                "Sorry, you appear to have turned to the wrong page... "
                strong { "(404)" }
            }
            Link {
                to: Route::Home {},
                class: "btn-primary",
                style: "background-color: #11768C; color: white; padding: 12px 32px; border-radius: 8px; font-size: 1.1rem; text-decoration: none; min-width: 136px;",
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
            style: "width: 30vw; max-width: 150px; height: auto;",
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
