//! SPON-002: every page and `llms.txt` link to `/privacy`, and that page
//! shows all of `docs/privacy.toml`, Stripe's policy and who to write to.

use std::error::Error;

use pay_core::Placement;
use sponsor::catalog::Catalog;
use sponsor::html::escape;
use sponsor::pages::{self, Open};
use sponsor::privacy::Manifest;
use sponsor::routes::{Route, route};

const ORIGIN: &str = "https://sponsor.example";

#[test]
fn spon_002_every_page_links_to_what_is_kept() -> Result<(), Box<dyn Error>> {
    let catalog = Catalog::committed()?;
    let manifest = Manifest::committed()?;
    let open = Open {
        taking_payments: true,
        min_cents: 500,
        max_cents: 100_000,
    };
    let privacy = pages::privacy(ORIGIN, &manifest);
    let mut all = vec![
        pages::index(ORIGIN, &catalog, Placement::Direct),
        pages::not_found(ORIGIN),
        privacy.clone(),
    ];
    for app in &catalog.apps {
        all.push(pages::app(ORIGIN, app, Placement::Direct, open, None));
        all.push(pages::thanks(ORIGIN, app));
        all.push(pages::unavailable(ORIGIN, app));
    }
    for html in &all {
        assert!(html.contains(r#"<a href="/privacy">Privacy</a>"#));
    }
    assert!(pages::llms_txt(ORIGIN, &catalog).contains(&format!("({ORIGIN}/privacy)")));
    assert_eq!(route("GET", "/privacy"), Route::Privacy);

    for item in &manifest.sent {
        for words in [&item.what, &item.to, &item.why, &item.kept] {
            assert!(privacy.contains(&escape(words)), "{words}");
        }
    }
    for vendor in &manifest.vendors {
        assert!(privacy.contains(&escape(&vendor.role)), "{}", vendor.name);
    }
    assert!(privacy.contains("https://stripe.com/privacy"));
    assert!(privacy.contains(&format!("mailto:{}", pages::CONTACT)));
    Ok(())
}
