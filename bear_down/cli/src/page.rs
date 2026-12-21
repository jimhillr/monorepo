//! The Bears' guide as HTML inside `index.html`, so the page shows the
//! week's picks before its app loads, or with JavaScript off, and search
//! engines and agents can read them (WEB-201, WEB-306 in
//! `standards/docs/web.md`). It is drawn like the app (`prerender.rs`) and
//! the app swaps it for its own once its guide has loaded.
//!
//! `bear_down page --guide <rooting.json> --index <index.html>` replaces
//! what is between [`START`] and [`END`] in the index with [`render`], and
//! puts the head's stylesheet links in cascade order
//! ([`order_stylesheets`]). The release runs it on the fresh guide before
//! `dx bundle`, then again on the bundled `index.html` for the links dx
//! adds; the committed `web/index.html` holds the committed sample's, and
//! a test keeps the two in step.

use std::path::Path;

use anyhow::{Context, bail};

use crate::prerender::{escape, render};
use crate::rooting::Guide;

/// Marks where the rendered guide starts in `index.html`.
pub const START: &str = "<!-- prerender:start -->";
/// Marks where it ends.
pub const END: &str = "<!-- prerender:end -->";

/// Where the site is served (`DEPLOY_URL` in `cloudflare/mise.toml`).
pub const SITE_URL: &str = "https://bear-down.jimhillr.com";

/// Crawlers that collect training data, blocked in `robots.txt` (WEB-206:
/// Jim, 2026-11-28, "Agents yes, training no"). Move to
/// `standards/web.toml` when it exists.
const TRAINING_CRAWLERS: [&str; 7] = [
    "GPTBot",
    "ClaudeBot",
    "CCBot",
    "Google-Extended",
    "Applebot-Extended",
    "Bytespider",
    "meta-externalagent",
];

/// The `page` subcommand's options.
#[derive(Debug, PartialEq)]
pub struct Args {
    /// The guide to render.
    guide: String,
    /// The `index.html` to write it into.
    index: String,
    /// Where to write `robots.txt`, `sitemap.xml`, `llms.txt`, the schedule
    /// (`schedule.html`), the money and help pages (`money.html`,
    /// `help.html` and `help/`) and the static pages'
    /// stylesheet and script (`pages.css`, `pages.js`), if anywhere.
    site: Option<String>,
}

/// Reads `--guide <path> --index <path>`.
pub fn parse_args(args: impl IntoIterator<Item = String>) -> anyhow::Result<Args> {
    let (mut guide, mut index, mut site) = (None, None, None);
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        let mut value = || args.next().with_context(|| format!("{arg} needs a value"));
        match arg.as_str() {
            "--guide" => guide = Some(value()?),
            "--index" => index = Some(value()?),
            "--site" => site = Some(value()?),
            other => bail!(
                "unknown argument {other:?}\nusage: bear_down page --guide <rooting.json> --index <index.html> [--site <dir>]"
            ),
        }
    }
    Ok(Args {
        guide: guide.context("bear_down page needs --guide <rooting.json>")?,
        index: index.context("bear_down page needs --index <index.html>")?,
        site,
    })
}

/// Renders the guide at `args.guide` into `args.index`.
pub fn run(args: &Args) -> anyhow::Result<()> {
    let json = std::fs::read_to_string(&args.guide)
        .with_context(|| format!("couldn't read {}", args.guide))?;
    let guide: Guide =
        serde_json::from_str(&json).with_context(|| format!("{} isn't a guide", args.guide))?;
    let index = Path::new(&args.index);
    let html =
        std::fs::read_to_string(index).with_context(|| format!("couldn't read {}", args.index))?;
    let filled = fill(&html, &guide)?;
    std::fs::write(index, &filled).with_context(|| format!("couldn't write {}", args.index))?;
    eprintln!(
        "bear_down: wrote the {} guide into {}",
        guide.team, args.index
    );
    if let Some(dir) = &args.site {
        for (name, text) in [
            ("robots.txt", robots()),
            ("sitemap.xml", sitemap(&guide)),
            ("llms.txt", llms()),
            ("money.html", crate::money::page()),
            (
                "pages.css",
                crate::money::stylesheet(&head_stylesheets(&filled)),
            ),
            ("pages.js", crate::chrome::script()),
            (
                crate::week_page::FILE,
                crate::week_page::page(
                    &filled,
                    &guide,
                    crate::week_page::stylesheet(Path::new(dir)).as_deref(),
                )?,
            ),
        ] {
            let path = Path::new(dir).join(name);
            std::fs::write(&path, text)
                .with_context(|| format!("couldn't write {}", path.display()))?;
        }
        crate::help::write(Path::new(dir))?;
        eprintln!(
            "bear_down: wrote robots.txt, sitemap.xml, llms.txt, the schedule, money and help pages and their pages.css and pages.js to {dir}"
        );
    }
    Ok(())
}

/// `robots.txt`: search engines and agents a person sent are welcome,
/// training crawlers are not (WEB-105, WEB-206).
pub fn robots() -> String {
    let mut text = String::new();
    for bot in TRAINING_CRAWLERS {
        text.push_str("User-agent: ");
        text.push_str(bot);
        text.push_str("\nDisallow: /\n\n");
    }
    text.push_str("User-agent: *\nAllow: /\n\nSitemap: ");
    text.push_str(SITE_URL);
    text.push_str("/sitemap.xml\n");
    text
}

/// `sitemap.xml`: the guide and the schedule, last changed when they were
/// built, the standings, injuries and league stats pages, built with it, and the
/// money page
/// (WEB-105).
pub fn sitemap(guide: &Guide) -> String {
    let lastmod = guide.generated_at.get(..10).unwrap_or(&guide.generated_at);
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n  <url>\n    <loc>{SITE_URL}/</loc>\n    <lastmod>{}</lastmod>\n  </url>\n  <url>\n    <loc>{SITE_URL}{}</loc>\n    <lastmod>{}</lastmod>\n  </url>\n  <url>\n    <loc>{SITE_URL}{}</loc>\n    <lastmod>{}</lastmod>\n  </url>\n  <url>\n    <loc>{SITE_URL}{}</loc>\n    <lastmod>{}</lastmod>\n  </url>\n  <url>\n    <loc>{SITE_URL}{}</loc>\n    <lastmod>{}</lastmod>\n  </url>\n  <url>\n    <loc>{SITE_URL}{}</loc>\n  </url>\n</urlset>\n",
        escape(lastmod),
        crate::week_page::PATH,
        escape(lastmod),
        crate::standings::PATH,
        escape(lastmod),
        crate::injuries::PATH,
        escape(lastmod),
        crate::stats::PATH,
        escape(lastmod),
        crate::money::PATH,
    )
}

/// `llms.txt` (llmstxt.org, WEB-202): what the site is and where its data
/// is, for agents.
pub fn llms() -> String {
    const HELP: &str = crate::help::PATH;
    format!(
        "# Bear Down

> A weekly NFL rooting guide: which of this week's games to root for to help a team's Super Bowl and playoff odds, ranked and explained from 100,000 simulated seasons. It is rebuilt from nflverse results every 10 minutes while games finish on game days.

The page opens on the Chicago Bears; `?team=KC` (any nflverse abbreviation) opens another team's guide. The guides are plain JSON on the same site.

## Data

- [This week's Bears guide]({SITE_URL}/rooting.json): the record, odds and every game of the week with its swing on each goal and why, as JSON
- [Another team's guide]({SITE_URL}/teams/KC.json): the same for any team, by nflverse abbreviation (KC is the Chiefs)
- [This week's schedule]({SITE_URL}/schedule): every game of the week in kickoff order with its time, betting line, our win chance, its channel and how much it matters to the Bears, as HTML (`?team=KC` for another team once the page runs)
- [Standings]({SITE_URL}/standings): every division and both conferences' playoff seeding, with the tiebreaker that decides each tie and who has clinched or is eliminated, as HTML
- [Injury reports]({SITE_URL}/injuries): each team's injury report for this week's games (player, position, injury, practice and game status) from nflverse, as HTML; the same as JSON at [injuries.json]({SITE_URL}/injuries.json)
- [Stats]({SITE_URL}/stats.json): every team's season stats with its league rank, its last game and its leaders, from nflverse, as JSON (`bear-down-stats/1`); also as HTML at {SITE_URL}/stats and {SITE_URL}/stats/CHI

## Optional

- [Past weeks]({SITE_URL}/archive/index.json): the Bears' guides for this season's played weeks, rebuilt with today's model
- [User guide]({SITE_URL}{HELP}): getting started, picking a team, what is stored and sent, and getting help; its other pages are [the rooting guide]({SITE_URL}{HELP}/rooting-guide) (reading the picks, telling us a verdict is wrong, how fresh and accurate the odds are), [watching the games]({SITE_URL}{HELP}/watching) and [standings, injuries and stats]({SITE_URL}{HELP}/standings-injuries-stats)
"
    )
}

/// `index` with the rendered guide between its markers.
pub fn fill(index: &str, guide: &Guide) -> anyhow::Result<String> {
    fill_with(index, &render(guide))
}

/// `index` with `html` between its markers, its head's stylesheets in
/// cascade order: the guide on `/`, the week ahead on `/schedule`
/// (`week_page.rs`).
pub fn fill_with(index: &str, html: &str) -> anyhow::Result<String> {
    let start = index
        .find(START)
        .context("the index has no prerender:start marker")?;
    let end = index[start..]
        .find(END)
        .map(|at| start + at)
        .context("the index has no prerender:end marker after prerender:start")?;
    Ok(order_stylesheets(&format!(
        "{}{START}\n{html}{}",
        &index[..start],
        &index[end..]
    )))
}

/// The stylesheets linked in `html`'s head, in order: run on the bundled
/// `index.html` after [`order_stylesheets`], the app's own sheet, the design
/// system's fonts and tokens, Bear Down's theme and the design system's
/// base, under the hashed names `dx bundle` gave them. The static pages
/// import them (`pages.css`), so they look like the app (decision 0021,
/// part 5).
pub fn head_stylesheets(html: &str) -> Vec<String> {
    let head = html.find("</head>").map_or("", |end| &html[..end]);
    head.split("<link ")
        .skip(1)
        .filter(|link| {
            let tag = link.split('>').next().unwrap_or_default();
            tag.contains("rel=\"stylesheet\"")
        })
        .filter_map(|link| link.split("href=\"").nth(1)?.split('"').next())
        .map(str::to_string)
        .collect()
}

/// The stylesheets `dx bundle` writes into the head (static head, from
/// `web/src/main.rs` and `design_system_dioxus`'s `static-head` feature),
/// and the fonts `index.html` links, put in the order the running app
/// ends up with: the page's own sheet first (Dioxus puts `App`'s link
/// ahead of the ones `Stylesheets` adds), then fonts, tokens, the theme
/// and base. The app links them all again at run time in that order, so
/// the cascade, and the look, is the same before and after it starts. dx
/// writes them sorted by source path instead.
pub fn order_stylesheets(html: &str) -> String {
    const ORDER: [&str; 5] = ["style-", "fonts.css", "tokens-", "theme-", "base-"];
    const LINK: &str = "<link rel=\"stylesheet\"";
    let Some(head_end) = html.find("</head>") else {
        return html.to_string();
    };
    let (head, rest) = html.split_at(head_end);
    let mut links: Vec<&str> = Vec::new();
    let mut kept = String::new();
    let mut tail = head;
    while let Some(at) = tail.find(LINK) {
        let Some(len) = tail[at..].find('>') else {
            break;
        };
        let end = at + len + 1;
        links.push(&tail[at..end]);
        // A link on a line of its own takes its line with it.
        let before = &tail[..at];
        let line_start = before.rfind('\n').map_or(0, |i| i + 1);
        if before[line_start..].trim().is_empty() && tail[end..].starts_with('\n') {
            kept += &before[..line_start];
            tail = &tail[end + 1..];
        } else {
            kept += before;
            tail = &tail[end..];
        }
    }
    kept += tail;
    let rank = |link: &str| {
        let file = link
            .split("href=\"")
            .nth(1)
            .and_then(|href| href.split('"').next())
            .and_then(|href| href.rsplit('/').next())
            .unwrap_or_default();
        ORDER
            .iter()
            .position(|prefix| file.starts_with(prefix))
            .unwrap_or(ORDER.len())
    };
    links.sort_by_key(|link| rank(link));
    let mut out = kept;
    for link in links {
        if !out.ends_with('\n') {
            out.push('\n');
        }
        out += "    ";
        out += link;
        out.push('\n');
    }
    out + rest
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Guide {
        let json = include_str!("../../web/public/rooting.json");
        match serde_json::from_str(json) {
            Ok(guide) => guide,
            Err(error) => panic!("the sample guide should parse: {error}"),
        }
    }

    #[test]
    fn the_committed_index_holds_the_sample_guide() {
        let index = include_str!("../../web/index.html");
        let filled = fill(index, &sample()).unwrap_or_default();
        assert!(
            filled == index,
            "web/index.html is out of step with web/public/rooting.json: run `cargo run -p bear_down_cli -- page --guide web/public/rooting.json --index web/index.html` from bear_down/"
        );
    }

    #[test]
    fn filling_twice_changes_nothing() {
        let index = format!("<body>\n{START}\nold\n{END}\n<div id=\"main\"></div></body>");
        let once = fill(&index, &sample()).unwrap_or_default();
        assert_eq!(fill(&once, &sample()).unwrap_or_default(), once);
        // "fold" is a class in the guide, so look for the old line itself.
        assert!(!once.contains("\nold\n"));
        assert!(fill("<body></body>", &sample()).is_err());
    }

    #[test]
    fn sorts_the_head_stylesheets_into_the_apps_order() {
        let bundled = "<head>\n    <title>t</title>\n    <link rel=\"stylesheet\" href=\"/assets/design-system-fonts/fonts.css\">\n<link rel=\"preload\" as=\"script\" href=\"/a.js\"><link rel=\"stylesheet\" href=\"/./assets/theme-dxh1.css\" type=\"text/css\"><link rel=\"stylesheet\" href=\"/./assets/style-dxh2.css\" type=\"text/css\"><link rel=\"stylesheet\" href=\"/./assets/base-dxh3.css\" type=\"text/css\"><link rel=\"stylesheet\" href=\"/./assets/tokens-dxh4.css\" type=\"text/css\"></head>\n<body></body>";
        let sorted = order_stylesheets(bundled);
        let files: Vec<&str> = sorted
            .split("href=\"")
            .skip(1)
            .filter_map(|rest| rest.split('"').next())
            .filter(|href| {
                Path::new(href)
                    .extension()
                    .is_some_and(|ext| ext.eq_ignore_ascii_case("css"))
            })
            .collect();
        assert_eq!(
            files,
            [
                "/./assets/style-dxh2.css",
                "/assets/design-system-fonts/fonts.css",
                "/./assets/tokens-dxh4.css",
                "/./assets/theme-dxh1.css",
                "/./assets/base-dxh3.css",
            ]
        );
        assert!(sorted.contains("<link rel=\"preload\" as=\"script\" href=\"/a.js\">"));
        // The static pages import the same sheets in the same order, and
        // nothing else the head links (decision 0021, part 5).
        assert_eq!(head_stylesheets(&sorted), files);
        let css = crate::money::stylesheet(&head_stylesheets(&sorted));
        assert!(css.starts_with(
            "@import url(\"/./assets/style-dxh2.css\");\n@import url(\"/assets/design-system-fonts/fonts.css\");\n"
        ));
        assert!(css.contains("@import url(\"/./assets/base-dxh3.css\");\n:root"));
        assert!(
            head_stylesheets("<body><link rel=\"stylesheet\" href=\"/x.css\"></body>").is_empty()
        );
        assert!(sorted.ends_with("</head>\n<body></body>"));
        assert_eq!(order_stylesheets(&sorted), sorted);
        assert_eq!(order_stylesheets("<body></body>"), "<body></body>");
    }

    #[test]
    fn site_files_name_the_site() {
        let robots = robots();
        assert!(robots.contains("User-agent: GPTBot\nDisallow: /"));
        assert!(robots.ends_with(&format!("Sitemap: {SITE_URL}/sitemap.xml\n")));
        let sitemap = sitemap(&sample());
        assert!(sitemap.contains(&format!("<loc>{SITE_URL}/</loc>")));
        assert!(sitemap.contains("<lastmod>2026-11-26</lastmod>"));
        assert!(sitemap.contains(&format!("<loc>{SITE_URL}/money</loc>")));
        assert!(sitemap.contains(&format!("<loc>{SITE_URL}/schedule</loc>")));
        assert!(sitemap.contains(&format!("<loc>{SITE_URL}/standings</loc>")));
        assert!(sitemap.contains(&format!("<loc>{SITE_URL}/injuries</loc>")));
        assert!(sitemap.contains(&format!("<loc>{SITE_URL}/stats</loc>")));
        let llms = llms();
        assert!(llms.starts_with("# Bear Down\n\n> "));
        assert!(llms.contains("\n## Optional\n"));
        assert!(llms.contains(&format!("]({SITE_URL}/standings)")));
        assert!(llms.contains(&format!("]({SITE_URL}/schedule)")));
        assert!(llms.contains(&format!("]({SITE_URL}/injuries)")));
        assert!(llms.contains(&format!("]({SITE_URL}/stats.json)")));
    }

    #[test]
    fn escapes_text() {
        assert_eq!(escape("A & <b> \"c\""), "A &amp; &lt;b&gt; &quot;c&quot;");
    }
}
