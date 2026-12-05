//! The page's icon ships with the site and the page links it, so browsers
//! don't request a missing `/favicon.ico`. (The Playwright smoke test checks
//! the live site serves it; `dx serve` answers every path with the page.)

const INDEX: &str = include_str!("../index.html");
const ICON: &str = include_str!("../public/favicon.svg");

#[test]
fn the_page_links_an_svg_icon_that_ships_in_public() {
    assert!(INDEX.contains(r#"<link rel="icon" href="/favicon.svg" type="image/svg+xml">"#));
    assert!(ICON.trim_start().starts_with("<svg"));
    assert!(ICON.contains(r#"viewBox="0 0 32 32""#));
}
