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
        "Make a program of letters and words, hand it to your students, and see progress families share with you.",
    ),
    (
        "✍️",
        "Reading and handwriting experts",
        "Review letter shapes and the practice families share with you. Experts are appointed.",
    ),
];

/// The three lines and the ways in. `heading` is the section's heading
/// (an `h2`), or none where the page's `h1` already says it.
#[component]
pub fn ForGrownUps(heading: Option<&'static str>) -> Element {
    rsx! {
        section {
            class: "grown-ups eel-stack eel-gap-12",
            "aria-label": heading.unwrap_or("What an account adds"),
            if let Some(words) = heading {
                h2 { class: "eel-step eel-heading-5", "{words}" }
            }
            ul {
                class: "grown-ups-roles eel-list eel-stack eel-gap-12",
                for (picture, who, adds) in ROLES {
                    li {
                        span { class: "grown-ups-picture", "aria-hidden": "true", "{picture}" }
                        span { class: "eel-stack eel-gap-2",
                            strong { class: "eel-heading-2", "{who}" }
                            span { class: "eel-soft", "{adds}" }
                        }
                    }
                }
            }
            div { class: "eel-row eel-row-center eel-gap-10-18",
                Link { to: Route::CreateAccount {}, class: "create-account", "Create a free account" }
                p { class: "eel-plain eel-soft",
                    "Already have one? "
                    Link { to: Route::SignIn {}, class: "text-link", "Sign in" }
                    " · "
                    Link { to: Route::Privacy {}, class: "text-link", "Privacy" }
                }
            }
        }
    }
}
