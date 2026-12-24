//! The runway bar as plain HTML, for pages without Dioxus or JavaScript.
//! `design_system/css/health.css` (in `base.css`) styles it.

use crate::bar::{BAR_CLASS, MONEY_LABEL, SPONSOR_LABEL, Showing};

/// Whose bar it is and where its links go, all on our own origins.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BarLinks<'a> {
    /// The app's name, as people see it.
    pub app: &'a str,
    /// The app's own money page, such as `/money`.
    pub money: &'a str,
    /// The sponsor portal, once it takes money.
    pub sponsor: Option<&'a str>,
}

/// The bar as a `<details>`: pressing the strip opens the explainer and
/// pressing it again closes it, with no script. Put it first inside the
/// page's header. The level is the one at build time, so rebuild the page
/// daily. Leave it out unless [`crate::bar_shows`].
#[must_use]
pub fn bar_html(links: &BarLinks<'_>, showing: Showing) -> String {
    let app = links.app;
    let sponsor = links.sponsor.map_or_else(String::new, |url| {
        format!("<li><a href=\"{}\">{SPONSOR_LABEL}</a></li>", escape(url))
    });
    let promise = showing
        .promise(links.sponsor.is_some())
        .map_or_else(String::new, |p| format!("<p>{}</p>", escape(p)));
    let name = escape(&showing.name(app));
    format!(
        "<details class=\"{BAR_CLASS}\" data-level=\"{level}\"><summary class=\"ds-runway-bar\" aria-label=\"{name}\" title=\"{name}\"><span class=\"ds-runway-label\">{label}</span></summary><div class=\"ds-runway-note\"><p>{lead}</p>{promise}<ul class=\"ds-runway-links\"><li><a href=\"{money}\">{MONEY_LABEL}</a></li>{sponsor}</ul></div></details>",
        level = showing.level().as_str(),
        label = showing.label(),
        lead = escape(&showing.lead(app)),
        money = escape(links.money),
    )
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

#[cfg(test)]
mod tests {
    use super::{BarLinks, bar_html};
    use crate::{Cause, Showing};

    const LINKS: BarLinks<'static> = BarLinks {
        app: "Bear Down",
        money: "/money",
        sponsor: None,
    };

    #[test]
    fn the_strip_opens_the_explainer_without_a_script() {
        let html = bar_html(&LINKS, Showing::Critical(Some(Cause::Money)));
        assert!(html.starts_with("<details class=\"ds-runway\" data-level=\"critical\"><summary"));
        assert!(
            html.contains(
                "aria-label=\"Bear Down health: Paid for by its maker. What this means\""
            )
        );
        assert!(html.contains("<a href=\"/money\">Where the money goes</a>"));
        assert!(!html.contains("Sponsor</a>"), "no portal, no ask: {html}");
        assert!(!html.contains("<script") && !html.contains("onclick"));
    }

    #[test]
    fn a_sponsor_link_shows_once_there_is_one() {
        let links = BarLinks {
            sponsor: Some("https://sponsor.example.com/a?x=1&y=2"),
            ..LINKS
        };
        let html = bar_html(&links, Showing::Good { sponsored: true });
        assert!(
            html.contains("<a href=\"https://sponsor.example.com/a?x=1&amp;y=2\">Sponsor</a>"),
            "{html}"
        );
    }

    #[test]
    fn the_apps_name_is_escaped() {
        let links = BarLinks {
            app: "<b>\"A\"</b>",
            ..LINKS
        };
        let html = bar_html(&links, Showing::Unknown);
        assert!(!html.contains("<b>"), "{html}");
        assert!(html.contains("&lt;b&gt;&quot;A&quot;&lt;/b&gt;"), "{html}");
    }
}
