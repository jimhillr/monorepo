//! Writes the site's pages, natively, after `dx bundle` has built the app
//! (`mise run release`): `web site dist/public`.
//!
//! Every address gets its own HTML with its words in it, so it reads before
//! the app starts, and without it (WEB-201, WEB-306). An address with no file
//! is a real 404 (WEB-106): Cloudflare Pages answers it with `404.html`. The
//! HTML comes from the app's own components, in `#first-paint`;
//! `first_paint.rs` takes it away once the app has drawn the page.

use std::path::Path;
use std::process::ExitCode;
use std::rc::Rc;
use std::{env, error::Error, fs};

use design_system_dioxus::{STANDARD_THEMES, head_script};
use dioxus::history::{History, MemoryHistory};
use dioxus::prelude::*;

use crate::route::Route;

/// The stylesheets in the order the app links them, by file name: each may
/// rely on the ones before it. `dx` puts them in `index.html` by name.
const SHEETS: [&str; 9] = [
    "tokens",
    "base",
    "main",
    "header",
    "navbar",
    "sidebar",
    "hero",
    "family_tree_page",
    "family_tree",
];

/// The design system's fonts, which the app links before its stylesheets, and
/// the one most words are in.
const FONTS: &str = "/assets/design-system-fonts/fonts.css";
const MAIN_FONT: &str = "/assets/design-system-fonts/atkinson-hyperlegible-latin-400-normal.woff2";

/// Applies the saved theme before the first paint. A file, since the CSP
/// allows no inline script.
const THEME: &str = "/theme.js";

pub fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let done = match args.as_slice() {
        ["site", folder] => write_site(Path::new(folder)),
        _ => Err("usage: web site <dist/public>; to use the app, `mise run dev`".into()),
    };
    match done {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("cahokia site: {error}");
            ExitCode::FAILURE
        }
    }
}

/// Every page, and the file that answers its address. Pages serves a file
/// without its `.html`.
fn pages() -> [(Route, &'static str); 6] {
    let missing = Route::NotFound {
        segments: vec!["404".to_string()],
    };
    [
        (Route::Home {}, "index.html"),
        (Route::About {}, "about.html"),
        (Route::History {}, "history.html"),
        (Route::Explore {}, "explore.html"),
        (Route::FamilyTree {}, "family-tree.html"),
        (missing, "404.html"),
    ]
}

/// The page at `route` as HTML, with nothing to press but its links: what a
/// button does needs the app.
fn body(route: &Route) -> String {
    #[component]
    fn Page() -> Element {
        rsx! { Router::<Route> {} }
    }
    let history: Rc<dyn History> = Rc::new(MemoryHistory::with_initial_path(route.clone()));
    let mut dom = VirtualDom::new(Page).with_root_context(history);
    dom.rebuild_in_place();
    let mut html = dioxus_ssr::render(&dom);
    for control in ["button", "input", "select"] {
        html = html.replace(&format!("<{control}"), &format!("<{control} inert"));
    }
    html
}

/// `text` for an HTML element or attribute.
fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('"', "&quot;")
        .replace('<', "&lt;")
}

/// `html` with what follows `start`, up to `end`, replaced by `words`.
/// `start` has to be there exactly once.
fn replace(html: &str, start: &str, end: &str, words: &str) -> Result<String, String> {
    let wrong = || format!("index.html should have `{start}` once, then `{end}`");
    let (before, after) = html.split_once(start).ok_or_else(wrong)?;
    let at = after.find(end).ok_or_else(wrong)?;
    if after.contains(start) {
        return Err(wrong());
    }
    Ok(format!("{before}{start}{words}{}", &after[at..]))
}

/// `dx`'s `index.html` with what every page shares: the saved theme before
/// the stylesheets, those in the app's order, and the main font and the app
/// itself on their way from the first byte (WEB-306).
fn shell(index: &str, wasm: &str) -> Result<String, String> {
    const LINK: &str = "<link rel=\"stylesheet\"";
    let mut html = index.to_string();
    let mut sheets = Vec::new();
    while let Some(at) = html.find(LINK) {
        let length = html[at..]
            .find('>')
            .ok_or("an unfinished stylesheet link")?;
        let end = at + length + 1;
        sheets.push(html[at..end].to_string());
        html.replace_range(at..end, "");
    }
    let order = |link: &String| {
        SHEETS
            .iter()
            .position(|name| link.contains(&format!("/{name}-")))
    };
    if sheets.len() != SHEETS.len() || sheets.iter().any(|link| order(link).is_none()) {
        return Err(format!("index.html should link {SHEETS:?}, not {sheets:?}"));
    }
    sheets.sort_by_key(order);
    let head = format!(
        "<script src=\"{THEME}\"></script>\n    \
         <link rel=\"preload\" as=\"font\" type=\"font/woff2\" href=\"{MAIN_FONT}\" crossorigin>\n    \
         <link rel=\"stylesheet\" href=\"{FONTS}\">\n    {}\n    \
         <link rel=\"preload\" as=\"fetch\" type=\"application/wasm\" href=\"/assets/{wasm}\" crossorigin>\n",
        sheets.join("\n    ")
    );
    Ok(html.replacen("</head>", &format!("{head}</head>"), 1))
}

/// The file for the page at `route`, made from the `shell`.
fn html(shell: &str, route: &Route) -> Result<String, String> {
    let head = route.head();
    let html = replace(shell, "<title>", "</title>", &escape(head.title))?;
    let description = escape(head.description);
    let html = replace(
        &html,
        "<meta name=\"description\" content=\"",
        "\"",
        &description,
    )?;
    let html = replace(&html, "<div id=\"first-paint\">", "</div>", &body(route))?;
    let Some(address) = route.canonical() else {
        return Ok(html);
    };
    let link = format!("    <link rel=\"canonical\" href=\"{address}\">\n</head>");
    Ok(html.replacen("</head>", &link, 1))
}

/// The name of the wasm file the page `index` starts. `dx` leaves an earlier
/// build's files next to this one's, so this follows the page to its script,
/// and the script to its wasm.
fn wasm(assets: &Path, index: &str) -> Result<String, Box<dyn Error>> {
    let mut names = Vec::new();
    for entry in fs::read_dir(assets)? {
        names.push(entry?.file_name().to_string_lossy().into_owned());
    }
    let named_in = |text: &str, ending: &str| {
        names
            .iter()
            .find(|name| name.ends_with(ending) && text.contains(name.as_str()))
            .ok_or_else(|| format!("the page leads to no {ending} file in assets"))
    };
    let script = fs::read_to_string(assets.join(named_in(index, ".js")?))?;
    Ok(named_in(&script, ".wasm")?.clone())
}

fn write_site(folder: &Path) -> Result<(), Box<dyn Error>> {
    let index = fs::read_to_string(folder.join("index.html"))?;
    for file in [FONTS, MAIN_FONT] {
        if !folder.join(file.trim_start_matches('/')).is_file() {
            return Err(format!("the pages link {file}, which isn't there").into());
        }
    }
    let shell = shell(&index, &wasm(&folder.join("assets"), &index)?)?;
    for (route, file) in pages() {
        fs::write(folder.join(file), html(&shell, &route)?)?;
    }
    let themes: Vec<&str> = STANDARD_THEMES.iter().map(|(name, _)| *name).collect();
    let theme = head_script(ui::DEFAULT_THEME, &themes);
    fs::write(folder.join(THEME.trim_start_matches('/')), theme)?;
    println!("cahokia site: {} pages", pages().len());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What `dx bundle` makes of `index.html`.
    fn built() -> String {
        let mut names = SHEETS;
        names.sort_unstable();
        let links: String = names
            .iter()
            .map(|name| {
                format!(
                    "<link rel=\"stylesheet\" href=\"/./assets/{name}-dxh1.css\" type=\"text/css\">"
                )
            })
            .collect();
        include_str!("../index.html").replace("</head>", &format!("{links}</head>"))
    }

    /// The file named `file`, as release writes it.
    fn page(file: &str) -> String {
        let shell = shell(&built(), "web_bg-dxh1.wasm").unwrap_or_default();
        pages()
            .iter()
            .find(|(_, name)| *name == file)
            .and_then(|(route, _)| html(&shell, route).ok())
            .unwrap_or_default()
    }

    #[test]
    fn the_family_tree_reads_with_no_app() {
        let html = page("family-tree.html");
        for words in [
            "<title>Family Tree · Cahokia</title>",
            "<link rel=\"canonical\" href=\"https://cahokia.jimhillr.com/family-tree\">",
            "content=\"Try the family tree",
            "<h2>Family Tree</h2>",
            "Thomas Reed",
            "1890 – 1962",
            "<a href=\"/about\"",
            "<div id=\"main\"></div>",
        ] {
            assert!(html.contains(words), "{words}: {html}");
        }
    }

    #[test]
    fn a_missing_page_says_so_and_has_no_address() {
        let html = page("404.html");
        assert!(html.contains("<h2>Page not found</h2>"), "{html}");
        assert!(!html.contains("rel=\"canonical\""), "{html}");
    }

    /// Pages answers 404 for an address with no file (WEB-106), so a route
    /// missing here would be a 404 on the live site.
    #[test]
    fn every_route_has_a_file() {
        let mut routes: Vec<&str> = include_str!("route.rs")
            .split("#[route(\"/")
            .skip(1)
            .filter_map(|rest| rest.split('"').next())
            .map(|path| match path {
                "" => "index",
                ":..segments" => "404",
                path => path,
            })
            .collect();
        routes.sort_unstable();
        let pages = pages();
        let mut files: Vec<&str> = pages
            .iter()
            .map(|(_, file)| file.trim_end_matches(".html"))
            .collect();
        files.sort_unstable();
        assert_eq!(files, routes);
    }

    #[test]
    fn nothing_can_be_pressed_before_the_app_is_there_to_answer() {
        let html = page("family-tree.html");
        assert!(html.contains("<button inert"), "{html}");
        for control in ["button", "input", "select"] {
            let all = html.matches(&format!("<{control}")).count();
            let inert = html.matches(&format!("<{control} inert")).count();
            assert_eq!(all, inert, "{control}");
        }
    }

    /// The CSP blocks them, so a page would show unstyled or unfinished.
    #[test]
    fn no_page_has_an_inline_style_or_script() {
        for (_, file) in pages() {
            let html = page(file);
            assert!(!html.is_empty(), "{file}");
            assert!(!html.contains("<style"), "{file}");
            assert!(!html.contains(" style="), "{file}");
            assert_eq!(
                html.matches("<script").count(),
                html.matches("<script src=").count(),
                "{file}"
            );
        }
    }

    #[test]
    fn stylesheets_come_in_the_apps_order_after_the_saved_theme() {
        let html = page("index.html");
        let at = |words: &str| html.find(words).unwrap_or(usize::MAX);
        let mut before = at("<script src=\"/theme.js\">");
        for sheet in [FONTS.to_string()]
            .into_iter()
            .chain(SHEETS.map(|name| format!("/assets/{name}-dxh1.css")))
        {
            let here = at(&format!("href=\"{}", sheet.trim_start_matches('.')))
                .min(at(&format!("href=\"/.{sheet}")));
            assert!(before < here && here < html.len(), "{sheet}: {html}");
            before = here;
        }
        assert!(html.contains("href=\"/assets/web_bg-dxh1.wasm\" crossorigin"));
        assert!(shell("<head></head>", "a.wasm").is_err());
    }
}
