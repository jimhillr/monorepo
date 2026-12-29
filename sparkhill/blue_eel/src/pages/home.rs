//! The landing page (sparkhill decision 0008 item 1): for someone who has
//! never been here. It says who Blue Eel is for and what it does, shows a
//! letter on the guide lines, and its main button is **Try a letter** (one
//! tap to the first letter, no account, SPRK-001), or **Carry on** with the
//! level this device's learner reached. Under it, **For grown-ups** says
//! what an account adds (`components/grown_ups.rs`). It is prerendered and
//! public, and reads only this device: nothing about the visitor is sent
//! (SPRK-006).

use crate::Route;
use crate::SettingsSaved;
use crate::components::grown_ups::ForGrownUps;
use crate::components::page_head::{self, PageHead};
use crate::learner_session as session;
use crate::place::{self, Place};
use crate::progress;
use crate::settings::{self, Settings};
use dioxus::document::eval;
use dioxus::prelude::*;

/// The main button's words on a device whose learner hasn't practiced.
pub const TRY_A_LETTER: &str = "Try a letter";

/// Who the app is for and what it does, in two short sentences.
pub const WHAT_IT_DOES: &str = "For children learning to write, including those with dyslexia. Watch a letter being written, trace it, then move on to words and capitals.";

#[component]
pub fn Home() -> Element {
    // The main button opens the level the current learner reached
    // (`place.rs`), or the letters for a new learner, read again whenever
    // Practice settings saves a new learner.
    let saved_settings = use_context::<SettingsSaved>().0;
    let mut reached = use_signal(|| None::<Place>);
    use_resource(move || async move {
        let _ = saved_settings();
        let chosen = Settings::parse(
            &eval(&settings::load_js())
                .join::<String>()
                .await
                .unwrap_or_default(),
        );
        let saved = eval(&progress::load_js(&place::key(&settings::learner(&chosen))))
            .join::<String>()
            .await
            .unwrap_or_default();
        reached.set(Place::parse(&saved));
    });
    // Whether a learner session just ended in this tab (decision 0008
    // item 10), said once.
    let mut ended = use_signal(|| false);
    use_future(move || async move {
        let note = eval(&session::take_ended_js())
            .join::<String>()
            .await
            .unwrap_or_default();
        ended.set(note == "1");
    });

    let (to, words) = match reached() {
        Some(place) => (place.route(), place.carry_on()),
        None => (Route::Letter {}, TRY_A_LETTER),
    };
    rsx! {
        PageHead { head: page_head::HOME }
        div { class: "page landing",
            div { class: "landing-try",
                if ended() {
                    p {
                        class: "session-ended",
                        role: "status",
                        "This learner session is over. A grown-up can "
                        Link { to: Route::SignIn {}, class: "text-link", "sign in" }
                        " to start another."
                    }
                }
                h1 {
                    class: "text-primary eel-title",
                    "Blue Eel"
                }
                h2 {
                    class: "text-primary eel-title eel-title-hero",
                    "Writing made simple!"
                }
                p { class: "landing-what", "{WHAT_IT_DOES}" }
                GuideLines {}
                div { class: "eel-row eel-row-center eel-gap-10-16",
                    Link { to, class: "btn-begin", "{words}" }
                    if reached().is_some() {
                        span { class: "eel-soft", "Picks up where this device left off." }
                    }
                }
                p { class: "eel-plain eel-soft eel-soft-2", "Free. No account needed. Practice stays on this device unless a grown-up shares it." }
            }
            div { class: "landing-grown-ups",
                ForGrownUps { heading: Some("For grown-ups: what an account adds") }
            }
        }
    }
}

/// A letter b on the guide lines a learner traces on, drawn here so the
/// page needs no image file.
#[component]
fn GuideLines() -> Element {
    rsx! {
        svg {
            view_box: "0 0 300 120",
            class: "guide-lines",
            role: "img",
            "aria-label": "The letter b on the guide lines",
            line { x1: "0", y1: "50", x2: "300", y2: "50", stroke: "#9CC3CF", stroke_width: "1.5", stroke_dasharray: "5 4" }
            line { x1: "0", y1: "72", x2: "300", y2: "72", stroke: "#93A8B3", stroke_width: "1.5" }
            line { x1: "0", y1: "96", x2: "300", y2: "96", stroke: "#072A40", stroke_width: "2" }
            text {
                x: "150",
                y: "96",
                text_anchor: "middle",
                font_size: "96",
                font_style: "italic",
                font_family: "Georgia, 'Times New Roman', serif",
                fill: "#0E7A80",
                "b"
            }
        }
    }
}
