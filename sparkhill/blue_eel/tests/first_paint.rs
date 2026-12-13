//! WEB-306: `index.html` paints a copy of the header and the home page
//! before the wasm runs. These tests keep that copy in step with the Rust
//! markup it stands in for, so the swap moves nothing on screen.

use design_system_icons::{IconName, svg};
use std::fs;

fn read(path: &str) -> String {
    let full = format!("{}/{path}", env!("CARGO_MANIFEST_DIR"));
    fs::read_to_string(&full).unwrap_or_else(|e| panic!("{full}: {e}"))
}

/// The static copy: everything inside `<div id="first-paint" ...>`.
fn first_paint() -> String {
    let html = read("index.html");
    let start = html
        .find("<div id=\"first-paint\"")
        .unwrap_or_else(|| panic!("index.html has no first-paint copy"));
    let end = html[start..]
        .find("<script src")
        .map_or(html.len(), |at| start + at);
    html[start..end].to_string()
}

#[test]
fn the_first_paint_copies_the_apps_own_styles_and_words() {
    let copy = first_paint();
    let shell = read("src/main.rs");
    let home = read("src/pages/home.rs");
    let practice = read("src/components/practice.rs");
    // Each piece of markup, as it is in the Rust source and in the copy.
    let pieces: [(&str, &str); 18] = [
        (&shell, "system-ui, -apple-system, sans-serif"),
        (&shell, "min-height: 100vh; background-color: #f9f9f9;"),
        (
            &shell,
            "background-color: #178CA4; padding: 0 12px; height: 56px; box-sizing: border-box; display: flex; align-items: center; gap: 8px;",
        ),
        (
            &shell,
            "background: none; border: none; color: white; font-size: 1.5rem; line-height: 1; padding: 6px 10px; cursor: pointer; border-radius: 6px;",
        ),
        (
            &shell,
            "color: white; text-decoration: none; font-size: 1.4rem; font-weight: 700;",
        ),
        (&shell, "\"padding: 16px;\""),
        (
            &home,
            "display: flex; flex-direction: column; align-items: center; justify-content: center; min-height: 80vh; gap: 24px;",
        ),
        (&home, "font-size: 3rem; color: #178CA4; margin: 0;"),
        (
            &home,
            "font-size: 1.8rem; color: #178CA4; margin: 0; font-weight: 400;",
        ),
        (
            &home,
            "background-color: #0E7A80; color: white; padding: 14px 40px; border-radius: 8px; font-size: 1.2rem; text-decoration: none; border: none; cursor: pointer;",
        ),
        (&home, "\"Writing made simple!\""),
        (
            &practice,
            "background-color: #11768C; color: white; padding: 16px; text-align: center;",
        ),
        (
            &practice,
            "font-size: 1.3rem; font-weight: 600; margin: 0 0 4px;",
        ),
        (&practice, "\"Welcome!\""),
        (&practice, "font-size: 1rem; opacity: 0.9;"),
        (&practice, "\"Click start when you are ready to begin.\""),
        (
            &practice,
            "display: flex; justify-content: center; align-items: center; box-sizing: border-box; height: 64px; flex-shrink: 0; padding: 8px; background-color: #f5f5f5;",
        ),
        (
            &practice,
            "background-color: #0E7A80; color: white; border: none; padding: 10px 40px; border-radius: 6px; font-size: 1.1rem; cursor: pointer; width: 100%;",
        ),
    ];
    for (source, piece) in pieces {
        assert!(
            source.contains(piece),
            "the Rust markup no longer has {piece}"
        );
        let bare = piece.trim_matches('"');
        assert!(copy.contains(bare), "index.html's first paint lacks {bare}");
    }
    // The header's Menu and Settings buttons show the same jimhillr icons
    // as the app's (src/components/icon.rs), not Unicode symbols.
    for icon in [IconName::Menu, IconName::More] {
        let markup = format!("<span class=\"eel-icon\">{}</span>", svg(icon, None));
        assert!(
            copy.contains(&markup),
            "index.html's first paint lacks {icon:?}"
        );
        assert!(shell.contains(&format!("Icon {{ name: IconName::{icon:?} }}")));
    }
    assert!(!copy.contains('☰') && !copy.contains('⋮'));
    for words in [
        ">Blue Eel</a>",
        ">Blue Eel</h1>",
        ">Begin</a>",
        "href=\"/letter\"",
    ] {
        assert!(
            copy.contains(words),
            "index.html's first paint lacks {words}"
        );
    }
}

#[test]
fn the_first_paint_goes_once_the_app_draws_and_never_takes_input() {
    let html = read("index.html");
    // Shown only while the app's root is empty, so it goes in the frame
    // the app draws its first page, with no script.
    assert!(html.contains("<div id=\"main\"></div>"));
    assert!(html.contains("#first-paint { display: none; }"));
    assert!(html.contains("#main:empty + #first-paint { display: block; }"));
    // Its buttons do nothing until the app's own ones exist.
    let copy = first_paint();
    assert_eq!(copy.matches("<button").count(), 3);
    assert_eq!(
        copy.matches("disabled aria-hidden=\"true\" tabindex=\"-1\"")
            .count(),
        3
    );
    // Its script is a file, so the Content Security Policy allows no
    // inline script, and it runs before the app's.
    assert!(html.contains("<script src=\"/assets/first-paint.js\"></script>"));
    let script = read("public/assets/first-paint.js");
    // And leaves the page, not just the screen, when the app draws.
    assert!(script.contains("new MutationObserver("));
    assert!(script.contains("getElementById(\"first-paint\")"));
    // Each page keeps only its own part: the home page or a practice page.
    for id in ["first-paint-home", "first-paint-practice"] {
        assert!(copy.contains(&format!("<div id=\"{id}\"")), "{id}");
    }
    assert!(script.contains("\"/\" ? \"first-paint-home\""));
    assert!(script.contains("(letter|word|capital)$/.test(path) ? \"first-paint-practice\""));
}
