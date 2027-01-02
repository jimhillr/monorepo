//! What an account adds (sparkhill decision 0008 items 2 and 9): where
//! the guest's left bar sends a grown-up under **Grown-ups**. Practice
//! stays free with no account; this page only invites.

use crate::components::grown_ups::ForGrownUps;
use crate::components::page_head::{self, PageHead};
use dioxus::prelude::*;

/// Decision 0008 item 2's table: what a guest has, and what an account
/// adds, by role.
pub const COMPARED: [(&str, &str, &str); 6] = [
    ("Practice the whole course", "Yes", "Yes"),
    (
        "Progress kept",
        "On this device, under a typed name",
        "Per learner, under the guardian's learner",
    ),
    (
        "A timed learner session that locks the tablet to practice",
        "No",
        "Guardian",
    ),
    (
        "Share progress or drawings with someone",
        "No",
        "Guardian approves each one",
    ),
    (
        "Make a program for your students",
        "A practice link only",
        "Educator",
    ),
    (
        "Review letters and shared practice",
        "No",
        "Expert (appointed)",
    ),
];

#[component]
pub fn GrownUps() -> Element {
    rsx! {
        PageHead { head: page_head::GROWN_UPS.head }
        section {
            class: "eel-page eel-page-wide",
            "aria-labelledby": "grown-ups-title",
            h1 { id: "grown-ups-title", class: "eel-title eel-title-4", "What an account adds" }
            p { class: "eel-plain",
                "Learners practice the whole course free, with no account. A free account is for the grown-ups around them."
            }
            ForGrownUps { heading: None }
            // With larger text the table is wider than a phone: it scrolls in
            // its own box, by keyboard too, and the page stays still.
            div {
                class: "eel-table-box",
                role: "region",
                "aria-labelledby": "compared-title",
                tabindex: "0",
                table { class: "eel-table",
                    caption { id: "compared-title", "With and without an account" }
                    thead {
                        tr {
                            th { scope: "col", "What" }
                            th { scope: "col", "Without an account" }
                            th { scope: "col", "With an account" }
                        }
                    }
                    tbody {
                        for (what, without, with) in COMPARED {
                            tr {
                                th { scope: "row", "{what}" }
                                td { "{without}" }
                                td { "{with}" }
                            }
                        }
                    }
                }
            }
        }
    }
}
