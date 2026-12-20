//! What an account adds, for the grown-ups (sparkhill decision 0008
//! items 1 and 2): one line each for parents and guardians, educators and
//! experts, with **Create a free account**, **Sign in** and **Privacy**.
//! The landing page shows it under its main button and the guest's left
//! bar links the page that holds it (`pages/grown_ups.rs`). It invites;
//! it never stops a guest from practicing, and it is never shown to a
//! learner (item 11).

use crate::Route;
use dioxus::prelude::*;

/// Each kind of grown-up an account is for: a picture, who, and what an
/// account adds for them, in one line.
pub const ROLES: [(&str, &str, &str); 3] = [
    (
        "👪",
        "Parents and guardians",
        "Add your learners, keep each one's place, and start a timed session that locks the tablet to practice.",
    ),
    (
        "🍎",
        "Educators",
        "Make a program of letters and words, hand it to a class, and see progress families share with you.",
    ),
    (
        "✍️",
        "Reading and handwriting experts",
        "Review letter shapes and the practice families share with you. Experts are appointed.",
    ),
];

const CARD: &str = "display: flex; gap: 14px; align-items: flex-start; background: white; border: 2px solid #E4DDCC; border-radius: 12px; padding: 14px 16px; margin: 0;";
const PICTURE: &str = "flex-shrink: 0; width: 44px; height: 44px; border-radius: 50%; background: #DFF1F4; display: flex; align-items: center; justify-content: center; font-size: 1.4rem;";
const CREATE: &str = "display: flex; align-items: center; justify-content: center; min-height: 48px; box-sizing: border-box; padding: 10px 24px; border: 2px solid #0E7A80; border-radius: 10px; color: #0E7A80; background: white; font-size: 1.15rem; font-weight: 700; text-decoration: none;";

/// The three lines and the ways in. `heading` is the section's heading
/// (an `h2`), or none where the page's `h1` already says it.
#[component]
pub fn ForGrownUps(heading: Option<&'static str>) -> Element {
    rsx! {
        section {
            class: "grown-ups",
            "aria-label": heading.unwrap_or("What an account adds"),
            style: "display: flex; flex-direction: column; gap: 12px; color: #072A40; width: 100%;",
            if let Some(words) = heading {
                h2 { style: "margin: 0; font-size: 1.25rem; color: #072A40;", "{words}" }
            }
            ul {
                class: "grown-ups-roles",
                style: "list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: 12px;",
                for (picture, who, adds) in ROLES {
                    li { style: CARD,
                        span { style: PICTURE, "aria-hidden": "true", "{picture}" }
                        span { style: "display: flex; flex-direction: column; gap: 2px;",
                            strong { style: "font-size: 1.05rem;", "{who}" }
                            span { style: "color: #3D4F5C;", "{adds}" }
                        }
                    }
                }
            }
            div {
                style: "display: flex; flex-wrap: wrap; align-items: center; gap: 10px 18px;",
                Link { to: Route::SignIn {}, class: "create-account", style: CREATE, "Create a free account" }
                p { style: "margin: 0; color: #3D4F5C;",
                    "Already have one? "
                    Link { to: Route::SignIn {}, class: "text-link", "Sign in" }
                    " · "
                    Link { to: Route::Privacy {}, class: "text-link", "Privacy" }
                }
            }
        }
    }
}
