//! The Privacy page and the footer that links to it from every page.

use design_system_dioxus::{FooterLink, PrivacyChoices, SiteFooter};
use design_system_privacy::Manifest;
use dioxus::prelude::*;

use crate::replay::{PRIVACY_HREF, PRIVACY_MANIFEST};

/// The site's name, as in `docs/privacy.toml`.
const APP: &str = "Cookbook";

/// What the builder puts around each list.
const TABLE: &str = r#"<div class="table-wrap">"#;

/// The standard privacy policy with Cookbook's own lists filled in from
/// `docs/privacy.toml` (design_system decision 0001, point 8), as HTML. The
/// builder escapes everything it takes from the file. The lists scroll
/// sideways on a phone, so the keyboard has to reach them (WCAG 2.1.1).
fn policy() -> String {
    Manifest::parse(PRIVACY_MANIFEST)
        .map(|manifest| design_system_privacy::body(&manifest))
        .unwrap_or_default()
        .replace(TABLE, r#"<div class="table-wrap" tabindex="0">"#)
}

/// `/privacy`.
#[component]
pub fn Privacy() -> Element {
    let html = use_hook(policy);
    rsx! {
        div { class: "privacy-page", dangerous_inner_html: "{html}" }
    }
}

/// The footer of every page: About, Privacy, and the visitor's answer to the
/// privacy question, to change at any time.
#[component]
pub fn Footer() -> Element {
    rsx! {
        SiteFooter {
            app: APP,
            links: vec![FooterLink::about(), FooterLink::privacy(PRIVACY_HREF)],
            details { class: "privacy-choices",
                summary { "Privacy choices" }
                PrivacyChoices {}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn render(page: fn() -> Element) -> String {
        let mut dom = VirtualDom::new(page);
        dom.rebuild_in_place();
        dioxus_ssr::render(&dom).replace("&#39;", "'")
    }

    #[test]
    fn the_privacy_page_says_what_is_recorded_and_that_it_asks_first() {
        let html = render(|| rsx! { Privacy {} });
        for words in [
            "Privacy at Cookbook",
            "a replay of your visit",
            "PostHog, in the United States",
            "privacy@jimhillr.com",
            "asks first",
        ] {
            assert!(html.contains(words), "{words}");
        }
        assert!(!html.contains("{stored}") && !html.contains("{sent}"));
        assert_eq!(
            html.matches(r#"class="table-wrap" tabindex="0""#).count(),
            3
        );
    }

    #[test]
    fn the_footer_links_to_the_privacy_page_and_holds_the_choices() {
        let html = render(|| rsx! { Footer {} });
        assert!(html.contains(r#"href="/privacy""#), "{html}");
        assert!(html.contains("Privacy choices"), "{html}");
        assert!(html.contains("ds-consent-panel"), "{html}");
    }

    #[test]
    fn the_manifest_is_cookbooks() {
        let app = Manifest::parse(PRIVACY_MANIFEST).map(|manifest| manifest.app);
        assert_eq!(app.ok().as_deref(), Some(APP));
    }
}
