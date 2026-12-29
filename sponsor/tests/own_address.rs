//! SPON-001: the origin `wrangler.toml` deploys is the portal's own host,
//! and the pages, `llms.txt` and Stripe's return URLs all name it.

use std::error::Error;

use pay_core::Placement;
use sponsor::catalog::Catalog;
use sponsor::pages::{self, Open, Site};

const OWN: &str = "https://sponsor.jimhillr.com";

fn deployed_origin() -> Result<String, Box<dyn Error>> {
    let config: toml::Table = include_str!("../wrangler.toml").parse()?;
    Ok(config
        .get("vars")
        .and_then(|vars| vars.get("PORTAL_ORIGIN"))
        .and_then(toml::Value::as_str)
        .ok_or("no PORTAL_ORIGIN in wrangler.toml")?
        .to_owned())
}

#[test]
fn spon_001_the_deploy_names_its_own_address() -> Result<(), Box<dyn Error>> {
    let origin = deployed_origin()?;
    assert_eq!(origin, OWN);

    let catalog = Catalog::committed()?;
    let open = Open {
        taking_payments: true,
        min_cents: 500,
        max_cents: 100_000,
    };
    let site = Site {
        origin: &origin,
        year: 2027,
    };
    let home = pages::index(site, &catalog, Placement::Direct);
    assert!(home.contains(&format!(r#"<link rel="canonical" href="{OWN}/">"#)));
    let llms = pages::llms_txt(&origin, &catalog);
    for app in &catalog.apps {
        let page = pages::app(site, app, Placement::Direct, open, None);
        let id = &app.id;
        assert!(page.contains(&format!(r#"<link rel="canonical" href="{OWN}/{id}">"#)));
        assert!(llms.contains(&format!("({OWN}/{id})")));

        let form = format!("app={id}&from=direct&amount=1000&cadence=once");
        let go = sponsor::go::parse(&form, &catalog, pay_core::Limits::default())
            .map_err(|e| format!("{e:?}"))?;
        let checkout = go.checkout(&origin, pay_core::Limits::default())?;
        assert_eq!(checkout.success_url(), format!("{OWN}/{id}/thanks"));
        assert!(checkout.cancel_url().starts_with(&format!("{OWN}/{id}?")));
    }
    Ok(())
}
