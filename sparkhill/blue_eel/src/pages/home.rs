//! The landing page (sparkhill decision 0008 item 1): for someone who has
//! never been here. It says what Blue Eel does, shows a letter on the
//! guide lines, and its main button is **Try a letter** (one tap to the
//! first letter, no account, SPRK-001), or **Carry on** with the level
//! this device's learner reached. Under it, **For grown-ups** says what an
//! account adds (`components/grown_ups.rs`). It is prerendered and public,
//! and reads only this device: nothing about the visitor is sent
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

/// What the app does, in one sentence.
pub const WHAT_IT_DOES: &str = "Watch a letter being written, then trace it with a finger. Blue Eel says when it is right, and moves on from letters to words to capitals.";

const MAIN_BUTTON: &str = "display: flex; align-items: center; justify-content: center; min-height: 52px; box-sizing: border-box; background-color: #0E7A80; color: white; padding: 12px 32px; border-radius: 10px; font-size: 1.25rem; font-weight: 700; text-decoration: none;";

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
                        style: "margin: 0; padding: 10px 14px; border-radius: 10px; background: #FFF4D6; border: 2px solid #B7791F; color: #072A40;",
                        "This learner session is over. A grown-up can "
                        Link { to: Route::SignIn {}, class: "text-link", "sign in" }
                        " to start another."
                    }
                }
                h1 {
                    class: "text-primary",
                    style: "font-size: 1.4rem; color: #178CA4; margin: 0;",
                    "Blue Eel"
                }
                h2 {
                    class: "text-primary",
                    style: "font-size: clamp(2rem, 7vw, 3.2rem); line-height: 1.1; color: #178CA4; margin: 0;",
                    "Writing made simple!"
                }
                p { class: "landing-what", style: "margin: 0; font-size: 1.15rem; color: #072A40;", "{WHAT_IT_DOES}" }
                GuideLines {}
                div {
                    style: "display: flex; flex-wrap: wrap; align-items: center; gap: 10px 16px;",
                    Link { to, class: "btn-begin", style: MAIN_BUTTON, "{words}" }
                    if reached().is_some() {
                        span { style: "color: #3D4F5C;", "Picks up where this device left off." }
                    }
                }
                p { style: "margin: 0; color: #3D4F5C; font-size: 0.95rem;", "Free. No account needed. Nothing leaves this device." }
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
            style: "width: 100%; height: auto; max-height: 220px; background: #F9F7F0; border: 2px solid #E4DDCC; border-radius: 12px; box-sizing: border-box;",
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
