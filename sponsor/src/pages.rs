//! The portal's pages, as plain HTML with no JavaScript and no third-party
//! anything. Customer words only (AGENTS.md: money pages are
//! customer-facing; apps never link to GitHub). Every value from a file or
//! a request goes through [`escape`].

use std::fmt::Write as _;

use pay_core::{Money, Placement};

use crate::catalog::{App, Catalog};
use crate::go::{DEFAULT_CENTS, PRESETS};
use crate::html::escape;

/// Whether the form can take a payment now, and the amounts it allows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Open {
    /// A seat is on and its key is set.
    pub taking_payments: bool,
    pub min_cents: i64,
    pub max_cents: i64,
}

fn page(origin: &str, path: &str, title: &str, description: &str, main: &str) -> String {
    let origin = escape(origin.trim_end_matches('/'));
    let path = escape(path);
    let title = escape(title);
    let description = escape(description);
    format!(
        r#"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{title}</title>
<meta name="description" content="{description}">
<link rel="canonical" href="{origin}{path}">
<link rel="stylesheet" href="/style.css">
</head>
<body>
<main>
{main}
</main>
<footer><p><a href="/">All apps</a> · We use no cookies and no trackers.</p></footer>
</body>
</html>
"#
    )
}

/// The promise every page makes, in the same words.
fn promise(name: &str) -> String {
    let name = escape(name);
    format!(
        "<p class=\"promise\">{name} is free, and it stays free. Sponsoring it unlocks nothing, and skipping it locks nothing.</p>"
    )
}

/// The plain facts under every form.
const FACTS: &str = r#"<ul class="facts">
<li>You pay on Stripe's secure page. We never see your card.</li>
<li>Until the apps pay for themselves, their maker covers their costs and is paid back from sponsorships.</li>
<li>1% of what comes in goes to 1% for the Planet, and 1% to the maker as salary.</li>
<li>Sponsorships aren't tax-deductible: we're a person, not a charity.</li>
<li>We count visits and sponsorships by app and by which link brought you, with no cookies and nothing that identifies you.</li>
</ul>"#;

/// `/`: every app that takes sponsorship.
#[must_use]
pub fn index(origin: &str, catalog: &Catalog) -> String {
    let mut list = String::new();
    for app in &catalog.apps {
        let _ = writeln!(
            list,
            "<li><h2><a href=\"/{id}\">{name}</a></h2><p>{blurb}</p></li>",
            id = escape(app.id.as_str()),
            name = escape(&app.name),
            blurb = escape(&app.blurb),
        );
    }
    let main = format!(
        "<h1>Sponsor our apps</h1>\n<p class=\"promise\">Our apps are free, and they stay free. A sponsorship supports the whole suite of apps.</p>\n<ul class=\"apps\">\n{list}</ul>\n{FACTS}"
    );
    page(
        origin,
        "/",
        "Sponsor our apps",
        "Our apps are free. A sponsorship supports the whole suite of apps.",
        &main,
    )
}

/// `/<app>`: the app's sponsor page, with the form when it is open and an
/// error from a sent form when there is one.
#[must_use]
pub fn app(
    origin: &str,
    app: &App,
    placement: Placement,
    open: Open,
    error: Option<&str>,
) -> String {
    let name = escape(&app.name);
    let id = escape(app.id.as_str());
    let mut main = format!(
        "<h1>Sponsor {name}</h1>\n<p>{}</p>\n{}\n",
        escape(&app.blurb),
        promise(&app.name)
    );
    let _ = writeln!(
        main,
        "<p>Your sponsorship supports all of our free apps, {name} included: their hosting and their development.</p>"
    );
    if open.taking_payments {
        if let Some(error) = error {
            let _ = writeln!(
                main,
                "<p class=\"error\" role=\"alert\">{}</p>",
                escape(error)
            );
        }
        main.push_str(&form(app, placement, open));
    } else {
        let _ = writeln!(
            main,
            "<p class=\"soon\">Sponsorship for {name} opens soon. Thank you for wanting to help.</p>"
        );
    }
    main.push_str(FACTS);
    let _ = write!(
        main,
        "\n<p><a href=\"{url}\">Open {name}</a></p>",
        url = escape(&app.url)
    );
    page(
        origin,
        &format!("/{id}"),
        &format!("Sponsor {}", app.name),
        &format!(
            "{} is free. A sponsorship supports it and the rest of our free apps.",
            app.name
        ),
        &main,
    )
}

fn form(app: &App, placement: Placement, open: Open) -> String {
    let mut amounts = String::new();
    for cents in PRESETS {
        let checked = if cents == DEFAULT_CENTS {
            " checked"
        } else {
            ""
        };
        let label = Money::usd(cents).display().replace(".00", "");
        let _ = writeln!(
            amounts,
            "<label><input type=\"radio\" name=\"amount\" value=\"{cents}\"{checked}> {label}</label>"
        );
    }
    let min = Money::usd(open.min_cents).display().replace(".00", "");
    format!(
        r#"<form method="post" action="/go">
<input type="hidden" name="app" value="{id}">
<input type="hidden" name="from" value="{from}">
<fieldset><legend>Amount</legend>
{amounts}<label><input type="radio" name="amount" value="other"> Other: $<input type="text" name="other" inputmode="decimal" size="6" aria-label="Other amount in dollars"></label>
<p class="hint">From {min}.</p>
</fieldset>
<fieldset><legend>How often</legend>
<label><input type="radio" name="cadence" value="once" checked> One time</label>
<label><input type="radio" name="cadence" value="monthly"> Every month (cancel any time from your receipt)</label>
</fieldset>
<button type="submit">Sponsor {name} on Stripe</button>
</form>
"#,
        id = escape(app.id.as_str()),
        from = escape(placement.tag()),
        name = escape(&app.name),
    )
}

/// `/<app>/thanks`: after checkout. No upsell, no share buttons.
#[must_use]
pub fn thanks(origin: &str, app: &App) -> String {
    let name = escape(&app.name);
    let main = format!(
        "<h1>Thank you</h1>\n<p>Your sponsorship supports {name} and the rest of our free apps. Stripe emails your receipt; a monthly sponsorship can be changed or cancelled from the link in that email.</p>\n<p><a href=\"{url}\">Back to {name}</a></p>",
        url = escape(&app.url)
    );
    page(
        origin,
        &format!("/{}/thanks", app.id),
        &format!("Thank you for sponsoring {}", app.name),
        "Thank you for your sponsorship.",
        &main,
    )
}

/// Any path we don't serve.
#[must_use]
pub fn not_found(origin: &str) -> String {
    page(
        origin,
        "/",
        "Not found",
        "This page doesn't exist.",
        "<h1>Not found</h1>\n<p>There's no page here. <a href=\"/\">See every app you can sponsor.</a></p>",
    )
}

/// When the seat can't start a checkout right now.
#[must_use]
pub fn unavailable(origin: &str, app: &App) -> String {
    let name = escape(&app.name);
    let main = format!(
        "<h1>Please try again soon</h1>\n<p>We couldn't open the payment page just now, and nothing was charged. <a href=\"/{id}\">Back to sponsoring {name}</a>.</p>",
        id = escape(app.id.as_str())
    );
    page(
        origin,
        &format!("/{}", app.id),
        "Please try again soon",
        "Nothing was charged.",
        &main,
    )
}

/// `/llms.txt`: the portal for agents (WEB-2xx).
#[must_use]
pub fn llms_txt(origin: &str, catalog: &Catalog) -> String {
    let origin = origin.trim_end_matches('/');
    let mut out = String::from(
        "# Sponsor our apps\n\n> Our apps are free and stay free. A sponsorship supports the whole suite of apps; it unlocks nothing. Payments happen on Stripe's hosted checkout. Sponsorships are not tax-deductible.\n\n## Apps\n\n",
    );
    for app in &catalog.apps {
        let _ = writeln!(out, "- [{}]({origin}/{}): {}", app.name, app.id, app.blurb);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const ORIGIN: &str = "https://sponsor.example";
    const OPEN: Open = Open {
        taking_payments: true,
        min_cents: 500,
        max_cents: 100_000,
    };

    fn bear_down() -> Result<App, String> {
        Catalog::committed()?
            .find("bear-down")
            .cloned()
            .ok_or_else(|| "no bear-down".to_owned())
    }

    #[test]
    fn the_app_page_carries_the_link_tag_into_the_form() -> Result<(), String> {
        let html = app(ORIGIN, &bear_down()?, Placement::MoneyPage, OPEN, None);
        assert!(html.contains(r#"<input type="hidden" name="from" value="money-page">"#));
        assert!(html.contains(r#"<input type="hidden" name="app" value="bear-down">"#));
        assert!(html.contains(r#"value="1000" checked"#));
        assert!(html.contains("Sponsor Bear Down on Stripe"));
        assert!(html.contains("aren't tax-deductible"));
        assert!(
            html.contains(r#"<link rel="canonical" href="https://sponsor.example/bear-down">"#)
        );
        Ok(())
    }

    #[test]
    fn no_page_links_to_a_forge_or_runs_script() -> Result<(), String> {
        let catalog = Catalog::committed()?;
        let mut pages = vec![
            index(ORIGIN, &catalog),
            not_found(ORIGIN),
            llms_txt(ORIGIN, &catalog),
        ];
        for a in &catalog.apps {
            pages.push(app(ORIGIN, a, Placement::Direct, OPEN, Some("x")));
            pages.push(thanks(ORIGIN, a));
            pages.push(unavailable(ORIGIN, a));
        }
        for html in pages {
            for banned in [
                "github",
                "gitlab",
                "<script",
                "donat",
                "tip ",
                "nothing else",
                "pays only",
                "goes only",
            ] {
                assert!(!html.to_lowercase().contains(banned), "{banned} in {html}");
            }
        }
        Ok(())
    }

    #[test]
    fn closed_seats_show_no_form() -> Result<(), String> {
        let closed = Open {
            taking_payments: false,
            ..OPEN
        };
        let html = app(ORIGIN, &bear_down()?, Placement::Direct, closed, None);
        assert!(!html.contains("<form"));
        assert!(html.contains("opens soon"));
        Ok(())
    }

    #[test]
    fn errors_are_escaped() -> Result<(), String> {
        let html = app(ORIGIN, &bear_down()?, Placement::Direct, OPEN, Some("<b>"));
        assert!(html.contains("&lt;b&gt;"));
        assert!(!html.contains("<b>"));
        Ok(())
    }

    #[test]
    fn llms_txt_lists_every_app() -> Result<(), String> {
        let catalog = Catalog::committed()?;
        let text = llms_txt(ORIGIN, &catalog);
        for a in &catalog.apps {
            assert!(text.contains(&format!("{ORIGIN}/{}", a.id)));
        }
        Ok(())
    }
}
