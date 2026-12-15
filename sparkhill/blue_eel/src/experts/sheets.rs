//! The Contact sheets page (plan section 4, item 5): a version's 52
//! letters on one sheet, each stroke numbered with its start dot and end
//! arrow, to review on a big screen or print. The sheet is
//! `sparkhill_tracing::letters::sheet::render`, the same SVG the repo keeps
//! in `sparkhill/docs/`, made from the bundled letters, so it can't drift
//! from what Blue Eel draws.

use dioxus::prelude::*;
use sparkhill_tracing::letters::{Letters, sheet};

use crate::experts::letters::VersionPicker;

/// The contact sheet of `letters` as SVG text. It is built from the
/// repo's letter files and holds no script or style, only shapes and text.
#[must_use]
pub fn contact_sheet(letters: Letters) -> String {
    sheet::render(letters)
}

#[component]
pub fn SheetsPage(letters: Signal<Letters>) -> Element {
    let current = letters();
    let svg = contact_sheet(current);
    rsx! {
        h1 { "Contact sheets" }
        p { class: "manage-lead",
            "Every letter of a version on one sheet, to review side by side or print. Pick another version to compare."
        }
        VersionPicker { letters }
        figure { class: "contact-sheet",
            div { class: "contact-sheet-image", role: "img", "aria-label": "Contact sheet, lettering version {current.version()}",
                dangerous_inner_html: svg,
            }
            figcaption { "Lettering version {current.version()}" }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sparkhill_tracing::letters::LetterSet;

    #[test]
    fn each_sheet_names_its_version_and_has_no_script_or_style() {
        for set in LetterSet::ALL {
            for letters in [Letters::of(set), Letters::aligned(set)] {
                let svg = contact_sheet(letters);
                assert!(svg.starts_with("<svg"));
                assert!(svg.contains(&format!("Lettering version {}", letters.version())));
                for banned in ["<script", "style=", "<style", "href=", "on"] {
                    let found = if banned == "on" {
                        // Event handler attributes, such as onload=.
                        svg.split_whitespace()
                            .any(|w| w.starts_with("on") && w.contains('='))
                    } else {
                        svg.contains(banned)
                    };
                    assert!(!found, "{banned} in {}", letters.version());
                }
            }
        }
    }

    #[test]
    fn the_sheets_match_the_ones_in_the_repo() {
        assert_eq!(
            contact_sheet(LetterSet::Ideal.into()),
            include_str!("../../../docs/letters-ideal.svg")
        );
        assert_eq!(
            contact_sheet(Letters::aligned(LetterSet::Traced)),
            include_str!("../../../docs/letters-aligned.svg")
        );
    }
}
