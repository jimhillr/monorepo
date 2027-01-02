//! Writes the site's files, natively, after `dx bundle` has built the app
//! (`mise run release` in `../cloudflare`):
//!
//! ```text
//! web site dist/public 2027-01-01   every page, and the files agents read
//! web files public                  only the files the app fetches, for `mise run dev`
//! ```
//!
//! Every address gets its own HTML with its words in it, so it reads before
//! the app starts, and without it (WEB-201, WEB-306). An address with no
//! file is a real 404 (WEB-106). The words come from the app's own
//! components, as they read on any day ([`WrittenAhead`]), into
//! `#first-paint`; `first_paint.rs` takes them away once the app has drawn
//! the page.

use std::fmt::Write as _;
use std::path::Path;
use std::process::ExitCode;
use std::rc::Rc;
use std::{env, error::Error, fs};

use cookbook_core::calendar::{PLAN_WEEKS, RECIPE_DAYS};
use cookbook_core::{Recipe, RecipeReader, RecipeStatus};
use cookbook_data_md::embedded::{EmbeddedRecipeStore, recipe_files};
use design_system_dioxus::{STANDARD_THEMES, head_script};
use dioxus::history::{History, MemoryHistory};
use dioxus::prelude::*;
use serde_json::json;

use crate::components::head::{Words, recipe_description, words};
use crate::content::{BOOK_PATH, plan_path, recipe_path};
use crate::route::Route;
use crate::schedule::{WrittenAhead, get_week_plan_days};
use crate::{CANONICAL_ORIGIN, DEFAULT_THEME, canonical_url, files};

/// Crawlers that collect training data, blocked by WEB-206 ("Agents yes,
/// training no").
const TRAINING_CRAWLERS: [&str; 7] = [
    "GPTBot",
    "ClaudeBot",
    "CCBot",
    "Google-Extended",
    "Applebot-Extended",
    "Bytespider",
    "meta-externalagent",
];

/// The stylesheets in the order the app links them, by file name: each may
/// rely on the ones before it. `dx` puts them in `index.html` by name.
const SHEETS: [&str; 9] = [
    "tokens", "base", "header", "sidebar", "home", "recipe", "plan", "book", "privacy",
];

/// Applies the reader's saved theme before the first paint. A file, since
/// the CSP allows no inline script.
const THEME_PATH: &str = "/theme.js";

pub fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let done = match args.as_slice() {
        ["site", folder, lastmod] => write_site(Path::new(folder), lastmod),
        ["files", folder] => files::write(Path::new(folder)).map_err(Into::into),
        _ => Err("usage: web site <dist/public> <YYYY-MM-DD> | web files <folder>".into()),
    };
    match done {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("cookbook site: {error}");
            ExitCode::FAILURE
        }
    }
}

/// One address, and the file that answers it.
struct Page {
    route: Route,
    /// Its Markdown copy (WEB-203), when it has one.
    markdown: Option<String>,
    /// A file the app fetches to draw it.
    needs: Option<String>,
    /// Whether search engines should have it. A page of placeholders is
    /// there for people, and says it isn't real yet.
    listed: bool,
    /// What it is, as JSON-LD (WEB-205).
    data: Option<serde_json::Value>,
    words: Words,
}

impl Page {
    fn new(route: Route) -> Self {
        Self {
            words: words(&route),
            route,
            markdown: None,
            needs: None,
            listed: true,
            data: None,
        }
    }

    /// The path of the file, which Cloudflare Pages serves without `.html`.
    fn file(&self) -> String {
        match &self.route {
            Route::Home {} => "/index.html".to_string(),
            Route::PageNotFound { .. } => "/404.html".to_string(),
            route => format!("{route}.html"),
        }
    }

    /// The address to list in the sitemap, if it is to be found there.
    fn address(&self) -> Option<String> {
        canonical_url(&self.route).filter(|_| self.listed)
    }
}

/// Recipe `day` as its file says it.
fn recipe(day: u32) -> Option<Recipe> {
    let store = EmbeddedRecipeStore::global();
    store.get_by_id(&format!("day-{day}")).ok()
}

fn recipe_page(day: u32, recipe: &Recipe) -> Page {
    let mut page = Page::new(Route::Recipe { day });
    let written = recipe.status != RecipeStatus::Placeholder;
    page.words.description = Some(recipe_description(recipe));
    page.markdown = Some(recipe_path(day));
    page.needs = Some(recipe_path(day));
    page.listed = written;
    page.data = written.then(|| recipe_data(day, recipe));
    page
}

/// Every page of the site.
fn pages() -> Vec<Page> {
    let mut home = Page::new(Route::Home {});
    home.data = Some(json!({
        "@context": "https://schema.org",
        "@graph": [
            {
                "@type": "WebSite",
                "name": home.words.title,
                "url": format!("{CANONICAL_ORIGIN}/"),
                "description": home.words.description,
                "publisher": { "@id": "https://jimhillr.com/#organization" },
            },
            {
                "@type": "Organization",
                "@id": "https://jimhillr.com/#organization",
                "name": "jimhillr",
                "url": "https://jimhillr.com/",
            },
        ],
    }));

    let recipes = (1..=RECIPE_DAYS).filter_map(|day| Some(recipe_page(day, &recipe(day)?)));

    let plans = (1..=PLAN_WEEKS).map(|week| {
        let dinners = get_week_plan_days(week, None);
        Page {
            markdown: Some(plan_path(week)),
            needs: Some(plan_path(week)),
            listed: dinners.iter().any(|dinner| !dinner.placeholder),
            ..Page::new(Route::Plan { week })
        }
    });

    let sheets = crate::components::book_pages();
    let book = [Route::BookStart {}]
        .into_iter()
        .chain((1..=sheets).map(|page| Route::Book { page }))
        .map(|route| Page {
            needs: Some(BOOK_PATH.to_string()),
            // Its sheets are the recipes again.
            listed: route == Route::BookStart {},
            ..Page::new(route)
        });

    let missing = Page {
        listed: false,
        ..Page::new(Route::PageNotFound {
            route: vec!["404".to_string()],
        })
    };

    [home]
        .into_iter()
        .chain(recipes)
        .chain(plans)
        .chain(book)
        .chain([Page::new(Route::Privacy {}), missing])
        .collect()
}

/// `recipe` as schema.org describes one.
fn recipe_data(day: u32, recipe: &Recipe) -> serde_json::Value {
    let minutes = |time: Option<u32>| time.map(|minutes| format!("PT{minutes}M"));
    let steps: Vec<_> = recipe
        .instructions
        .iter()
        .map(|step| json!({ "@type": "HowToStep", "text": step }))
        .collect();
    let keywords: Vec<&str> = recipe
        .tags
        .iter()
        .map(String::as_str)
        .filter(|tag| !tag.starts_with("day-"))
        .collect();
    let servings = recipe
        .servings
        .map(|servings| format!("{servings} servings"));
    let mut data = json!({
        "@context": "https://schema.org",
        "@type": "Recipe",
        "name": recipe.title,
        "url": canonical_url(&Route::Recipe { day }),
        "description": recipe_description(recipe),
        "recipeIngredient": recipe.ingredients,
        "recipeInstructions": steps,
        "keywords": keywords.join(", "),
        "prepTime": minutes(recipe.prep_time_minutes),
        "cookTime": minutes(recipe.cook_time_minutes),
        "totalTime": minutes(recipe.total_time_minutes()),
        "recipeYield": recipe.yields.clone().or(servings),
    });
    if let Some(data) = data.as_object_mut() {
        data.retain(|_, value| !value.is_null() && value != "");
    }
    data
}

/// The words of `route` as HTML, with nothing to press: what a button does
/// needs the app.
fn body(route: &Route) -> String {
    #[component]
    fn Ahead() -> Element {
        // The menu is open, as on a wide window; on a phone the stylesheet
        // closes it.
        let sidebar_visible = use_signal(|| true);
        use_context_provider(|| sidebar_visible);
        rsx! { Router::<Route> {} }
    }
    let history: Rc<dyn History> = Rc::new(MemoryHistory::with_initial_path(route.clone()));
    let mut dom = VirtualDom::new(Ahead)
        .with_root_context(history)
        .with_root_context(WrittenAhead);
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
/// the stylesheets, those in the app's order, and the app itself on its way
/// from the first byte (WEB-306).
fn shell(index: &str, wasm: &str) -> Result<String, String> {
    const LINK: &str = "<link rel=\"stylesheet\"";
    let mut html = index.to_string();
    let mut sheets = Vec::new();
    while let Some(at) = html.find(LINK) {
        let end = html[at..]
            .find('>')
            .ok_or("an unfinished stylesheet link")?
            + at
            + 1;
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
        "<script src=\"{THEME_PATH}\"></script>\n    {}\n    \
         <link rel=\"preload\" as=\"fetch\" type=\"application/wasm\" href=\"/assets/{wasm}\" crossorigin>\n",
        sheets.join("\n    ")
    );
    Ok(html.replacen("</head>", &format!("{head}</head>"), 1))
}

/// The file for `page`, made from the `shell`.
fn html(shell: &str, page: &Page) -> Result<String, String> {
    let title = escape(&page.words.title);
    let description = escape(page.words.description.as_deref().unwrap_or_default());
    let html = replace(shell, "<title>", "</title>", &title)?;
    let html = replace(
        &html,
        "<meta name=\"description\" content=\"",
        "\"",
        &description,
    )?;
    let html = replace(
        &html,
        "<div id=\"first-paint\">",
        "</div>",
        &body(&page.route),
    )?;

    let mut head = String::new();
    let mut line = |text: std::fmt::Arguments<'_>| {
        let _ = writeln!(head, "    {text}");
    };
    if let Some(url) = canonical_url(&page.route) {
        let kind = match page.route {
            Route::Recipe { .. } => "article",
            _ => "website",
        };
        line(format_args!("<link rel=\"canonical\" href=\"{url}\">"));
        for (name, content) in [
            ("og:type", kind),
            ("og:site_name", "Cookbook"),
            ("og:title", &title),
            ("og:description", &description),
            ("og:url", &url),
        ] {
            line(format_args!(
                "<meta property=\"{name}\" content=\"{content}\">"
            ));
        }
        line(format_args!(
            "<meta name=\"twitter:card\" content=\"summary\">"
        ));
        if !page.listed && !matches!(page.route, Route::Book { .. }) {
            line(format_args!("<meta name=\"robots\" content=\"noindex\">"));
        }
    }
    if let Some(path) = &page.markdown {
        line(format_args!(
            "<link rel=\"alternate\" type=\"text/markdown\" href=\"{path}\">"
        ));
    }
    if let Some(path) = &page.needs {
        line(format_args!(
            "<link rel=\"preload\" as=\"fetch\" href=\"{path}\" crossorigin>"
        ));
    }
    if let Some(data) = &page.data {
        // `<` can't end the script early.
        let data = data.to_string().replace('<', "\\u003c");
        line(format_args!(
            "<script type=\"application/ld+json\">{data}</script>"
        ));
    }
    Ok(html.replacen("</head>", &format!("{head}</head>"), 1))
}

/// `robots.txt` (WEB-105, WEB-206): everyone but the training crawlers.
fn robots() -> String {
    let mut out = String::new();
    for bot in TRAINING_CRAWLERS {
        let _ = write!(out, "User-agent: {bot}\nDisallow: /\n\n");
    }
    let _ = write!(
        out,
        "User-agent: *\nAllow: /\n\nSitemap: {CANONICAL_ORIGIN}/sitemap.xml\n"
    );
    out
}

/// `sitemap.xml` (WEB-105), with `lastmod` the day of the commit deployed.
fn sitemap(pages: &[Page], lastmod: &str) -> String {
    let mut out = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n",
    );
    for url in pages.iter().filter_map(Page::address) {
        let _ = writeln!(
            out,
            "  <url><loc>{url}</loc><lastmod>{lastmod}</lastmod></url>"
        );
    }
    out.push_str("</urlset>\n");
    out
}

/// `llms.txt` (WEB-202): what the site is, and its pages as Markdown.
fn llms(pages: &[Page]) -> String {
    let mut out = format!(
        "# The Engineer's 365 Cookbook\n\n\
         > A recipe for every day of the year, and a meal plan with one shopping list for every \
         ISO week. Free, with no ads and no account needed. Some days are still placeholders: \
         they say so, and are left out here.\n\n\
         Every recipe and plan is also Markdown, at its address with `.md` after it.\n\n\
         ## Pages\n\n\
         - [Home]({CANONICAL_ORIGIN}/): today's dinner and this week's plan\n\
         - [The book]({CANONICAL_ORIGIN}/book): the cookbook as it will print, and \
         [every written recipe in one Markdown file]({CANONICAL_ORIGIN}{BOOK_PATH})\n\
         - [Privacy]({CANONICAL_ORIGIN}/privacy): what the site keeps and sends\n"
    );
    let mut section = |heading: &str, is_in: fn(&Route) -> bool| {
        let _ = write!(out, "\n## {heading}\n\n");
        for page in pages
            .iter()
            .filter(|page| page.listed && is_in(&page.route))
        {
            let (Some(path), Some(what)) = (&page.markdown, &page.words.description) else {
                continue;
            };
            let name = page.words.title.trim_end_matches(" · Cookbook");
            let _ = writeln!(out, "- [{name}]({CANONICAL_ORIGIN}{path}): {what}");
        }
    };
    section("Weekly plans", |route| matches!(route, Route::Plan { .. }));
    section("Recipes", |route| matches!(route, Route::Recipe { .. }));
    out
}

/// The name of the wasm file the page `index` starts, checked to hold no
/// recipe: a use of the embedded content in the browser build would bring
/// all of it back into every visit.
fn wasm(folder: &Path, index: &str) -> Result<String, Box<dyn Error>> {
    // `dx` leaves an earlier build's files next to this one's, so follow the
    // page to its script, and the script to its wasm.
    let assets = folder.join("assets");
    let mut names = Vec::new();
    for entry in fs::read_dir(&assets)? {
        names.push(entry?.file_name().to_string_lossy().into_owned());
    }
    let named_in = |text: &str, ending: &str| {
        let mut named = names
            .iter()
            .filter(|name| name.ends_with(ending) && text.contains(name.as_str()));
        named
            .next()
            .ok_or_else(|| format!("the page leads to no {ending} file in assets"))
    };
    let script = fs::read_to_string(assets.join(named_in(index, ".js")?))?;
    let name = named_in(&script, ".wasm")?;
    let step = recipe_files()
        .into_iter()
        .find_map(|(day, _)| recipe(day)?.instructions.into_iter().next())
        .ok_or("no recipe has a step")?;
    let bytes = fs::read(assets.join(name))?;
    if bytes
        .windows(step.len())
        .any(|window| window == step.as_bytes())
    {
        return Err(format!("{name} has the recipes inside; fetch them (src/content.rs)").into());
    }
    Ok(name.clone())
}

fn write_site(folder: &Path, lastmod: &str) -> Result<(), Box<dyn Error>> {
    let index = fs::read_to_string(folder.join("index.html"))?;
    let shell = shell(&index, &wasm(folder, &index)?)?;
    let pages = pages();
    for page in &pages {
        files::put(folder, &page.file(), &html(&shell, page)?)?;
    }
    files::write(folder)?;
    let themes: Vec<&str> = STANDARD_THEMES.iter().map(|(name, _)| *name).collect();
    for (path, text) in [
        (THEME_PATH, head_script(DEFAULT_THEME, &themes)),
        ("/robots.txt", robots()),
        ("/sitemap.xml", sitemap(&pages, lastmod)),
        ("/llms.txt", llms(&pages)),
    ] {
        files::put(folder, path, &text)?;
    }
    println!("cookbook site: {} pages", pages.len());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What `dx bundle` makes of `index.html`.
    fn built() -> String {
        let links: String = [
            "book", "header", "home", "plan", "privacy", "recipe", "sidebar", "base", "tokens",
        ]
        .iter()
        .map(|name| {
            format!(
                "<link rel=\"stylesheet\" href=\"/./assets/{name}-dxh1.css\" type=\"text/css\">"
            )
        })
        .collect();
        include_str!("../index.html").replace("</head>", &format!("{links}</head>"))
    }

    fn page(path: &str) -> String {
        let shell = shell(&built(), "web_bg-dxh1.wasm").unwrap();
        let pages = pages();
        let page = pages
            .iter()
            .find(|page| page.route.to_string() == path)
            .unwrap();
        html(&shell, page).unwrap()
    }

    #[test]
    fn a_recipe_reads_in_full_with_no_app() {
        let html = page("/recipe/357");
        for words in [
            "<title>Classic Pot Roast with Carrots and Potatoes · Cookbook</title>",
            "<link rel=\"canonical\" href=\"https://cookbook.jimhillr.com/recipe/357\">",
            "<meta property=\"og:title\" content=\"Classic Pot Roast",
            "content=\"The Sunday dinner that cooks itself",
            "3 lb boneless beef chuck roast",
            "<link rel=\"alternate\" type=\"text/markdown\" href=\"/recipe/357.md\">",
            "<link rel=\"preload\" as=\"fetch\" href=\"/recipe/357.md\" crossorigin>",
            "\"@type\":\"Recipe\"",
            "\"cookTime\":\"PT210M\"",
        ] {
            assert!(html.contains(words), "{words}: {html}");
        }
        assert!(!html.contains(crate::first_paint::WAITING_CLASS));
        assert!(!html.contains("noindex"));
    }

    /// It is read on a day nobody knows at release, so it can't name one.
    #[test]
    fn no_page_says_what_day_it_is() {
        for path in ["/", "/recipe/357", "/plan/50", "/404"] {
            let html = page(path);
            for words in ["<time", "aria-current=\"date\"", "today-badge"] {
                assert!(!html.contains(words), "{path} has {words}");
            }
        }
        assert!(page("/recipe/344").contains(">Monday · <a href=\"/plan/50\""));
        assert!(page("/plan/50").contains("(Monday)"));
    }

    #[test]
    fn nothing_can_be_pressed_before_the_app_is_there_to_answer() {
        let html = page("/book/3");
        assert!(html.contains("<button inert"), "{html}");
        for control in ["button", "input", "select"] {
            let all = html.matches(&format!("<{control}")).count();
            let inert = html.matches(&format!("<{control} inert")).count();
            assert_eq!(all, inert, "{control}");
        }
        assert_eq!(html.matches("class=\"book-sheet").count(), 1);
    }

    #[test]
    fn stylesheets_come_in_the_apps_order_after_the_saved_theme() {
        let html = page("/privacy");
        let at = |words: &str| {
            html.find(words)
                .unwrap_or_else(|| panic!("{words}: {html}"))
        };
        let mut before = at("<script src=\"/theme.js\">");
        for sheet in SHEETS {
            let here = at(&format!("/assets/{sheet}-dxh1.css"));
            assert!(before < here, "{sheet}");
            before = here;
        }
        assert!(html.contains("href=\"/assets/web_bg-dxh1.wasm\" crossorigin"));
        assert!(shell("<head></head>", "a.wasm").is_err());
    }

    #[test]
    fn a_missing_page_says_so_and_has_no_address() {
        let html = page("/404");
        assert!(html.contains("There is no page at this address"), "{html}");
        assert!(!html.contains("rel=\"canonical\""), "{html}");
    }

    #[test]
    fn the_sitemap_lists_what_is_real_once() {
        let pages = pages();
        let sitemap = sitemap(&pages, "2027-01-01");
        let written = pages.iter().filter(|page| page.data.is_some()).count();
        assert!(written > 1);
        for (path, listed) in [
            ("/", true),
            ("/recipe/357", true),
            ("/plan/50", true),
            ("/book", true),
            ("/book/2", false),
            ("/privacy", true),
            ("/curators", false),
            ("/404", false),
        ] {
            let url = format!("<loc>{CANONICAL_ORIGIN}{path}</loc><lastmod>2027-01-01</lastmod>");
            assert_eq!(sitemap.matches(&url).count(), usize::from(listed), "{path}");
        }
        for day in 1..=RECIPE_DAYS {
            let placeholder = recipe(day).unwrap().status == RecipeStatus::Placeholder;
            let url = format!("/recipe/{day}</loc>");
            assert_eq!(sitemap.contains(&url), !placeholder, "day {day}");
        }
    }

    #[test]
    fn robots_lets_agents_in_and_training_crawlers_out() {
        let robots = robots();
        assert!(robots.contains("User-agent: GPTBot\nDisallow: /\n"));
        assert!(robots.contains("User-agent: *\nAllow: /\n"));
        assert!(robots.ends_with("Sitemap: https://cookbook.jimhillr.com/sitemap.xml\n"));
    }

    #[test]
    fn llms_lists_every_page_that_has_a_markdown_copy() {
        let pages = pages();
        let llms = llms(&pages);
        assert!(llms.starts_with("# The Engineer's 365 Cookbook\n\n> "));
        for page in pages.iter().filter(|page| page.listed) {
            if let Some(path) = &page.markdown {
                assert!(
                    llms.contains(&format!("({CANONICAL_ORIGIN}{path}): ")),
                    "{path}"
                );
            }
        }
        assert!(!llms.contains("github"), "apps never link to GitHub");
    }
}
