//! `/privacy`: what we keep, what Stripe keeps, for how long, and how to ask
//! about it. Written for sponsors. The cards come from `docs/privacy.toml`.

use std::fmt::Write as _;

use super::{Look, Meta, Site, page};
use crate::html::escape;
use crate::privacy::Manifest;

/// Where privacy requests go: the privacy inbox answers at once and shows
/// each request to a person (`design_system` decision 0005).
pub const CONTACT: &str = "privacy@jimhillr.com";

/// Stripe's own policy, for what Stripe keeps.
const STRIPE_POLICY: &str = "https://stripe.com/privacy";

/// The page.
#[must_use]
pub fn privacy(site: Site<'_>, manifest: &Manifest) -> String {
    let mut sent = String::new();
    for item in &manifest.sent {
        let _ = writeln!(
            sent,
            r#"<li class="ds-card"><h3>{what}</h3><p>{why}</p><p><strong>Goes to:</strong> {to}.</p><p><strong>Kept:</strong> {kept}.</p></li>"#,
            what = escape(&item.what),
            why = escape(&item.why),
            to = escape(&item.to),
            kept = escape(&item.kept),
        );
    }
    let mut vendors = String::new();
    for vendor in &manifest.vendors {
        let _ = writeln!(
            vendors,
            "<li><strong>{}</strong>: {}. {}.</li>",
            escape(&vendor.name),
            escape(&vendor.role),
            escape(&vendor.location),
        );
    }
    let changed = escape(&manifest.last_changed);
    let main = format!(
        r#"<section class="ds-sunrise">
<div class="wrap">
<p class="ds-eyebrow eyebrow">Privacy</p>
<h1 class="ds-display">What we keep about you</h1>
<p class="lede">Very little. You don't need an account here, and this site puts nothing in your browser: no cookies, no trackers. Stripe takes the payment and keeps its record.</p>
</div>
</section>
<section class="page" aria-labelledby="here"><div class="wrap">
<div class="section-head"><h2 id="here">What this site is sent</h2><p>All of it, and how long it stays.</p></div>
<ul class="ds-grid pairs">
{sent}</ul>
</div></section>
<section class="page prose" aria-labelledby="stripe"><div class="wrap">
<h2 id="stripe">What Stripe keeps</h2>
<p>You pay on Stripe's page, not ours. Stripe keeps your card, your name, your email and the payment, and handles them under <a href="{STRIPE_POLICY}">Stripe's privacy policy</a>.</p>
<p>In our Stripe account we can see your name, your email, the payment, and the brand and last digits of your card. We never see the full card number. We use them only to look after your sponsorship: receipts, refunds and questions. We never sell them, and we don't send you marketing.</p>
<p>Payment records stay for as long as tax law says we must keep them.</p>
<h2>Who helps us run this</h2>
<ul>
{vendors}</ul>
<h2 id="ask">See it, fix it or delete it</h2>
<p>Write to <a href="mailto:{CONTACT}">{CONTACT}</a> to see what we hold about you, correct it, or have it deleted. You get an automatic answer first, and a person answers within 30 days. We delete everything except the payment records the law makes us keep, and we tell you what those are.</p>
<p>If you only visited and never paid, we hold nothing that could be traced to you, so there is nothing to delete.</p>
<p>We keep a privacy request for two years after we answer it, to show that we did, and then erase it.</p>
<p class="changed">Last changed <time datetime="{changed}">{changed}</time>.</p>
</div></section>"#
    );
    page(
        site,
        "/privacy",
        &Meta {
            title: "Privacy · Sponsor our apps",
            description: "What our sponsor pages keep about you, what Stripe keeps, for how long, and how to have it deleted.",
        },
        Look::Jimhillr,
        &main,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const SITE: Site<'static> = Site {
        origin: "https://sponsor.example",
        year: 2027,
    };

    #[test]
    fn says_what_we_keep_what_stripe_keeps_and_how_to_ask() -> Result<(), String> {
        let manifest = Manifest::committed()?;
        let html = privacy(SITE, &manifest);
        for item in &manifest.sent {
            assert!(html.contains(&escape(&item.what)), "{}", item.what);
            assert!(html.contains(&escape(&item.kept)), "{}", item.kept);
        }
        assert!(html.contains(r#"<a href="https://stripe.com/privacy">"#));
        assert!(html.contains(r#"<a href="mailto:privacy@jimhillr.com">"#));
        assert!(html.contains("within 30 days"));
        assert!(html.contains("tax law"));
        assert!(html.contains(r#"<link rel="canonical" href="https://sponsor.example/privacy">"#));
        Ok(())
    }

    /// WEB-101: a title of at most 60 characters, a description of 70 to 160.
    #[test]
    fn title_and_description_fit_search_results() -> Result<(), String> {
        let html = privacy(SITE, &Manifest::committed()?);
        let between = |from: &str, to: &str| {
            html.split_once(from)
                .and_then(|(_, rest)| rest.split_once(to))
                .map(|(text, _)| text.chars().count())
        };
        assert!(between("<title>", "</title>").is_some_and(|n| n <= 60));
        assert!(
            between(r#"name="description" content=""#, "\"")
                .is_some_and(|n| (70..=160).contains(&n))
        );
        Ok(())
    }
}
