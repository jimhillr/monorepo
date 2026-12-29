//! Every page ends with the copyright line, in the year it is asked for
//! (COPY-101 and COPY-103, `standards/docs/copyright.md`).

use std::error::Error;

use design_system_copyright::html;
use pay_core::Placement;
use sponsor::catalog::Catalog;
use sponsor::pages::{self, Open, Site};
use sponsor::privacy::Manifest;

#[test]
fn every_page_has_the_copyright_of_the_year_it_is_asked_for() -> Result<(), Box<dyn Error>> {
    let catalog = Catalog::committed()?;
    let manifest = Manifest::committed()?;
    let open = Open {
        taking_payments: true,
        min_cents: 500,
        max_cents: 100_000,
    };
    for year in [2026, 2027] {
        let site = Site {
            origin: "https://sponsor.example",
            year,
        };
        let mut all = vec![
            pages::index(site, &catalog, Placement::Direct),
            pages::not_found(site),
            pages::privacy(site, &manifest),
        ];
        for app in &catalog.apps {
            all.push(pages::app(site, app, Placement::Direct, open, None));
            all.push(pages::thanks(site, app));
            all.push(pages::unavailable(site, app));
        }
        for page in all {
            let (_, footer) = page.split_once("<footer").ok_or("no footer")?;
            assert!(footer.contains(&html(year)), "{footer}");
        }
    }
    Ok(())
}
