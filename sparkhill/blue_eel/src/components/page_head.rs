//! Puts a page's title and description (WEB-101) in its head. The words
//! are in the page's entry in `../site_pages.rs`.

use dioxus::document::eval;
use dioxus::prelude::*;

pub use crate::site_pages::*;

/// Sets the page's title and description. The description replaces the
/// one in index.html, so the page never has two.
#[component]
pub fn PageHead(head: Head) -> Element {
    use_effect(move || {
        eval(&crate::device::call("page.description", head.description));
    });
    rsx! {
        document::Title { "{head.title}" }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_page_has_its_own_title_and_description() {
        for Page { head, .. } in ALL {
            assert!(head.title.chars().count() <= 60, "{}", head.title);
            assert!(head.title.contains("Blue Eel"), "{}", head.title);
            let length = head.description.chars().count();
            assert!(
                (70..=160).contains(&length),
                "{length}: {}",
                head.description
            );
        }
        for (i, a) in ALL.iter().enumerate() {
            for b in &ALL[i + 1..] {
                assert_ne!(a.head.title, b.head.title);
                assert_ne!(a.head.description, b.head.description);
            }
        }
    }

    #[test]
    fn index_html_and_the_manifest_describe_the_app() {
        let index = include_str!("../../index.html");
        assert!(index.contains(&format!("content=\"{}\"", HOME.head.description)));
        let manifest = include_str!("../../public/assets/manifest.webmanifest");
        assert!(manifest.contains(&format!("\"description\": \"{}\"", HOME.head.description)));
        let dioxus = include_str!("../../Dioxus.toml");
        assert!(dioxus.contains(&format!("title = \"{}\"", HOME.head.title)));
    }
}
