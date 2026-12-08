//! Bear Down's `/money` page: where its money goes, in plain words for
//! fans, as static HTML written at build time (Jim, 2026-12-05:
//! "Applications should never link to GitHub ... it should be a customer
//! facing version that emphasizes that we are free and build user trust
//! that the money is spent on the app and nothing else").
//!
//! It reads with JavaScript off (WEB-201) and links nothing off the site.
//! It never shows the internal money docs (the financial ledger, budgets):
//! the public ledger page replaces the "coming soon" section when it ships
//! (revenue phase 3). `bear_down page --site <dir>` writes it as
//! `money.html`, which Cloudflare Pages serves at `/money`, with
//! [`STYLESHEET`] beside it.

/// Where the page is served.
pub const PATH: &str = "/money";

/// The page's stylesheet, served at [`STYLESHEET_PATH`]: the design
/// system's static-page styles, shared with the standard privacy page.
pub const STYLESHEET: &str = design_system_privacy::STYLESHEET;

/// Where [`STYLESHEET`] is served (same origin, for the strict CSP).
pub const STYLESHEET_PATH: &str = "/pages.css";

/// The whole page.
pub fn page() -> String {
    format!(
        "<!DOCTYPE html>
<html lang=\"en\">
<head>
<meta charset=\"utf-8\">
<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">
<title>Where the money goes · Bear Down</title>
<meta name=\"description\" content=\"Bear Down is free and stays free. Any money it costs or receives goes only to running and improving it.\">
<link rel=\"icon\" href=\"/favicon.svg\" type=\"image/svg+xml\">
<link rel=\"apple-touch-icon\" href=\"/apple-touch-icon.png\">
<link rel=\"stylesheet\" href=\"{STYLESHEET_PATH}\">
</head>
<body>
<main>
<h1>Where Bear Down's money goes</h1>
<p>Bear Down is free and stays free. It has no ads, and we never sell or share anything about you.</p>
<h2>Money goes to the app and nothing else</h2>
<p>Bear Down costs a little to run: the servers that host it and the work of building it. We don't take money yet. If Bear Down ever receives any, it goes only to running and improving Bear Down. Nothing else.</p>
<h2>Paying is never needed</h2>
<p>Paying will never unlock anything, and not paying will never lock anything. Every fan gets the same guide. If we ever accept gifts, they won't be tax-deductible: jimhillr is a person, not a charity.</p>
<h2>Full transparency is coming soon</h2>
<p>We're building a public page that shows every dollar Bear Down takes in and spends. It isn't ready yet, and this page will link to it when it is.</p>
<p class=\"back\"><a href=\"/\">Back to this week's rooting guide</a></p>
</main>
</body>
</html>
"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn says_free_app_only_and_coming_soon() {
        let html = page();
        for words in [
            "free and stays free",
            "never sell or share anything about you",
            "goes only to running and improving Bear Down",
            "Full transparency is coming soon",
            "We don't take money yet",
            "never lock anything",
        ] {
            assert!(html.contains(words), "{words:?} missing");
        }
    }

    #[test]
    fn links_nothing_off_the_site_and_needs_no_script() {
        let html = page();
        let lower = html.to_lowercase();
        for banned in [
            "github", "http://", "https://", "<script", "style=", "money.md", "ledger", "budget",
        ] {
            assert!(!lower.contains(banned), "{banned:?} on the money page");
        }
        assert!(html.contains(&format!(
            "<link rel=\"stylesheet\" href=\"{STYLESHEET_PATH}\">"
        )));
        assert!(html.contains("<a href=\"/\">"));
    }
}
