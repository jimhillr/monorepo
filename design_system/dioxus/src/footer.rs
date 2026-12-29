//! The standard site footer: the same few links at the bottom of every
//! jimhillr app (Jim, 2026-12-05: "a more standard footer with about,
//! privacy etc.. we should probably build a standard footer in our design
//! system").
//!
//! ```ignore
//! use design_system_dioxus::{FooterLink, SiteFooter};
//!
//! rsx! {
//!     SiteFooter {
//!         app: "Bear Down",
//!         links: vec![
//!             FooterLink::about(),
//!             FooterLink::privacy("/privacy"),
//!         ],
//!     }
//! }
//! ```
//!
//! Appearance is not here: the scheme follows the device (or a one-tap
//! toggle in the header) and accessible mode follows the device's contrast
//! setting, so the footer holds only links and the copyright line.

use crate::Copyright;
use design_system_i18n::{Label, msg, tr, use_i18n};
use dioxus::prelude::*;

/// Where every app's "About" goes: the jimhillr site, which says who we
/// are and lists the whole app suite (Jim, 2026-12-13: "All the about
/// links in every apps footer should link to www.jimhillr.com").
pub const ABOUT_URL: &str = "https://www.jimhillr.com";

/// One link in the footer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FooterLink {
    /// The words shown.
    pub label: Label,
    /// Where it goes.
    pub href: String,
}

impl FooterLink {
    /// A link with any label.
    #[must_use]
    pub fn new(label: impl Into<Label>, href: impl Into<String>) -> Self {
        FooterLink {
            label: label.into(),
            href: href.into(),
        }
    }

    /// "About": the jimhillr site ([`ABOUT_URL`]), the same for every app.
    #[must_use]
    pub fn about() -> Self {
        FooterLink::new(msg::DS_FOOTER_ABOUT, ABOUT_URL)
    }

    /// "Privacy": what the app stores and sends, and why. Every app has one
    /// (decision 0001, point 9).
    #[must_use]
    pub fn privacy(href: impl Into<String>) -> Self {
        FooterLink::new(msg::DS_FOOTER_PRIVACY, href)
    }

    /// "Help": the app's user guide or support.
    #[must_use]
    pub fn help(href: impl Into<String>) -> Self {
        FooterLink::new(msg::DS_FOOTER_HELP, href)
    }

    /// "Source": the app's code.
    #[must_use]
    pub fn source(href: impl Into<String>) -> Self {
        FooterLink::new(msg::DS_FOOTER_SOURCE, href)
    }

    /// Whether the link leaves the site, so it opens with `rel="noopener"`.
    fn external(&self) -> bool {
        self.href.starts_with("http://") || self.href.starts_with("https://")
    }
}

/// The footer: the app's links in a labelled list, then "{app} by
/// jimhillr" and the [`Copyright`] line. Anything the app passes as children
/// (such as when its data was updated) goes above the links.
#[component]
pub fn SiteFooter(
    app: String,
    links: Vec<FooterLink>,
    #[props(default)] children: Element,
) -> Element {
    let i18n = use_i18n();
    let by = tr!(msg::DS_FOOTER_BY, app = app.as_str());
    rsx! {
        footer { class: "ds-site-footer",
            {children}
            nav { aria_label: "{app}",
                ul { class: "ds-site-footer-links",
                    for link in links {
                        li { key: "{link.href}",
                            if link.external() {
                                a { href: "{link.href}", rel: "noopener", {link.label.text(&i18n)} }
                            } else {
                                a { href: "{link.href}", {link.label.text(&i18n)} }
                            }
                        }
                    }
                }
            }
            p { class: "ds-site-footer-by",
                {by}
                " · "
                Copyright {}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use design_system_i18n::I18n;

    fn words(link: &FooterLink) -> String {
        link.label.text(&I18n::en_us())
    }

    #[test]
    fn standard_links_have_standard_labels() {
        assert_eq!(words(&FooterLink::about()), "About");
        assert_eq!(words(&FooterLink::privacy("/privacy")), "Privacy");
        assert_eq!(words(&FooterLink::help("/h")), "Help");
        assert_eq!(words(&FooterLink::source("/s")), "Source");
    }

    #[test]
    fn about_goes_to_the_jimhillr_site() {
        assert_eq!(FooterLink::about().href, "https://www.jimhillr.com");
    }

    #[test]
    fn only_links_off_the_site_are_external() {
        assert!(FooterLink::about().external());
        assert!(!FooterLink::privacy("/privacy").external());
    }
}
