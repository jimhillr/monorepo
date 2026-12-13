//! The Bears' guide as plain HTML inside `index.html`, so the page shows the
//! week's picks before its app loads, or with JavaScript off, and search
//! engines and agents can read them (WEB-201, WEB-306 in
//! `standards/docs/web.md`). The app removes it once it starts.
//!
//! `bear_down page --guide <rooting.json> --index <index.html>` replaces
//! what is between [`START`] and [`END`] in the index with [`render`]. The
//! deploy runs it on the fresh guide; the committed `web/index.html` holds
//! the committed sample's, and a test keeps the two in step.

use std::path::Path;

use anyhow::{Context, bail};
use bear_down_core::Team;

use crate::rooting::{GameEntry, Guide};
use crate::why;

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
    /// Where to write `robots.txt`, `sitemap.xml`, `llms.txt` and the money
    /// page (`money.html`, `pages.css`), if anywhere.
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
    std::fs::write(index, fill(&html, &guide)?)
        .with_context(|| format!("couldn't write {}", args.index))?;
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
            ("pages.css", crate::money::STYLESHEET.to_string()),
        ] {
            let path = Path::new(dir).join(name);
            std::fs::write(&path, text)
                .with_context(|| format!("couldn't write {}", path.display()))?;
        }
        eprintln!("bear_down: wrote robots.txt, sitemap.xml, llms.txt and the money page to {dir}");
    }
    Ok(())
}

/// `robots.txt`: search engines and agents a person sent are welcome,
/// training crawlers are not (WEB-105, WEB-206).
pub fn robots() -> String {
    let mut text = String::new();
    for bot in TRAINING_CRAWLERS {
        text += &format!("User-agent: {bot}\nDisallow: /\n\n");
    }
    text += &format!("User-agent: *\nAllow: /\n\nSitemap: {SITE_URL}/sitemap.xml\n");
    text
}

/// `sitemap.xml`: the guide, last changed when it was built, and the money
/// page (WEB-105).
pub fn sitemap(guide: &Guide) -> String {
    let lastmod = guide.generated_at.get(..10).unwrap_or(&guide.generated_at);
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n  <url>\n    <loc>{SITE_URL}/</loc>\n    <lastmod>{}</lastmod>\n  </url>\n  <url>\n    <loc>{SITE_URL}{}</loc>\n  </url>\n</urlset>\n",
        escape(lastmod),
        crate::money::PATH,
    )
}

/// `llms.txt` (llmstxt.org, WEB-202): what the site is and where its data
/// is, for agents.
pub fn llms() -> String {
    const REPO: &str = "https://github.com/jimhillr/monorepo/blob/main/bear_down";
    format!(
        "# Bear Down

> A weekly NFL rooting guide: which of this week's games to root for to help a team's Super Bowl and playoff odds, ranked and explained from 100,000 simulated seasons. It is rebuilt every night from nflverse results.

The page opens on the Chicago Bears; `?team=KC` (any nflverse abbreviation) opens another team's guide. The guides are plain JSON on the same site.

## Data

- [This week's Bears guide]({SITE_URL}/rooting.json): the record, odds and every game of the week with its swing on each goal and why, as JSON
- [Another team's guide]({SITE_URL}/teams/KC.json): the same for any team, by nflverse abbreviation (KC is the Chiefs)
- [Guide format]({REPO}/docs/rooting-json.md): what every field means

## Optional

- [Past weeks]({SITE_URL}/archive/index.json): the Bears' guides for this season's played weeks, rebuilt with today's model
- [User guide]({REPO}/docs/user/README.md): how to read the page, tell us a verdict is wrong and what is stored and sent
"
    )
}

/// `index` with the rendered guide between its markers.
pub fn fill(index: &str, guide: &Guide) -> anyhow::Result<String> {
    let start = index
        .find(START)
        .context("the index has no prerender:start marker")?;
    let end = index[start..]
        .find(END)
        .map(|at| start + at)
        .context("the index has no prerender:end marker after prerender:start")?;
    Ok(format!(
        "{}{START}\n{}{}",
        &index[..start],
        render(guide),
        &index[end..]
    ))
}

/// The guide as HTML: the team's record and odds, then the week's games
/// ranked by their swing on the team's Super Bowl chance, as the page
/// ranks them by default.
pub fn render(guide: &Guide) -> String {
    let nick = nickname(&guide.team);
    let odds = &guide.focus.odds;
    let record = &guide.focus.record;
    let mut html = String::from("<div id=\"prerender\" class=\"prerender\">\n");
    html += "<h1>Bear Down</h1>\n";
    html += &format!(
        "<p>Which NFL games to root for this week, for {} fans.</p>\n",
        escape(nick)
    );
    let ties = if record.ties > 0 {
        format!("-{}", record.ties)
    } else {
        String::new()
    };
    html += &format!(
        "<p>The {nick} are {}-{}{ties}. Chance to make the playoffs: {}. To win the Super Bowl: {}. Updated {} from {} simulated seasons.</p>\n",
        record.wins,
        record.losses,
        percent(odds.playoffs),
        percent(odds.champion),
        escape(&timestamp(&guide.generated_at)),
        thousands(guide.simulations),
        nick = escape(nick),
    );
    match heading(guide) {
        None => html += &format!("<p>The {} season is over.</p>\n", guide.season),
        Some(heading) => {
            html += &format!("<h2>{}: games to root for</h2>\n", escape(&heading));
            if guide.games.is_empty() {
                html += "<p>No games left this week.</p>\n";
            } else {
                html += "<ol>\n";
                for game in ranked(&guide.games) {
                    html += &format!("<li>{}</li>\n", item(game, nick));
                }
                html += "</ol>\n";
            }
        }
    }
    if let Some(watch) = &guide.watch {
        html += &watch_summary(watch, nick);
    }
    html += "<p>The full guide, with every team, the playoff and NFC North rankings and why each game matters, loads with JavaScript.</p>\n";
    html += "</div>\n";
    html
}

/// The cheapest way to watch, in one paragraph (BEAR-013).
fn watch_summary(watch: &crate::watch::Watch, nick: &str) -> String {
    let dollars = |cents: u64| format!("${}.{:02}", cents / 100, cents % 100);
    format!(
        "<h2>Watch every game</h2>\n<p>The cheapest way to watch the {}' remaining regular-season games at home, with no antenna: {} in the {} home TV market, {} out of market. Prices are before tax; check before you buy.</p>\n",
        escape(nick),
        dollars(watch.in_market.total_cents),
        escape(&watch.market.name),
        dollars(watch.out_of_market.total_cents),
    )
}

/// "Week 12" or the playoff round; `None` once the season is over.
fn heading(guide: &Guide) -> Option<String> {
    let week = guide.week?;
    Some(match guide.round.as_deref() {
        Some("wild_card") => "Wild card round".to_string(),
        Some("divisional") => "Divisional round".to_string(),
        Some("conference") => "Conference championships".to_string(),
        Some("super_bowl") => "Super Bowl".to_string(),
        _ => format!("Week {week}"),
    })
}

/// The games, biggest Super Bowl swing first; ties keep schedule order.
fn ranked(games: &[GameEntry]) -> Vec<&GameEntry> {
    let mut ranked: Vec<&GameEntry> = games.iter().collect();
    ranked.sort_by(|a, b| b.champion.swing.abs().total_cmp(&a.champion.swing.abs()));
    ranked
}

/// One game: who plays, when, and the verdict with its first reason.
fn item(game: &GameEntry, nick: &str) -> String {
    let when = match &game.gametime {
        Some(time) => format!("{}, {} ET", game.gameday, time),
        None => game.gameday.clone(),
    };
    let swing = &game.champion;
    // A lean (its direction didn't hold under every second opinion) says
    // so, as the page does.
    let verdict = match &swing.root_for {
        Some(team) => format!(
            "{} the {}: +{} on the {nick}' Super Bowl chance.",
            if swing.flips_under.is_empty() {
                "Root for"
            } else {
                "Probably"
            },
            nickname(team),
            percent(swing.swing.abs()),
        ),
        None => match swing.tier.as_str() {
            "none" => "Can't matter.".to_string(),
            "small" => "Too close to call.".to_string(),
            _ => "Doesn't matter.".to_string(),
        },
    };
    // A "doesn't matter" reason repeats the verdict, so only a pick gets one.
    let why = match (&swing.root_for, swing.why.first()) {
        (Some(_), Some(line)) => format!(" {line}"),
        _ => String::new(),
    };
    format!(
        "<strong>{} at {}</strong>, {}. {}",
        escape(nickname(&game.away)),
        escape(nickname(&game.home)),
        escape(&when),
        escape(&(verdict + &why)),
    )
}

/// The team's nickname ("Bears"), or the abbreviation if it is unknown.
fn nickname(abbr: &str) -> &str {
    match Team::from_abbr(abbr) {
        Some(team) => why::nickname(team),
        None => abbr,
    }
}

/// A probability as a percentage, as the page shows it.
fn percent(p: f64) -> String {
    let pct = p * 100.0;
    if pct >= 10.0 {
        format!("{pct:.0}%")
    } else if pct >= 1.0 {
        format!("{pct:.1}%")
    } else if pct > 0.0 {
        format!("{pct:.2}%")
    } else {
        "0%".to_string()
    }
}

/// "2026-11-24T13:05:00Z" as "2026-11-24 13:05 UTC"; anything else as given.
fn timestamp(rfc3339: &str) -> String {
    match (rfc3339.get(..10), rfc3339.get(11..16)) {
        (Some(date), Some(time)) if rfc3339.as_bytes().get(10) == Some(&b'T') => {
            format!("{date} {time} UTC")
        }
        _ => rfc3339.to_string(),
    }
}

/// 100000 as "100,000".
fn thousands(n: u32) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, digit) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(digit);
    }
    out
}

/// Text made safe inside HTML.
fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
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
    fn renders_the_cheapest_way_to_watch() -> anyhow::Result<()> {
        let mut guide = sample();
        assert!(!render(&guide).contains("Watch every game"));
        guide.watch = Some(serde_json::from_str(include_str!(
            "../../web/tests/fixtures/watch-chi.json"
        ))?);
        let html = render(&guide);
        assert!(html.contains("<h2>Watch every game</h2>"), "{html}");
        assert!(html.contains("$37.97 in the Chicago home TV market, $125.98 out of market"));
        Ok(())
    }

    #[test]
    fn renders_the_record_and_the_ranked_games() {
        let guide = sample();
        let html = render(&guide);
        assert!(html.starts_with("<div id=\"prerender\""));
        assert!(html.contains("for Bears fans"));
        assert!(html.contains(&format!(
            "<h2>Week {}: games to root for</h2>",
            guide.week.unwrap_or(0)
        )));
        assert_eq!(html.matches("<li>").count(), guide.games.len());
        let biggest = ranked(&guide.games)[0];
        let first = html.split("<li>").nth(1).unwrap_or_default();
        assert!(first.contains(&escape(nickname(&biggest.away))), "{first}");
    }

    #[test]
    fn filling_twice_changes_nothing() {
        let index = format!("<body>\n{START}\nold\n{END}\n<div id=\"main\"></div></body>");
        let once = fill(&index, &sample()).unwrap_or_default();
        assert_eq!(fill(&once, &sample()).unwrap_or_default(), once);
        assert!(!once.contains("old"));
        assert!(fill("<body></body>", &sample()).is_err());
    }

    #[test]
    fn formats_numbers_and_times() {
        assert_eq!(thousands(100_000), "100,000");
        assert_eq!(thousands(999), "999");
        assert_eq!(timestamp("2026-11-26T23:32:47Z"), "2026-11-26 23:32 UTC");
        assert_eq!(timestamp("soon"), "soon");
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
        let llms = llms();
        assert!(llms.starts_with("# Bear Down\n\n> "));
        assert!(llms.contains("\n## Optional\n"));
    }

    #[test]
    fn escapes_text() {
        assert_eq!(escape("A & <b> \"c\""), "A &amp; &lt;b&gt; &quot;c&quot;");
    }
}
