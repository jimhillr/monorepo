//! Blue Eel's help page: Spark Hill's user guide (`../docs/user`), compiled
//! into the app by `build.rs` (the user feedback plan's in-app user guides,
//! FDBK-005 and FDBK-009). It is the same Markdown the guide's readers see
//! in the repository, with Getting help first, a search over its headings
//! and a deep link to every section (`/help#blue-eel-getting-help`). It
//! sends nothing and fetches nothing, so it works with the network off, and
//! release prerenders it (`src/prerender.rs`).

use crate::components::page_head::{self, PageHead};
use design_system_dioxus::Copyright;
use dioxus::prelude::*;
use feedback_dioxus::HelpPanel;

feedback_help::include_guide!();

/// Where to open help at a section, such as [`HOW_TO_SET_UP_A_LEARNER`].
#[must_use]
pub fn at(section: &str) -> crate::Route {
    crate::Route::Help {
        section: section.to_owned(),
    }
}

/// The guide's section on choosing who practices what.
pub const HOW_TO_SET_UP_A_LEARNER: &str = "blue-eel-how-to-set-up-a-learner";

#[component]
pub fn Help(section: String) -> Element {
    rsx! {
        PageHead { head: page_head::HELP.head }
        div { class: "page help",
            HelpPanel { guide: GUIDE, open_at: section }
            footer { class: "page-copyright", Copyright {} }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_page_of_the_guide_is_compiled_in_with_getting_help_first() {
        let files: Vec<&str> = GUIDE.pages.iter().map(|p| p.file).collect();
        assert_eq!(
            files,
            ["README.md", "blue-eel.md", "experts.md", "website.md"]
        );
        let first = GUIDE.in_help_order()[0].section;
        assert_eq!((first.id, first.title), ("getting-help", "Getting help"));
        assert!(GUIDE.find(HOW_TO_SET_UP_A_LEARNER).is_some());
        assert!(GUIDE.find("blue-eel-getting-help").is_some());
    }

    #[test]
    fn the_guide_never_links_to_a_forge_or_runs_anything() {
        for section in GUIDE.pages.iter().flat_map(|p| p.sections.iter()) {
            let html = section.html.to_lowercase();
            for word in [
                "github", "gitlab", "<script", "<img", "<iframe", "onclick", "style=",
            ] {
                assert!(!html.contains(word), "{}: {word}", section.id);
            }
        }
    }

    #[test]
    fn help_opens_at_a_section_from_its_address() {
        assert_eq!(
            "/help#blue-eel-getting-help".parse::<crate::Route>().ok(),
            Some(at("blue-eel-getting-help"))
        );
        assert_eq!("/help".parse::<crate::Route>().ok(), Some(at("")));
        assert_eq!(at("x").to_string(), "/help#x");
    }

    #[test]
    fn the_help_page_shows_the_whole_guide() {
        let html = crate::prerender::markup("/help");
        for words in [
            ">Help</h1>",
            ">Getting help</h2>",
            ">Using Blue Eel</h2>",
            ">How to practice a letter</h3>",
            ">Search the help",
            "href=\"#blue-eel-getting-started\"",
        ] {
            assert!(html.contains(words), "{words}: {html}");
        }
        assert!(html.find(">Getting help</h2>") < html.find(">Sparkhill user guide</h2>"));
    }

    #[test]
    fn the_app_s_sheet_holds_the_guide_s() {
        assert!(
            include_str!("../../public/assets/app.css")
                .contains(include_str!("../../../../feedback/dioxus/assets/help.css")),
            "copy feedback/dioxus/assets/help.css to the end of public/assets/app.css"
        );
    }

    #[test]
    fn practice_settings_link_to_their_section_of_the_guide() {
        let html = crate::prerender::markup("/settings");
        assert!(
            html.contains("href=\"/help#blue-eel-how-to-set-up-a-learner\""),
            "{html}"
        );
        assert!(
            html.contains("aria-label=\"Help: Setting up a learner\""),
            "{html}"
        );
    }
}
