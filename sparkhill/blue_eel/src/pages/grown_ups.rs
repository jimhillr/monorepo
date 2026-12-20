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
        "Make a program for a class",
        "A practice link only",
        "Educator",
    ),
    (
        "Review letters and shared practice",
        "No",
        "Expert (appointed)",
    ),
];

const CELL: &str =
    "text-align: left; padding: 8px 10px; border-bottom: 1px solid #E4DDCC; vertical-align: top;";

#[component]
pub fn GrownUps() -> Element {
    rsx! {
        PageHead { head: page_head::GROWN_UPS }
        section {
            "aria-labelledby": "grown-ups-title",
            style: "max-width: 720px; margin: 0 auto; color: #072A40; display: flex; flex-direction: column; gap: 16px;",
            h1 { id: "grown-ups-title", style: "margin: 0; color: #178CA4; font-size: 1.5rem;", "What an account adds" }
            p { style: "margin: 0;",
                "Learners practice the whole course free, with no account. A free account is for the grown-ups around them."
            }
            ForGrownUps { heading: None }
            table {
                style: "border-collapse: collapse; width: 100%; background: white; border-radius: 12px; font-size: 0.95rem;",
                caption { style: "text-align: left; font-weight: 700; padding: 0 0 8px;", "With and without an account" }
                thead {
                    tr {
                        th { scope: "col", style: CELL, "What" }
                        th { scope: "col", style: CELL, "Without an account" }
                        th { scope: "col", style: CELL, "With an account" }
                    }
                }
                tbody {
                    for (what, without, with) in COMPARED {
                        tr {
                            th { scope: "row", style: "{CELL} font-weight: 600;", "{what}" }
                            td { style: CELL, "{without}" }
                            td { style: CELL, "{with}" }
                        }
                    }
                }
            }
        }
    }
}
