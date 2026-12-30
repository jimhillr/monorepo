//! WEB-306: release prerenders the header and each route's page into
//! `index.html`'s first paint (src/prerender.rs, whose tests check what it
//! renders). These tests keep the page ready for it: an empty placeholder
//! after the app's root, shown only while the app has drawn nothing, and a
//! script that removes it once the app draws.

use std::fs;

fn read(path: &str) -> String {
    let full = format!("{}/{path}", env!("CARGO_MANIFEST_DIR"));
    fs::read_to_string(&full).unwrap_or_else(|e| panic!("{full}: {e}"))
}

#[test]
fn index_html_leaves_room_for_the_prerendered_page() {
    let html = read("index.html");
    // One empty placeholder, right after the app's root, for release to
    // fill: no hand copy of the app's markup to keep in step.
    assert_eq!(html.matches("<div id=\"first-paint\"").count(), 1);
    assert!(html.contains("<div id=\"main\"></div>\n"));
    let after_main = html
        .split("<div id=\"main\"></div>")
        .nth(1)
        .unwrap_or_default();
    let next_element = after_main
        .split("<div")
        .nth(1)
        .unwrap_or_default()
        .split('>')
        .next()
        .unwrap_or_default();
    assert_eq!(next_element, " id=\"first-paint\"");
    assert!(html.contains("<div id=\"first-paint\"></div>"));
    // The page has the title, description and Open Graph tags release
    // sets for each route.
    for part in [
        "<title>{app_title}</title>",
        "<meta name=\"description\" content=\"",
        "<meta property=\"og:title\" content=\"",
        "<meta property=\"og:description\" content=\"",
    ] {
        assert_eq!(html.matches(part).count(), 1, "{part}");
    }
}

#[test]
fn the_first_paint_goes_once_the_app_draws() {
    let html = read("index.html");
    // Shown only while the app's root is empty, so it goes in the frame
    // the app draws its first page, with no script. The rules are in the
    // page's linked stylesheet, which loads before anything is drawn.
    assert!(html.contains("<link rel=\"stylesheet\" href=\"/assets/app.css\">"));
    let css = read("public/assets/app.css");
    assert!(css.contains("#first-paint { display: none; }"));
    assert!(css.contains("#main:empty ~ #first-paint { display: block; }"));
    // Its script is a file, so the Content Security Policy allows no
    // inline script, and it runs before the app's.
    assert!(html.contains("<script src=\"/assets/first-paint.js\"></script>"));
    // It also runs before the page it is about, which someone back from
    // signing in must never see signed out.
    let at = |part| html.find(part).unwrap_or_else(|| panic!("no {part}"));
    assert!(at("<div id=\"main\">") < at("/assets/first-paint.js"));
    assert!(at("/assets/first-paint.js") < at("<div id=\"first-paint\">"));
    let script = read("public/assets/first-paint.js");
    assert!(script.contains("\"data-finishing-sign-in\""));
    assert!(css.contains("[data-finishing-sign-in] #first-paint"));
    // And leaves the page, not just the screen, when the app draws.
    assert!(script.contains("new MutationObserver("));
    assert!(script.contains("getElementById(\"first-paint\")"));
}
