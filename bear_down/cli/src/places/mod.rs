//! A page for each of the app's own places (decision 0021, step 5):
//! `threats.html`, `schedule.html`, `watch.html` and `how-it-works.html`,
//! served at `/threats`, `/schedule`, `/watch` and `/how-it-works`. Each is the bundled
//! `index.html`, so the same app runs on it, with that place prerendered
//! in the app's markup instead of the rooting guide, and its own title,
//! description and canonical address. So each place reads before the app
//! runs, with JavaScript off and for agents (WEB-201), and the app takes
//! over without anything moving.

mod how;
mod schedule;
mod threats;
mod watch;

use std::path::Path;

use anyhow::Context;
use bear_down_core::BEARS;
use bear_down_core::cries::place_title;
use bear_down_core::nav::{ITEMS, Place};
use bear_down_core::threats::File as Threats;

use crate::page::{END, SITE_URL, START};
use crate::prerender::shell;
use crate::record::report::Report;
use crate::rooting::Guide;

pub use how::llms_line;

/// The places that get a page of their own, in the menu's order.
pub fn places() -> impl Iterator<Item = Place> {
    ITEMS.into_iter().filter(|place| place.file().is_some())
}

/// What a place reads beside the guide: the scored record for How it
/// works, and the team's threats file for Threats. Either can be missing.
#[derive(Clone, Copy, Default)]
pub struct Beside<'a> {
    pub record: Option<&'a Report>,
    pub threats: Option<&'a Threats>,
}

/// `place` as the app first draws it, inside `<div id="prerender">`.
pub fn render(guide: &Guide, place: Place, beside: Beside<'_>) -> String {
    let record = beside.record;
    let body = match place {
        Place::Threats => threats::body(guide, beside.threats),
        Place::Schedule => schedule::body(guide),
        Place::Watch => watch::body(guide),
        Place::How => how::body(record),
        _ => return crate::prerender::render(guide),
    };
    shell(guide, place, &body)
}

/// What a search result or a shared link says about `place`.
fn description(place: Place) -> &'static str {
    match place {
        Place::Threats => {
            "Your team's biggest threats in one list: what each rival's wins from here on would cost its Super Bowl chances. An estimate."
        }
        Place::Schedule => {
            "Every NFL game this week in kickoff order, with its channel and who to root for."
        }
        Place::Watch => {
            "The cheapest way to watch your team's remaining NFL games at home, and when to subscribe and cancel."
        }
        Place::How => {
            "How Bear Down's rooting odds are worked out, what the model can't see, and how accurate its published picks have been."
        }
        _ => "",
    }
}

/// `index`, the filled `index.html`, made into `place`'s page: `place`
/// between the prerender markers, its own title, description and canonical
/// address, and `stylesheet` (the place's own sheet, which the app loads
/// only when it shows) linked at the end of the head.
pub fn page(
    index: &str,
    guide: &Guide,
    place: Place,
    beside: Beside<'_>,
    stylesheet: Option<&str>,
) -> anyhow::Result<String> {
    let start = index
        .find(START)
        .context("the index has no prerender:start marker")?;
    let end = index[start..]
        .find(END)
        .map(|at| start + at)
        .context("the index has no prerender:end marker after prerender:start")?;
    let mut html = format!(
        "{}{START}\n{}{}",
        &index[..start],
        render(guide, place, beside),
        &index[end..]
    );
    // The Bears', the default team; the app sets the fan's own (`App`).
    let title = place_title(place, BEARS);
    html = set_head(&html, place.path(), &title, &title, description(place));
    if let Some(href) = stylesheet
        && let Some(at) = html.find("</head>")
    {
        html.insert_str(
            at,
            &format!("    <link rel=\"stylesheet\" href=\"{href}\">\n"),
        );
    }
    Ok(html)
}

/// `html`, made from `index.html`, with the head of the page at `path`:
/// its tab title, the title a shared link shows, its description and its
/// address. All as HTML, already escaped.
pub fn set_head(
    html: &str,
    path: &str,
    title: &str,
    shared_title: &str,
    description: &str,
) -> String {
    let url = format!("{SITE_URL}{path}");
    let mut html = set_between(html, "<title>", "</title>", title);
    for (open, value) in [
        ("<link rel=\"canonical\" href=\"", url.as_str()),
        ("<meta property=\"og:url\" content=\"", url.as_str()),
        ("<meta property=\"og:title\" content=\"", shared_title),
        ("<meta name=\"description\" content=\"", description),
        ("<meta property=\"og:description\" content=\"", description),
    ] {
        html = set_between(&html, open, "\"", value);
    }
    html
}

/// `html` with what follows the first `open` outside a comment, up to
/// `close`, set to `value`; unchanged when there is none. A comment that
/// names a tag isn't the tag: writing there would cut off the comment's
/// own end and hide the rest of the head.
fn set_between(html: &str, open: &str, close: &str, value: &str) -> String {
    let Some(at) = find_outside_comments(html, open).map(|at| at + open.len()) else {
        return html.to_string();
    };
    let Some(len) = html[at..].find(close) else {
        return html.to_string();
    };
    format!("{}{value}{}", &html[..at], &html[at + len..])
}

/// Where `needle` first is in `html`, leaving out comments.
fn find_outside_comments(html: &str, needle: &str) -> Option<usize> {
    let mut from = 0;
    loop {
        let comment = html[from..].find("<!--").map_or(html.len(), |at| from + at);
        if let Some(at) = html[from..comment].find(needle) {
            return Some(from + at);
        }
        from = comment + html[comment..].find("-->")? + "-->".len();
    }
}

/// The bundled stylesheet in `dir/assets` whose name starts with `stem`
/// (`week_ahead-dxh….css`), as the address the page links it at.
fn bundled_sheet(dir: &Path, stem: &str) -> Option<String> {
    let mut names: Vec<String> = std::fs::read_dir(dir.join("assets"))
        .ok()?
        .filter_map(|entry| entry.ok()?.file_name().into_string().ok())
        .filter(|name| name.starts_with(&format!("{stem}-")) && name.ends_with(".css"))
        .collect();
    names.sort();
    names.pop().map(|name| format!("/assets/{name}"))
}

/// The guide's team's threats file in `dir`, where `bear_down threats
/// --site` wrote it before this ran; `None`, said on stderr, when it isn't
/// there or isn't one. Threats then says the list couldn't be worked out,
/// and the build goes on.
fn read_threats(dir: &Path, team: &str) -> Option<Threats> {
    let path = dir.join(format!("threats/{team}.json"));
    let read = std::fs::read_to_string(&path)
        .map_err(|error| error.to_string())
        .and_then(|json| Threats::parse(&json));
    read.map_err(|error| eprintln!("bear_down: Threats without {}: {error}", path.display()))
        .ok()
}

/// Writes each place's page into `dir`, from the filled `index`.
pub fn write(
    dir: &Path,
    index: &str,
    guide: &Guide,
    record: Option<&Report>,
) -> anyhow::Result<()> {
    let threats = read_threats(dir, &guide.team);
    let beside = Beside {
        record,
        threats: threats.as_ref(),
    };
    for place in places() {
        let sheet = match place {
            Place::Schedule => bundled_sheet(dir, "week_ahead"),
            _ => None,
        };
        let html = page(index, guide, place, beside, sheet.as_deref())?;
        let file = place.file().unwrap_or_default();
        let path = dir.join(file);
        std::fs::write(&path, html)
            .with_context(|| format!("couldn't write {}", path.display()))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn guide() -> Guide {
        serde_json::from_str(include_str!("../../../web/public/rooting.json"))
            .unwrap_or_else(|error| panic!("the sample guide should parse: {error}"))
    }

    fn threats() -> Threats {
        Threats::parse(include_str!("../../../web/tests/fixtures/threats-chi.json"))
            .unwrap_or_else(|error| panic!("{error}"))
    }

    fn record() -> Report {
        serde_json::from_str(include_str!("../../../web/public/record.json"))
            .unwrap_or_else(|error| panic!("the sample record should parse: {error}"))
    }

    #[test]
    fn each_page_is_the_index_with_its_place_prerendered() -> anyhow::Result<()> {
        let index = include_str!("../../../web/index.html");
        let (guide, record, threats) = (guide(), record(), threats());
        let beside = Beside {
            record: Some(&record),
            threats: Some(&threats),
        };
        let pages: Vec<(Place, String)> = places()
            .map(|place| Ok((place, page(index, &guide, place, beside, None)?)))
            .collect::<anyhow::Result<_>>()?;
        assert_eq!(
            pages.iter().map(|(place, _)| *place).collect::<Vec<_>>(),
            [Place::Threats, Place::Schedule, Place::Watch, Place::How]
        );
        for (place, html) in &pages {
            // The same app runs on it: everything outside the markers and
            // the head's words is the index's.
            assert!(html.ends_with(&index[index.find(END).unwrap_or_default()..]));
            assert!(html.contains(&format!(
                "<link rel=\"canonical\" href=\"{SITE_URL}{}\">",
                place.path()
            )));
            assert!(html.contains(&format!("<title>{}: Bear Down</title>", place.label())));
            assert!(html.contains(&format!(
                "<a href=\"{}\" aria-current=\"page\">{}</a>",
                place.path(),
                place.label()
            )));
            assert_eq!(html.matches("aria-current=\"page\"").count(), 1);
            assert!(
                !html.contains("<li class=\"game"),
                "{place:?} has the guide's cards"
            );
        }
        assert!(pages[0].1.contains("id=\"threats\""));
        assert!(pages[1].1.contains("id=\"week-ahead\""));
        assert!(pages[2].1.contains("id=\"watch\""));
        assert!(pages[3].1.contains("<h3>This season's record</h3>"));
        Ok(())
    }

    /// What a browser or a crawler reads: `html` without its comments.
    fn without_comments(html: &str) -> String {
        let mut read = String::new();
        let mut rest = html;
        while let Some((before, comment)) = rest.split_once("<!--") {
            read.push_str(before);
            rest = comment.split_once("-->").map_or("", |(_, after)| after);
        }
        read + rest
    }

    #[test]
    fn each_page_has_its_own_head_outside_comments() -> anyhow::Result<()> {
        let bundled = include_str!("../../../web/index.html");
        // The second index names a tag in a comment above the real one.
        let commented = bundled.replacen(
            "<title>",
            "<!-- fills <title> and <link rel=\"canonical\" href=\" -->\n<title>",
            1,
        );
        for index in [bundled, &commented] {
            for place in places() {
                let html =
                    without_comments(&page(index, &guide(), place, Beside::default(), None)?);
                let (head, _) = html.split_once("</head>").context("no head")?;
                let title = format!("{}: Bear Down", place.label());
                let url = format!("{SITE_URL}{}", place.path());
                let description = description(place);
                for tag in [
                    format!("<title>{title}</title>"),
                    format!("<meta name=\"description\" content=\"{description}\">"),
                    format!("<link rel=\"canonical\" href=\"{url}\">"),
                    format!("<meta property=\"og:title\" content=\"{title}\">"),
                    format!("<meta property=\"og:description\" content=\"{description}\">"),
                    format!("<meta property=\"og:url\" content=\"{url}\">"),
                    "<link rel=\"icon\" ".to_string(),
                ] {
                    assert_eq!(head.matches(&tag).count(), 1, "{place:?}: {tag}");
                }
            }
        }
        Ok(())
    }

    /// `web/tests/prerender.spec.ts` serves each place's page from the dev
    /// server's index with these in it, so it checks the app against what
    /// the deploy writes. They are the sample guide's, with the watch plan
    /// fixture the watch tests use.
    #[test]
    fn the_committed_fixtures_are_the_sample_places() -> anyhow::Result<()> {
        let mut guide = guide();
        guide.watch = Some(serde_json::from_str(include_str!(
            "../../../web/tests/fixtures/watch-chi.json"
        ))?);
        let (record, threats) = (record(), threats());
        let beside = Beside {
            record: Some(&record),
            threats: Some(&threats),
        };
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../web/tests/fixtures/prerender");
        for place in places() {
            let path = dir.join(place.file().unwrap_or_default());
            let html = render(&guide, place, beside);
            if std::env::var_os("BEAR_DOWN_BLESS").is_some() {
                std::fs::create_dir_all(&dir)?;
                std::fs::write(&path, &html)?;
            }
            let committed = std::fs::read_to_string(&path).unwrap_or_default();
            assert!(
                crate::prerender::same_page(&committed, &html),
                "{} is out of step with the CLI: run `BEAR_DOWN_BLESS=1 cargo test -p bear_down_cli places` from bear_down/",
                path.display()
            );
        }
        Ok(())
    }

    #[test]
    fn the_schedule_page_links_its_own_stylesheet() -> anyhow::Result<()> {
        let index = "<head>\n<title>x</title>\n</head>\n<body>\n<!-- prerender:start -->\n<!-- prerender:end -->\n</body>";
        let html = page(
            index,
            &guide(),
            Place::Schedule,
            Beside::default(),
            Some("/assets/week_ahead-dxh1.css"),
        )?;
        assert!(html.contains(
            "<title>Schedule: Bear Down</title>\n    <link rel=\"stylesheet\" href=\"/assets/week_ahead-dxh1.css\">\n</head>"
        ));
        let dir = std::env::temp_dir().join(format!("bear-down-places-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("assets"))?;
        std::fs::write(dir.join("assets/week_ahead-dxhabc.css"), "")?;
        std::fs::write(dir.join("assets/style-dxhdef.css"), "")?;
        assert_eq!(
            bundled_sheet(&dir, "week_ahead").as_deref(),
            Some("/assets/week_ahead-dxhabc.css")
        );
        write(&dir, index, &guide(), None)?;
        for place in places() {
            assert!(dir.join(place.file().unwrap_or_default()).exists());
        }
        std::fs::remove_dir_all(&dir)?;
        Ok(())
    }
}
