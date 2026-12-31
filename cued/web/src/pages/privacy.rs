//! `/privacy`, built from `docs/privacy.toml`.

use design_system_privacy::Manifest;
use dioxus::prelude::*;

const MANIFEST: &str = include_str!("../../../docs/privacy.toml");

/// The standard policy with Cued's own lists in it. The builder escapes
/// everything it takes from the file. The lists scroll sideways on a phone,
/// so the keyboard has to reach them (WCAG 2.1.1).
fn policy() -> String {
    Manifest::parse(MANIFEST)
        .map_or_default(|manifest| design_system_privacy::body(&manifest))
        .replace(
            r#"<div class="table-wrap">"#,
            r#"<div class="table-wrap" tabindex="0">"#,
        )
}

#[component]
pub fn Privacy() -> Element {
    let html = use_hook(policy);
    rsx! { div { class: "cued-privacy", dangerous_inner_html: "{html}" } }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{html, text};

    #[test]
    fn cued_016_the_privacy_page_says_what_the_title_sources_get() {
        let page = text(&html(|| rsx! { Privacy {} }));
        assert!(page.contains("Privacy at Cued"), "{page}");
        for words in ["TVmaze", "Wikidata", "never who asked", "Auth0"] {
            assert!(page.contains(words), "{words}");
        }
    }
}
