//! The portal's pages, as plain HTML with no JavaScript and no third-party
//! anything. Customer words only (AGENTS.md: money pages are
//! customer-facing; apps never link to GitHub). Every value from a file or
//! a request goes through [`escape`].
//!
//! The look is the design system's: `tokens.css` and `base.css` with the
//! jimhillr theme, the marketing site's sunrise, cards and tiles. An app's
//! own pages wear that app's theme and icon (its `theme` in `apps.toml`),
//! so someone who follows "Sponsor" out of an app lands somewhere that
//! looks like the app.

mod privacy;

use std::fmt::Write as _;

use pay_core::{Cadence, Money, Placement};

use crate::catalog::{App, Catalog};
use crate::go::{Choice, Field, FormError, PRESETS, Picked};
use crate::html::escape;

pub use privacy::{CONTACT, privacy};

/// Whether the form can take a payment now, and the amounts it allows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Open {
    /// A seat is on and its key is set.
    pub taking_payments: bool,
    pub min_cents: i64,
    pub max_cents: i64,
}

/// Whose look a page wears: the jimhillr marketing theme, or one app's.
#[derive(Debug, Clone, Copy)]
enum Look<'a> {
    Jimhillr,
    App(&'a App),
}

impl Look<'_> {
    fn theme(self) -> String {
        match self {
            Self::Jimhillr => "jimhillr".to_owned(),
            Self::App(app) => escape(&app.theme),
        }
    }

    /// The icon in the header, beside the name it belongs to.
    fn icon(self) -> String {
        match self {
            Self::Jimhillr => "/icons/jimhillr.svg".to_owned(),
            Self::App(app) => escape(&app.icon()),
        }
    }

    /// The browser tab's icon: the portal's own, or the app's on its pages.
    fn tab_icon(self) -> String {
        match self {
            Self::Jimhillr => "/favicon.svg".to_owned(),
            Self::App(_) => self.icon(),
        }
    }

    /// The header's brand: the icon and name, linking home.
    fn brand(self) -> String {
        let (href, name) = match self {
            Self::Jimhillr => ("/".to_owned(), "jimhillr".to_owned()),
            Self::App(app) => (escape(&app.url), escape(&app.name)),
        };
        format!(
            r#"<a class="brand" href="{href}"><img src="{icon}" alt="" width="32" height="32"><span>{name}</span></a>"#,
            icon = self.icon()
        )
    }

    fn sheets(self) -> String {
        let mut out = String::from(
            "<link rel=\"stylesheet\" href=\"/tokens.css\">\n<link rel=\"stylesheet\" href=\"/base.css\">\n",
        );
        if let Self::App(app) = self
            && let Some(sheet) = app.theme_sheet()
        {
            let _ = writeln!(out, "<link rel=\"stylesheet\" href=\"{}\">", escape(&sheet));
        }
        out.push_str("<link rel=\"stylesheet\" href=\"/style.css\">");
        out
    }
}

/// Where and when the portal is answering.
#[derive(Debug, Clone, Copy)]
pub struct Site<'a> {
    /// Its own address, such as `https://sponsor.jimhillr.com`.
    pub origin: &'a str,
    /// The year now, for the copyright line (COPY-103).
    pub year: i64,
}

/// A page's title and description, for its head.
struct Meta<'a> {
    title: &'a str,
    description: &'a str,
}

fn page(site: Site<'_>, path: &str, meta: &Meta<'_>, look: Look, main: &str) -> String {
    let origin = escape(site.origin.trim_end_matches('/'));
    let copyright = design_system_copyright::html(site.year);
    let path = escape(path);
    let title = escape(meta.title);
    let description = escape(meta.description);
    let theme = look.theme();
    let icon = look.tab_icon();
    let sheets = look.sheets();
    let brand = look.brand();
    format!(
        r#"<!doctype html>
<html lang="en-US" data-theme="{theme}">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{title}</title>
<meta name="description" content="{description}">
<link rel="canonical" href="{origin}{path}">
<meta property="og:title" content="{title}">
<meta property="og:description" content="{description}">
<meta property="og:url" content="{origin}{path}">
<meta property="og:type" content="website">
<link rel="icon" href="{icon}" type="image/svg+xml">
<link rel="apple-touch-icon" href="/apple-touch-icon.png">
{sheets}
</head>
<body>
<header class="site-header"><nav aria-label="Site">{brand}<a class="all-apps" href="/">All apps</a></nav></header>
<main>
{main}
</main>
<footer class="site-footer">
<p class="thanks-line">Every one of our apps is free. Sponsors are why.</p>
<p class="fine">No cookies, no trackers and no JavaScript on this page. <a href="/">Every app you can sponsor</a> <span aria-hidden="true">·</span> <a href="/privacy">Privacy</a></p>
<p class="fine">{copyright}</p>
</footer>
</body>
</html>
"#
    )
}

/// The promise every app page makes, in the same words.
fn promise(name: &str) -> String {
    let name = escape(name);
    format!(
        "{name} is free, and it stays free. Sponsoring it unlocks nothing, and skipping it locks nothing."
    )
}

/// The plain facts on every page with a form, as the marketing site's
/// numbered tiles.
const FACTS: &str = r#"<section class="page facts" aria-labelledby="facts"><div class="wrap">
<div class="section-head"><h2 id="facts">The plain facts</h2><p>Where your money goes, and what we do and don't know about you.</p></div>
<ol class="tiles">
<li class="ds-tile"><span class="ds-tile-number" aria-hidden="true">1</span><h3>Safe checkout</h3><p>You pay on Stripe's secure page. We never see your card.</p></li>
<li class="ds-tile"><span class="ds-tile-number" aria-hidden="true">2</span><h3>Hosting and upkeep</h3><p>Until the apps pay for themselves, their maker covers their costs and is paid back from sponsorships.</p></li>
<li class="ds-tile"><span class="ds-tile-number" aria-hidden="true">3</span><h3>1% for the Planet</h3><p>1% of what comes in goes to 1% for the Planet, and 1% to the maker as salary.</p></li>
<li class="ds-tile"><span class="ds-tile-number" aria-hidden="true">4</span><h3>A person, not a charity</h3><p>Sponsorships aren't tax-deductible: we're a person, not a charity.</p></li>
<li class="ds-tile"><span class="ds-tile-number" aria-hidden="true">5</span><h3>No tracking</h3><p>We count visits and sponsorships by app and by which link brought you, with no cookies and nothing that identifies you.</p></li>
</ol>
</div></section>"#;

/// The top of an app's page: its icon and theme colors behind a headline.
fn app_hero(app: &App, eyebrow: &str, headline: &str, lede: &str) -> String {
    format!(
        r#"<section class="ds-band app-hero">
<div class="hero-inner">
<img class="ds-app-icon" src="{icon}" alt="" width="64" height="64">
<div>
<p class="ds-eyebrow eyebrow">{eyebrow}</p>
<h1 class="ds-display">{headline}</h1>
<p class="lede">{lede}</p>
</div>
</div>
</section>"#,
        icon = escape(&app.icon()),
    )
}

/// `/`: every app that takes sponsorship. Its links keep the `from=` tag
/// that brought the person here.
#[must_use]
pub fn index(site: Site<'_>, catalog: &Catalog, placement: Placement) -> String {
    let from = escape(placement.tag());
    let mut list = String::new();
    for app in &catalog.apps {
        let _ = writeln!(
            list,
            r#"<li class="ds-card"><div class="card-top"><img class="ds-app-icon" src="{icon}" alt="" width="64" height="64" loading="lazy"><h3><a href="/{id}?from={from}">{name}</a></h3></div><p>{blurb}</p><div class="card-actions"><a class="ds-btn" data-kind="sponsor" data-size="sm" href="/{id}?from={from}">Sponsor {name}</a></div></li>"#,
            icon = escape(&app.icon()),
            id = escape(app.id.as_str()),
            name = escape(&app.name),
            blurb = escape(&app.blurb),
        );
    }
    let main = format!(
        r##"<section class="ds-sunrise">
<div class="wrap">
<p class="ds-eyebrow eyebrow">Free apps, kept free by sponsors</p>
<h1 class="ds-display">Sponsor our apps</h1>
<p class="lede">Our apps are free, and they stay free. A sponsorship supports the whole suite of apps: their hosting, their upkeep and new features.</p>
<div class="actions"><a href="#apps" class="ds-btn" data-tone="sun">Choose an app</a></div>
</div>
</section>
<section id="apps" class="page"><div class="wrap">
<div class="section-head"><h2>Which app brought you here?</h2><p>Pick it so we can see what brings people to us. Your sponsorship still supports every app.</p></div>
<ul class="ds-grid">
{list}</ul>
</div></section>
{FACTS}"##
    );
    page(
        site,
        "/",
        &Meta {
            title: "Sponsor our apps",
            description: "Our apps are free. A sponsorship supports the whole suite of apps.",
        },
        Look::Jimhillr,
        &main,
    )
}

/// `/<app>`: the app's sponsor page, in the app's own look, with the form
/// when it is open. A sent form with a mistake comes back as it was sent,
/// with the reason.
#[must_use]
pub fn app(
    site: Site<'_>,
    app: &App,
    placement: Placement,
    open: Open,
    error: Option<&FormError>,
) -> String {
    let name = escape(&app.name);
    let id = escape(app.id.as_str());
    let mut main = app_hero(
        app,
        &format!("Sponsor {name}"),
        &format!("Love {name}? Help keep it free."),
        &format!("{} {}", escape(&app.blurb), promise(&app.name)),
    );
    let _ = write!(
        main,
        "\n<section class=\"page\">\n<div class=\"ds-card sponsor-card\">\n<h2>Choose your sponsorship</h2>\n<p>Your sponsorship supports all of our free apps, {name} included: their hosting and their development.</p>\n"
    );
    if open.taking_payments {
        if let Some(error) = error {
            let _ = writeln!(
                main,
                "<p class=\"error\" id=\"form-error\" role=\"alert\">{}</p>",
                escape(&error.why)
            );
        }
        main.push_str(&form(app, placement, open, error));
    } else {
        let _ = writeln!(
            main,
            "<p class=\"soon\"><span class=\"ds-pill\" data-tone=\"neutral\">Coming soon</span> Sponsorship for {name} opens soon. Thank you for wanting to help.</p>"
        );
    }
    main.push_str("</div>\n</section>\n");
    main.push_str(FACTS);
    let _ = write!(
        main,
        "\n<section class=\"page back\"><div class=\"wrap\"><a class=\"ds-btn\" data-tone=\"ghost\" href=\"{url}\">Back to {name}</a></div></section>",
        url = escape(&app.url)
    );
    page(
        site,
        &format!("/{id}"),
        &Meta {
            title: &format!("Sponsor {}", app.name),
            description: &format!(
                "{} is free. A sponsorship supports it and the rest of our free apps.",
                app.name
            ),
        },
        Look::App(app),
        &main,
    )
}

fn checked(yes: bool) -> &'static str {
    if yes { " checked" } else { "" }
}

fn form(app: &App, placement: Placement, open: Open, error: Option<&FormError>) -> String {
    let picked = error.map_or_else(Picked::default, |e| e.picked.clone());
    // Ties the field with the mistake to the reason, for screen readers.
    let wrong = |field| {
        if error.is_some_and(|e| e.field == field) {
            r#" aria-invalid="true" aria-describedby="form-error""#
        } else {
            ""
        }
    };
    let mut amounts = String::new();
    for cents in PRESETS {
        let checked = checked(picked.amount == Some(Choice::Preset(cents)));
        let label = Money::usd(cents).display().replace(".00", "");
        let _ = writeln!(
            amounts,
            "<label class=\"choice\"><input type=\"radio\" name=\"amount\" value=\"{cents}\"{checked}> {label}</label>"
        );
    }
    let min = Money::usd(open.min_cents).display().replace(".00", "");
    format!(
        r#"<form method="post" action="/go">
<input type="hidden" name="app" value="{id}">
<input type="hidden" name="from" value="{from}">
<fieldset role="radiogroup"{amount_wrong}><legend>Amount</legend>
<div class="choices">
{amounts}<label class="choice other"><input type="radio" name="amount" value="other"{other_checked}> Other: $<input type="text" name="other" value="{other}" inputmode="decimal" size="6" aria-label="Other amount in dollars"{other_wrong}></label>
</div>
<p class="hint">From {min}.</p>
</fieldset>
<fieldset role="radiogroup"{cadence_wrong}><legend>How often</legend>
<div class="choices">
<label class="choice"><input type="radio" name="cadence" value="once"{once}> One time</label>
<label class="choice"><input type="radio" name="cadence" value="monthly"{monthly}> Every month</label>
</div>
<p class="hint">Cancel a monthly sponsorship any time from your receipt.</p>
</fieldset>
<button type="submit" class="ds-btn" data-kind="sponsor" data-size="lg">Sponsor {name} on Stripe</button>
</form>
"#,
        id = escape(app.id.as_str()),
        from = escape(placement.tag()),
        name = escape(&app.name),
        amount_wrong = wrong(Field::Amount),
        other_wrong = wrong(Field::Other),
        cadence_wrong = wrong(Field::Cadence),
        other_checked = checked(picked.amount == Some(Choice::Other)),
        other = escape(&picked.other),
        once = checked(picked.cadence == Some(Cadence::Once)),
        monthly = checked(picked.cadence == Some(Cadence::Monthly)),
    )
}

/// `/<app>/thanks`: after checkout. No upsell, no share buttons.
#[must_use]
pub fn thanks(site: Site<'_>, app: &App) -> String {
    let name = escape(&app.name);
    let mut main = app_hero(
        app,
        "Sponsorship received",
        "Thank you!",
        &format!("Your sponsorship supports {name} and the rest of our free apps."),
    );
    let _ = write!(
        main,
        "\n<section class=\"page\">\n<div class=\"ds-card sponsor-card\">\n<p>Stripe emails your receipt. A monthly sponsorship can be changed or cancelled from the link in that email.</p>\n<p><a class=\"ds-btn\" href=\"{url}\">Back to {name}</a></p>\n</div>\n</section>",
        url = escape(&app.url)
    );
    page(
        site,
        &format!("/{}/thanks", app.id),
        &Meta {
            title: &format!("Thank you for sponsoring {}", app.name),
            description: "Thank you for your sponsorship.",
        },
        Look::App(app),
        &main,
    )
}

/// Any path we don't serve.
#[must_use]
pub fn not_found(site: Site<'_>) -> String {
    page(
        site,
        "/",
        &Meta {
            title: "Not found",
            description: "This page doesn't exist.",
        },
        Look::Jimhillr,
        "<section class=\"ds-sunrise\"><div class=\"wrap\">\n<h1 class=\"ds-display\">Not found</h1>\n<p class=\"lede\">There's no page here.</p>\n<div class=\"actions\"><a class=\"ds-btn\" data-tone=\"sun\" href=\"/\">See every app you can sponsor</a></div>\n</div></section>",
    )
}

/// When the seat can't start a checkout right now.
#[must_use]
pub fn unavailable(site: Site<'_>, app: &App) -> String {
    let name = escape(&app.name);
    let mut main = app_hero(
        app,
        &format!("Sponsor {name}"),
        "Please try again soon",
        "We couldn't open the payment page just now, and nothing was charged.",
    );
    let _ = write!(
        main,
        "\n<section class=\"page back\"><div class=\"wrap\"><a class=\"ds-btn\" href=\"/{id}\">Back to sponsoring {name}</a></div></section>",
        id = escape(app.id.as_str())
    );
    page(
        site,
        &format!("/{}", app.id),
        &Meta {
            title: "Please try again soon",
            description: "Nothing was charged.",
        },
        Look::App(app),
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
    let _ = writeln!(
        out,
        "\n## Privacy\n\n- [Privacy]({origin}/privacy): what this site keeps, what Stripe keeps, for how long, and how to have it deleted"
    );
    out
}

/// `/sitemap.xml` (WEB-105): every page search engines may list, and not the
/// thank-you pages. `deployed_at` is the deploy's time, when a deploy set it.
#[must_use]
pub fn sitemap(origin: &str, catalog: &Catalog, deployed_at: Option<&str>) -> String {
    let origin = escape(origin.trim_end_matches('/'));
    let lastmod = deployed_at.map_or_else(String::new, |at| {
        format!("<lastmod>{}</lastmod>", escape(at))
    });
    let mut out = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n",
    );
    let apps = catalog.apps.iter().map(|app| app.id.as_str());
    for path in std::iter::once("").chain(apps).chain(["privacy"]) {
        let _ = writeln!(out, "<url><loc>{origin}/{path}</loc>{lastmod}</url>");
    }
    out.push_str("</urlset>\n");
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::go::{self, GoError};

    const ORIGIN: &str = "https://sponsor.example";
    const SITE: Site<'static> = Site {
        origin: ORIGIN,
        year: 2027,
    };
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

    /// The page `POST /go` answers a form with a mistake in it.
    fn sent_back(body: &str) -> Result<String, String> {
        match go::parse(body, &Catalog::committed()?, pay_core::Limits::default()) {
            Err(GoError::Form(e)) => Ok(app(SITE, &e.app, e.placement, OPEN, Some(&e))),
            other => Err(format!("expected a form error, got {other:?}")),
        }
    }

    const WRONG: &str = r#" aria-invalid="true" aria-describedby="form-error""#;

    #[test]
    fn a_form_with_a_mistake_comes_back_as_it_was_sent() -> Result<(), String> {
        for typed in ["2", "5000", "abc"] {
            let html = sent_back(&format!(
                "app=bear-down&amount=other&other={typed}&cadence=monthly"
            ))?;
            assert!(html.contains(r#"value="other" checked>"#), "{typed}");
            assert!(html.contains(r#"value="monthly" checked>"#), "{typed}");
            assert_eq!(html.matches(" checked>").count(), 2, "{typed}");
            assert!(html.contains(&format!(
                r#"name="other" value="{typed}" inputmode="decimal" size="6" aria-label="Other amount in dollars"{WRONG}>"#
            )));
            assert!(html.contains(r#"<p class="error" id="form-error" role="alert">"#));
            assert_eq!(html.matches(WRONG).count(), 1, "{typed}");
        }
        Ok(())
    }

    #[test]
    fn a_missing_pick_is_marked_and_not_filled_in() -> Result<(), String> {
        let html = sent_back("app=bear-down&amount=2500")?;
        assert!(html.contains(r#"value="2500" checked>"#));
        assert_eq!(html.matches(" checked>").count(), 1);
        assert!(html.contains(&format!("{WRONG}><legend>How often")));
        let html = sent_back("app=bear-down&cadence=monthly")?;
        assert!(html.contains(r#"value="monthly" checked>"#));
        assert_eq!(html.matches(" checked>").count(), 1);
        assert!(html.contains(&format!("{WRONG}><legend>Amount")));
        Ok(())
    }

    #[test]
    fn a_typed_amount_with_a_preset_comes_back_with_other_picked() -> Result<(), String> {
        let html = sent_back("app=bear-down&amount=1000&other=75&cadence=monthly")?;
        assert!(html.contains("Which amount did you mean?"));
        assert!(html.contains(r#"value="other" checked>"#));
        assert!(html.contains(r#"name="other" value="75""#));
        assert!(html.contains(r#"value="monthly" checked>"#));
        assert!(!html.contains(r#"value="1000" checked>"#));
        Ok(())
    }

    #[test]
    fn the_app_page_carries_the_link_tag_into_the_form() -> Result<(), String> {
        let html = app(SITE, &bear_down()?, Placement::MoneyPage, OPEN, None);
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
        let form_error = |app: &App| FormError {
            app: app.clone(),
            placement: Placement::Direct,
            picked: Picked::default(),
            field: Field::Amount,
            why: "x".to_owned(),
        };
        let mut pages = vec![
            index(SITE, &catalog, Placement::Banner),
            not_found(SITE),
            privacy(SITE, &crate::privacy::Manifest::committed()?),
            llms_txt(ORIGIN, &catalog),
        ];
        for a in &catalog.apps {
            pages.push(app(SITE, a, Placement::Direct, OPEN, Some(&form_error(a))));
            pages.push(thanks(SITE, a));
            pages.push(unavailable(SITE, a));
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
    fn app_pages_wear_the_app_look_and_the_index_wears_jimhillr() -> Result<(), String> {
        let catalog = Catalog::committed()?;
        let home = index(SITE, &catalog, Placement::Banner);
        assert!(home.contains(r#"data-theme="jimhillr""#));
        assert!(home.contains("ds-sunrise"));
        assert!(home.contains(r#"href="/bear-down?from=banner""#));
        assert!(!home.contains("/themes/"));
        let bears = app(SITE, &bear_down()?, Placement::Footer, OPEN, None);
        assert!(bears.contains(r#"data-theme="bears""#));
        assert!(bears.contains(r#"<link rel="stylesheet" href="/themes/bear-down.css">"#));
        assert!(bears.contains(r#"src="/icons/bear-down.svg""#));
        let cookbook = catalog.find("cookbook").ok_or("no cookbook")?;
        let page = app(SITE, cookbook, Placement::Footer, OPEN, None);
        assert!(page.contains(r#"data-theme="earthy""#));
        assert!(!page.contains("/themes/"), "earthy is in tokens.css");
        for sheet in ["/tokens.css", "/base.css", "/style.css"] {
            assert!(page.contains(&format!(r#"href="{sheet}""#)));
        }
        Ok(())
    }

    #[test]
    fn closed_seats_show_no_form() -> Result<(), String> {
        let closed = Open {
            taking_payments: false,
            ..OPEN
        };
        let html = app(SITE, &bear_down()?, Placement::Direct, closed, None);
        assert!(!html.contains("<form"));
        assert!(html.contains("opens soon"));
        Ok(())
    }

    #[test]
    fn errors_are_escaped() -> Result<(), String> {
        // The typed amount shows twice: in the reason and in the box.
        let html = sent_back("app=bear-down&amount=1000&other=%22%3E%3Cb%3E&cadence=once")?;
        assert_eq!(html.matches("&quot;&gt;&lt;b&gt;").count(), 2);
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
