//! The landing page (sparkhill decision 0008 item 1): for someone who has
//! never been here. It says who Blue Eel is for and what it does, shows a
//! letter on the guide lines, and its main button is **Try a letter** (one
//! tap to the first letter, no account, SPRK-001), or **Carry on** with the
//! level this device's learner reached. Under it, **For grown-ups** says
//! what an account adds (`components/grown_ups.rs`). It is prerendered and
//! public, and reads only this device: nothing about the visitor is sent
//! (SPRK-006).

use crate::Route;
use crate::components::grown_ups::ForGrownUps;
use crate::components::page_head::{self, PageHead};
use crate::learner_session as session;
use crate::place::{self, Place};
use crate::progress;
use crate::settings::{self, Settings};
use crate::strokes::{number, strokes};
use crate::{SettingsSaved, StartsAtOnce};
use design_system_dioxus::Copyright;
use dioxus::document::eval;
use dioxus::prelude::*;
use sparkhill_tracing::letters::{Letter, Letters, letter};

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
    let mut starts = use_context::<StartsAtOnce>().0;
    rsx! {
        PageHead { head: page_head::HOME.head }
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
                    Link {
                        to,
                        class: "btn-begin",
                        onclick: move |_| starts.set(true),
                        "{words}"
                    }
                    if reached().is_some() {
                        span { class: "eel-soft", "Picks up where this device left off." }
                    }
                }
                p { class: "eel-plain eel-soft eel-soft-2", "Free. No account needed. Practice stays on this device unless a grown-up shares it." }
            }
            div { class: "landing-grown-ups",
                ForGrownUps { heading: Some("For grown-ups: what an account adds") }
            }
            footer { class: "page-copyright", Copyright {} }
        }
    }
}

/// The first letter a learner practices, as the practice screen draws it:
/// its strokes from the app's own letter shapes, in the lettering version a
/// new learner starts with, on the four guide lines. Drawn here, so the page
/// needs no image file. The colors are `.guide-lines` in
/// `public/assets/app.css`, the canvas's own (`canvas.js`).
#[component]
fn GuideLines() -> Element {
    let shape = letter(Letters::default(), FIRST_LETTER);
    rsx! {
        svg {
            view_box: shape.map(view_box),
            class: "guide-lines",
            role: "img",
            "aria-label": "The letter {FIRST_LETTER} on the guide lines",
            for (y, class) in GUIDES {
                line { class, x1: "-{LINE_REACH}", x2: "{LINE_REACH}", y1: "{y}", y2: "{y}" }
            }
            for stroke in shape.map(strokes).unwrap_or_default() {
                path { class: "guide-letter", d: "{stroke.d}" }
            }
        }
    }
}

/// The letter the practice opens with.
const FIRST_LETTER: char = 'b';

/// The practice screen's guide lines in line units: cap, mean (dashed),
/// base and beard.
const GUIDES: [(u8, &str); 4] = [
    (0, "guide-strong"),
    (50, "guide-mean"),
    (100, "guide-strong"),
    (150, "guide-beard"),
];

/// How far the lines run each way, in line units: past the picture's edges
/// however wide it is, as on the practice screen.
const LINE_REACH: u16 = 2000;

/// The part of the page the picture shows, in line units: the canvas's
/// height (ten units past the cap and beard lines, `canvas.js`), with the
/// letter in the middle.
fn view_box(shape: &Letter) -> String {
    const WIDTH: f64 = 425.0;
    let xs = shape.strokes.iter().flatten().flatten().map(|p| p.0);
    let (min, max) = xs.fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), x| {
        (lo.min(x), hi.max(x))
    });
    format!(
        "{} -10 {WIDTH} 170",
        number(f64::midpoint(min, max) - WIDTH / 2.0)
    )
}
