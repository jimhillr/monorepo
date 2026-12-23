//! Where the money goes, in plain words for the grown-ups: the page the
//! runway bar's explainer links (`health.rs`, `design_system` decision 0004,
//! DEG-110). Release prerenders it, it links nothing off Blue Eel's origin,
//! and it never shows the internal money docs. A sponsorship will support
//! every jimhillr app together, so it never says money goes to Blue Eel
//! alone (Jim, 2026-12-08). The public ledger replaces the "coming soon"
//! part when it ships (revenue phase 3).

use crate::Route;
use crate::components::page_head::{self, PageHead};
use design_system_dioxus::NOT_DEDUCTIBLE;
use dioxus::prelude::*;

/// Each part of the page: its heading and what it says.
const PARTS: [(&str, &str); 4] = [
    (
        "What it costs",
        "Blue Eel costs a little to run: the servers that host it and the work of building it. Today its maker pays for all of it.",
    ),
    (
        "We don't take money yet",
        "When we do, sponsorships will support every jimhillr app together, Blue Eel among them.",
    ),
    (
        "Paying is never needed",
        "Paying will never unlock anything, and not paying will never lock anything. Every learner gets the same letters, words and practice.",
    ),
    (
        "Full transparency is coming soon",
        "We're building a public page that shows what comes in and what is spent. It isn't ready yet, and this page will link to it when it is.",
    ),
];

const SECTION: &str = "background: white; border: 2px solid #178CA4; border-radius: 12px; padding: 12px 16px; display: flex; flex-direction: column; gap: 8px;";

#[component]
pub fn Money() -> Element {
    rsx! {
        PageHead { head: page_head::MONEY }
        article {
            class: "page money",
            style: "max-width: 720px; margin: 0 auto; display: flex; flex-direction: column; gap: 16px; color: #072A40; line-height: 1.5;",
            h1 { style: "margin: 0; color: #0E7A80;", "Where the money goes" }
            p { style: "margin: 0;",
                "Blue Eel is free and stays free. It has no ads and no analytics, and we never sell anything about you or your learners."
            }
            for (title, says) in PARTS {
                section { key: "{title}", style: SECTION,
                    h2 { style: "margin: 0; font-size: 1.2rem;", "{title}" }
                    p { style: "margin: 0;", "{says}" }
                }
            }
            p { style: "margin: 0;", {NOT_DEDUCTIBLE} }
            Link { to: Route::Home {}, class: "text-link", "Back to Blue Eel" }
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn it_says_free_and_whole_suite_and_links_only_to_blue_eel() {
        let page = crate::prerender::markup("/money");
        for words in [
            "free and stays free",
            "every jimhillr app together",
            "never lock anything",
            "coming soon",
        ] {
            assert!(page.contains(words), "{words:?} missing");
        }
        // Sponsorships support the whole suite: never Blue Eel alone.
        let lower = page.to_lowercase();
        for banned in ["goes only to", "nothing else", "github", "ledger", "budget"] {
            assert!(!lower.contains(banned), "{banned:?} on the money page");
        }
        for link in page.split("href=\"").skip(1) {
            assert!(link.starts_with(['/', '#']), "links off Blue Eel: {link}");
        }
    }
}
