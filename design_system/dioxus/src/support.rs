//! How people can support an app, the same way in every jimhillr app
//! ([revenue plan](../../../cost/docs/plans/2026-11-revenue-402.md), phase 2,
//! [decision 0012](../../../standards/docs/decisions/0012-revenue-and-http-402.md)).
//!
//! ```ignore
//! use design_system_dioxus::{RunwayBar, SiteFooter, Support, SupportNote};
//!
//! let support = Support::new("Bear Down");
//! rsx! {
//!     RunwayBar { app_on: RUNWAY_BAR, support: support.clone() }
//!     SiteFooter { app: "Bear Down", links: vec![], SupportNote { support } }
//! }
//! ```
//!
//! The user-trust rules (standards/docs/user-trust.md) shape every word:
//! the app is never locked or slowed for not paying, nothing here loads a
//! third-party script or stores anything, there are no countdowns or guilt
//! lines, and we say plainly that gifts aren't tax-deductible. A sponsor
//! link only appears once a real sponsor page exists; until then the note
//! says we don't take money yet.

use dioxus::prelude::*;

/// Where every app serves its own "where the money goes" page, on its own
/// origin and prerendered at build time (Jim, 2026-12-05: applications
/// never link to GitHub). It says in plain words that the app is free and
/// its money goes only to the app, never the internal money docs; the
/// public ledger page joins it when it ships (revenue phase 3).
pub const MONEY_PATH: &str = "/money";

/// Said wherever we ask for money (decision 0012: we are not a charity).
pub const NOT_DEDUCTIBLE: &str =
    "Gifts aren't tax-deductible: jimhillr is a person, not a charity.";

/// The words on the ledger link.
pub const LEDGER_LABEL: &str = "See where the money goes";

/// Where an app sends people who want to support it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Support {
    /// The app's name, as people see it.
    pub app: String,
    /// The sponsor page on the app's own sponsorship portal, once it
    /// exists (cost/docs/plans/2026-12-sponsorship-portal.md); never a
    /// forge, since apps never link to GitHub. `None` means we don't take
    /// money yet, and nothing asks for it.
    pub sponsor_url: Option<String>,
    /// The app's "where the money goes" page ([`MONEY_PATH`] by default).
    pub ledger_url: String,
}

impl Support {
    /// An app that doesn't take money yet, pointing at its own money page.
    #[must_use]
    pub fn new(app: impl Into<String>) -> Self {
        Support {
            app: app.into(),
            sponsor_url: None,
            ledger_url: MONEY_PATH.to_string(),
        }
    }

    /// The same, with a sponsor page. A blank or non-HTTPS address is
    /// ignored, so a bad setting shows no link rather than a broken one.
    #[must_use]
    pub fn with_sponsor(mut self, url: Option<&str>) -> Self {
        self.sponsor_url = url
            .map(str::trim)
            .filter(|u| u.starts_with("https://"))
            .map(str::to_string);
        self
    }

    /// The first line of the note: what the app costs the person (nothing)
    /// and what it never does.
    #[must_use]
    pub fn promise(&self) -> String {
        format!(
            "{} is free and stays free. It has no ads, and we never sell or share anything about you.",
            self.app
        )
    }

    /// The words on the sponsor link: "Sponsor Bear Down".
    #[must_use]
    pub fn sponsor_label(&self) -> String {
        format!("Sponsor {}", self.app)
    }

    /// The second line: how to help, or that we don't take money yet.
    #[must_use]
    pub fn ask(&self) -> String {
        if self.sponsor_url.is_some() {
            format!(
                "If {} helps you, sponsoring it pays for its hosting and its development. Paying unlocks nothing and skipping it locks nothing.",
                self.app
            )
        } else {
            "We don't take money yet. If we ever do, paying will never be needed to use it."
                .to_string()
        }
    }
}

/// The support note for the app's footer: a closed `<details>` that opens
/// to the promise, the ask, the sponsor link (when there is one), the
/// ledger link and the tax line. Pass it to `SiteFooter` as a child.
#[component]
pub fn SupportNote(support: Support) -> Element {
    let promise = support.promise();
    let label = support.sponsor_label();
    let ask = support.ask();
    rsx! {
        details { id: "support", class: "ds-support",
            summary { "Support {support.app}" }
            p { "{promise}" }
            p { "{ask}" }
            ul { class: "ds-support-links",
                if let Some(url) = &support.sponsor_url {
                    li { a { href: "{url}", rel: "noopener", "{label}" } }
                }
                li { a { href: "{support.ledger_url}", rel: "noopener", {LEDGER_LABEL} } }
            }
            if support.sponsor_url.is_some() {
                p { class: "ds-support-fine", {NOT_DEDUCTIBLE} }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sponsored() -> Support {
        Support::new("Bear Down").with_sponsor(Some("https://sponsor.example.com/bear-down"))
    }

    #[test]
    fn no_sponsor_page_means_no_ask() {
        let s = Support::new("Bear Down");
        assert!(s.sponsor_url.is_none());
        assert!(s.ask().contains("don't take money yet"));
        // Apps never link to or name GitHub as a way to pay (AGENTS.md).
        assert!(!s.ask().contains("GitHub"));
        assert_eq!(sponsored().sponsor_label(), "Sponsor Bear Down");
    }

    #[test]
    fn the_money_link_stays_on_the_apps_own_origin() {
        assert_eq!(Support::new("A").ledger_url, "/money");
        assert!(!sponsored().ledger_url.contains("github"));
    }

    #[test]
    fn only_https_sponsor_pages_count() {
        let s = Support::new("A").with_sponsor(Some("http://example.com"));
        assert!(s.sponsor_url.is_none());
        let s = Support::new("A").with_sponsor(Some("  "));
        assert!(s.sponsor_url.is_none());
        assert_eq!(
            sponsored().sponsor_url.as_deref(),
            Some("https://sponsor.example.com/bear-down")
        );
    }

    #[test]
    fn every_ask_says_it_stays_free() {
        let s = sponsored();
        assert!(s.promise().contains("stays free"));
        assert!(s.ask().contains("locks nothing"));
    }

    #[test]
    fn no_guilt_or_urgency_words() {
        let s = sponsored();
        let all = [s.promise(), s.ask(), NOT_DEDUCTIBLE.to_string()];
        for text in all {
            let lower = text.to_lowercase();
            for word in ["only", "hurry", "last chance", "before it's gone", "!"] {
                assert!(!lower.contains(word), "{word:?} in {text:?}");
            }
        }
    }
}
