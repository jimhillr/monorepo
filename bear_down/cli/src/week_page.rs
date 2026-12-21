//! The menu's Schedule as its own page, `schedule.html` at `/schedule`
//! (decision 0021, redesign step 5), with the week ahead (BEAR-018,
//! decision 0018) written in, so the week's games read before the app
//! runs, with JavaScript off and for agents (WEB-201). It is the bundled
//! `index.html` with the schedule in place of the rooting guide, so the
//! app starts on it and takes over, as on `/`.
//!
//! Keep the markup in step with `WeekAhead`, `WeekGame` and `FinalGame`
//! in `web/src/week_ahead.rs` and `web/src/week_final.rs`.

use std::fmt::Write as _;
use std::path::Path;

use bear_down_core::Setting;
use bear_down_core::kickoff;
use bear_down_core::lean_line;
use bear_down_core::names::nickname;
use bear_down_core::nav::Place;

use crate::page::SITE_URL;
use crate::prerender::{escape, masthead, percent, timestamp, when};
use crate::rooting::{GameEntry, Guide};
use crate::week_ahead::{PlayedEntry, Tv};

/// Where the page is served.
pub const PATH: &str = "/schedule";

/// The file `bear_down page --site` writes.
pub const FILE: &str = "schedule.html";

/// The schedule's page: `index`, the filled and bundled `index.html`, with
/// the week ahead in place of the rooting guide, its own address in the
/// head, and the week ahead's stylesheet (`week_ahead-*.css`, which the
/// app otherwise loads only on this view) linked for first paint.
pub fn page(index: &str, guide: &Guide, stylesheet: Option<&str>) -> anyhow::Result<String> {
    let mut html = crate::page::fill_with(index, &render(guide))?;
    for attr in ["rel=\"canonical\" href=", "property=\"og:url\" content="] {
        html = html.replace(
            &format!("{attr}\"{SITE_URL}/\""),
            &format!("{attr}\"{SITE_URL}{PATH}\""),
        );
    }
    if let Some(href) = stylesheet
        && let Some(end) = html.find("</head>")
    {
        html.insert_str(
            end,
            &format!("    <link rel=\"stylesheet\" href=\"{}\">\n", escape(href)),
        );
    }
    Ok(html)
}

/// The week ahead's stylesheet in the bundle at `site`, as the address the
/// page links: `dx bundle` names it `week_ahead-<hash>.css` in `assets/`.
pub fn stylesheet(site: &Path) -> Option<String> {
    let mut found: Vec<String> = std::fs::read_dir(site.join("assets"))
        .ok()?
        .filter_map(|entry| entry.ok()?.file_name().into_string().ok())
        .filter(|name| name.starts_with("week_ahead-") && name.ends_with(".css"))
        .collect();
    found.sort();
    found.pop().map(|name| format!("/assets/{name}"))
}

/// The schedule as the app first draws it, inside `<div id="prerender">`.
pub fn render(guide: &Guide) -> String {
    let mut html = String::from("<div id=\"prerender\" class=\"prerender\">\n");
    html += &masthead(guide, Place::Schedule);
    html += "<main>\n";
    html += &week_ahead(guide);
    html += "<noscript><p class=\"status\">Picking a team and the rest of the site need JavaScript.</p></noscript>\n";
    html += "</main>\n</div>\n";
    html
}

/// One row of the week, as `Row` in `web/src/week_ahead.rs`.
enum Row<'a> {
    Upcoming(&'a GameEntry),
    Final(&'a PlayedEntry),
}

impl Row<'_> {
    fn gameday(&self) -> &str {
        match self {
            Row::Upcoming(game) => &game.gameday,
            Row::Final(game) => &game.gameday,
        }
    }

    fn gametime(&self) -> Option<&str> {
        match self {
            Row::Upcoming(game) => game.gametime.as_deref(),
            Row::Final(game) => game.gametime.as_deref(),
        }
    }
}

/// Every game of the week in kickoff order, split by day, as the app's
/// `kickoff_order` and `by_day` do.
fn days(guide: &Guide) -> Vec<(String, Vec<Row<'_>>)> {
    let mut rows: Vec<Row<'_>> = guide
        .played
        .iter()
        .map(Row::Final)
        .chain(guide.games.iter().map(Row::Upcoming))
        .collect();
    rows.sort_by(|a, b| {
        (a.gameday(), a.gametime().is_none(), a.gametime()).cmp(&(
            b.gameday(),
            b.gametime().is_none(),
            b.gametime(),
        ))
    });
    let mut days: Vec<(String, Vec<Row<'_>>)> = Vec::new();
    for row in rows {
        let day = kickoff::label(row.gameday(), None);
        match days.last_mut() {
            Some((last, list)) if *last == day => list.push(row),
            _ => days.push((day, vec![row])),
        }
    }
    days
}

/// The section `WeekAhead` draws.
fn week_ahead(guide: &Guide) -> String {
    let nick = escape(nickname(&guide.team));
    let mut html = format!(
        "<section class=\"week-ahead\" id=\"week-ahead\" aria-labelledby=\"week-ahead-title\"><h2 id=\"week-ahead-title\">The week ahead: {}</h2><p class=\"explain\">Every game this week in kickoff order, with who shows it and how much it matters to the {nick}. Tap a finished game for what we said before it. Times are US Eastern.</p>",
        escape(&when(guide))
    );
    let days = days(guide);
    if days.is_empty() {
        html += "<p class=\"status\">No games this week.</p>";
    }
    for (day, rows) in days {
        let _ = write!(
            html,
            "<h3 class=\"week-day\">{}</h3><ul class=\"week-games\">",
            escape(&day)
        );
        for row in rows {
            html += &match row {
                Row::Upcoming(game) => upcoming(guide, game),
                Row::Final(game) => finished(guide, game),
            };
        }
        html += "</ul>";
    }
    let _ = writeln!(
        html,
        "<p class=\"week-source privacy\">Schedule, kickoff times and betting lines from nflverse (CC-BY-4.0); win chances and picks are ours. Updated {}.</p></section>",
        escape(&timestamp(&guide.generated_at))
    );
    html
}

/// One game still to come, as `WeekGame` draws it.
fn upcoming(guide: &Guide, game: &GameEntry) -> String {
    let own = if game.away == guide.team || game.home == guide.team {
        "week-game own"
    } else {
        "week-game"
    };
    let mut meta = String::new();
    if let Some(line) = line_label(game.spread_line, &game.home, &game.away) {
        let _ = write!(meta, "Line: {line} \u{b7} ");
    }
    meta += &chance_label(game.home_win_probability, &game.home, &game.away);
    let (matters, pick) = matters_label(game);
    format!(
        "<li class=\"{own}\" data-game=\"{}\"><span class=\"ds-num week-time\">{}</span><span class=\"teams\">{} at {}</span><span class=\"ds-num meta\">{}</span><span class=\"week-tv\">TV: {}{}</span><span class=\"{}\">{}</span></li>",
        escape(&game.id),
        escape(&time_label(&game.gameday, game.gametime.as_deref())),
        escape(nickname(&game.away)),
        escape(nickname(&game.home)),
        escape(&meta),
        escape(&tv_label(game.tv.as_ref())),
        tv_source(game.tv.as_ref()),
        if pick {
            "ds-pill week-matters pick"
        } else {
            "ds-pill week-matters"
        },
        escape(&matters),
    )
}

/// One finished game, closed, as `FinalGame` draws it.
fn finished(guide: &Guide, game: &PlayedEntry) -> String {
    let nick = nickname(&guide.team);
    let own = if game.away == guide.team || game.home == guide.team {
        "week-game final own"
    } else {
        "week-game final"
    };
    let winner = match game.home_score.cmp(&game.away_score) {
        std::cmp::Ordering::Greater => Some(&game.home),
        std::cmp::Ordering::Less => Some(&game.away),
        std::cmp::Ordering::Equal => None,
    };
    let verdict = &game.champion;
    let (pill, label) = match (&verdict.root_for, winner) {
        (None, _) if verdict.tier == "none" => (
            "ds-pill week-matters",
            format!("Couldn't affect the {nick}"),
        ),
        (None, _) => (
            "ds-pill week-matters",
            format!("Barely mattered to the {nick}"),
        ),
        (Some(_), None) => (
            "ds-pill week-matters",
            "A tie: neither result we measured".to_string(),
        ),
        (Some(root), Some(winner)) if root == winner => (
            "ds-pill week-matters week-good",
            format!("Good for the {nick}"),
        ),
        (Some(_), Some(_)) => (
            "ds-pill week-matters week-bad",
            format!("Bad for the {nick}"),
        ),
    };
    let away = (nickname(&game.away), game.away_score);
    let home = (nickname(&game.home), game.home_score);
    let (first, second) = if game.away_score > game.home_score {
        (away, home)
    } else {
        (home, away)
    };
    let said = match &verdict.root_for {
        Some(team) => format!(
            "We rooted for the {}: +{} Super Bowl odds.",
            nickname(team),
            percent(verdict.swing.abs())
        ),
        None if verdict.tier == "none" => "We said it couldn't matter.".to_string(),
        None => "We said it didn't matter.".to_string(),
    };
    let mut before = String::new();
    if let Some(line) = line_label(game.spread_line, &game.home, &game.away) {
        let _ = write!(before, "The line was {line}. ");
    }
    let (team, chance) = favorite(game.home_win_probability, &game.home, &game.away);
    let _ = write!(
        before,
        "We had the {} {} to win.",
        nickname(team),
        percent(chance)
    );
    format!(
        "<li class=\"{own}\" data-game=\"{}\"><details class=\"week-final\"><summary><span class=\"ds-num week-time\">Final</span><span class=\"ds-num teams\">{} {}, {} {}</span><span class=\"{pill}\">{}</span></summary><div class=\"week-before\"><p>{}</p><p class=\"meta\">{}</p><p class=\"week-tv\">Was on {}{}</p></div></details></li>",
        escape(&game.id),
        escape(first.0),
        first.1,
        escape(second.0),
        second.1,
        escape(&label),
        escape(&said),
        escape(&before),
        escape(&tv_label(game.tv.as_ref())),
        tv_source(game.tv.as_ref()),
    )
}

/// The kickoff time alone ("1:00 PM ET"), or "Time not set".
fn time_label(gameday: &str, gametime: Option<&str>) -> String {
    let full = kickoff::label(gameday, gametime);
    match full.split_once(" \u{b7} ") {
        Some((_, time)) => time.to_string(),
        None => "Time not set".to_string(),
    }
}

/// The betting line in words: "Chiefs by 3.5", "Pick'em", or `None`.
/// nflverse gives the home team's expected margin.
fn line_label(spread_line: Option<f64>, home: &str, away: &str) -> Option<String> {
    let line = spread_line?;
    if line == 0.0 {
        return Some("Pick'em".to_string());
    }
    let favorite = if line > 0.0 { home } else { away };
    Some(format!("{} by {}", nickname(favorite), line.abs()))
}

/// The favorite and its win chance.
fn favorite<'a>(home_win_probability: f64, home: &'a str, away: &'a str) -> (&'a str, f64) {
    if home_win_probability >= 0.5 {
        (home, home_win_probability)
    } else {
        (away, 1.0 - home_win_probability)
    }
}

/// "Chiefs 62% to win".
fn chance_label(home_win_probability: f64, home: &str, away: &str) -> String {
    let (team, chance) = favorite(home_win_probability, home, away);
    format!("{} {} to win", nickname(team), percent(chance))
}

/// A channel's name, as `outlet_name` in `web/src/watch.rs`.
fn outlet_name(code: &str) -> &str {
    match code {
        "NFLN" => "NFL Network",
        "PRIME" => "Prime Video",
        "NETFLIX" => "Netflix",
        "YOUTUBE" => "YouTube",
        "LOCAL" => "local station",
        other => other,
    }
}

/// Who shows the game, or why it isn't known.
fn tv_label(tv: Option<&Tv>) -> String {
    let Some(tv) = tv else {
        return "Channel not in our guide".to_string();
    };
    if tv.outlets.is_empty() {
        return "Channel not set yet".to_string();
    }
    let names: Vec<&str> = tv.outlets.iter().map(|code| outlet_name(code)).collect();
    let names = names.join(", ");
    if tv.regional {
        format!("{names}, in some markets")
    } else {
        names
    }
}

/// Where the channel comes from, as HTML: " (checked Sat, Dec 5, source)"
/// or " (Sunday afternoon rule)", or nothing.
fn tv_source(tv: Option<&Tv>) -> String {
    let Some(tv) = tv.filter(|tv| !tv.outlets.is_empty()) else {
        return String::new();
    };
    let (text, url) = match &tv.source {
        None => ("Sunday afternoon rule".to_string(), None),
        Some(source) => (
            tv.checked.as_deref().map_or_else(
                || "checked".to_string(),
                |day| format!("checked {}", kickoff::label(day, None)),
            ),
            source.find("https://").map(|at| source[at..].trim()),
        ),
    };
    let mut html = format!("<span class=\"watch-source\"> ({}", escape(&text));
    if let Some(url) = url {
        let _ = write!(
            html,
            ", <a href=\"{}\" rel=\"noopener\">source</a>",
            escape(url)
        );
    }
    html += ")</span>";
    html
}

/// How much the game matters on the Super Bowl goal, at the published
/// verdict (arm A's line): the pick and its swing, or why there is none.
fn matters_label(game: &GameEntry) -> (String, bool) {
    let s = &game.champion;
    match &s.root_for {
        Some(team) => {
            let flips: Vec<Setting> = s
                .flips_under
                .iter()
                .filter_map(|n| Setting::from_name(n))
                .collect();
            let pick = if lean_line(&flips).is_some() {
                "Probably the"
            } else {
                "Root for the"
            };
            (
                format!(
                    "{pick} {} \u{b7} +{} Super Bowl odds",
                    nickname(team),
                    percent(s.swing.abs())
                ),
                true,
            )
        }
        None => (
            match s.tier.as_str() {
                "none" => "Can't matter",
                "small" => "Too close to call",
                _ => "Doesn't matter",
            }
            .to_string(),
            false,
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::week_ahead::Verdict;

    fn sample() -> Guide {
        let json = include_str!("../../web/public/rooting.json");
        match serde_json::from_str(json) {
            Ok(guide) => guide,
            Err(error) => panic!("the sample guide should parse: {error}"),
        }
    }

    fn index() -> String {
        crate::page::fill(include_str!("../../web/index.html"), &sample()).unwrap_or_default()
    }

    #[test]
    fn lists_every_game_of_the_week_in_kickoff_order() {
        let guide = sample();
        let html = render(&guide);
        assert!(html.starts_with("<div id=\"prerender\""));
        assert!(
            html.contains("<h2 id=\"week-ahead-title\">The week ahead: Week 12, 2026 season</h2>")
        );
        assert_eq!(
            html.matches("<li class=\"week-game").count(),
            guide.games.len()
        );
        // The menu marks the schedule.
        assert!(html.contains("<a href=\"/schedule\" aria-current=\"page\">Schedule</a>"));
        assert!(html.contains("<a href=\"/\">Picks</a>"));
        // Thanksgiving first, its night game last.
        let first_day = html
            .split("<h3 class=\"week-day\">")
            .nth(1)
            .unwrap_or_default();
        assert!(first_day.starts_with("Thu, Nov 26</h3>"), "{first_day}");
        let times: Vec<&str> = first_day
            .split("<span class=\"ds-num week-time\">")
            .skip(1)
            .filter_map(|rest| rest.split('<').next())
            .collect();
        assert_eq!(times.last(), Some(&"8:20 PM ET"), "{times:?}");
        // Each card says what the app says.
        assert!(html.contains("<span class=\"week-tv\">TV: Channel not in our guide</span>"));
        assert!(html.contains("<span class=\"ds-pill week-matters pick\">Root for the Seahawks \u{b7} +1.5% Super Bowl odds</span>"), "{html}");
        assert!(html.contains("Probably the Steelers \u{b7} +"), "{html}");
        assert!(html.contains("Updated 2026-11-26 23:32 UTC.</p></section>"));
        // The Bears played on Thanksgiving, before the guide was built.
        assert!(!html.contains("<li class=\"week-game own\""));
        // Nothing here is a control waiting for the app but the masthead's.
        assert_eq!(
            html.matches("<button").count(),
            html.matches(" disabled>").count() - html.matches("<select").count()
        );
    }

    #[test]
    fn a_finished_game_shows_its_score_and_what_it_meant() {
        let mut guide = sample();
        guide.played.push(PlayedEntry {
            id: "2026_12_DET_CHI".to_string(),
            gameday: "2026-11-26".to_string(),
            gametime: Some("12:30".to_string()),
            away: "CHI".to_string(),
            home: "DET".to_string(),
            away_score: 39,
            home_score: 35,
            home_win_probability: 0.6,
            odds_source: "line".to_string(),
            champion: Verdict {
                root_for: Some("CHI".to_string()),
                tier: "matters".to_string(),
                swing: -0.031,
            },
            playoffs: Verdict {
                root_for: Some("CHI".to_string()),
                tier: "matters".to_string(),
                swing: -0.1,
            },
            spread_line: Some(3.5),
            tv: Some(Tv {
                outlets: vec!["FOX".to_string()],
                regional: false,
                source: Some("Thanksgiving: https://example.com/tg".to_string()),
                checked: Some("2026-11-20".to_string()),
            }),
        });
        let html = render(&guide);
        let row = html
            .split("<li ")
            .find(|row| row.contains("2026_12_DET_CHI"))
            .unwrap_or_default();
        assert!(row.starts_with("class=\"week-game final own\""), "{row}");
        assert!(row.contains("<summary><span class=\"ds-num week-time\">Final</span><span class=\"ds-num teams\">Bears 39, Lions 35</span><span class=\"ds-pill week-matters week-good\">Good for the Bears</span></summary>"), "{row}");
        assert!(row.contains("<p>We rooted for the Bears: +3.1% Super Bowl odds.</p>"));
        assert!(row.contains(
            "<p class=\"meta\">The line was Lions by 3.5. We had the Lions 60% to win.</p>"
        ));
        assert!(row.contains("Was on FOX<span class=\"watch-source\"> (checked Fri, Nov 20, <a href=\"https://example.com/tg\" rel=\"noopener\">source</a>)</span>"), "{row}");
        // It is the first game of the day: noon, before every other.
        let first = html.split("<li ").nth(1).unwrap_or_default();
        assert!(first.contains("2026_12_DET_CHI"));
    }

    #[test]
    fn says_so_when_there_are_no_games() {
        let mut guide = sample();
        guide.games.clear();
        assert!(render(&guide).contains("<p class=\"status\">No games this week.</p>"));
    }

    #[test]
    fn the_page_is_the_app_with_the_schedule_in_place_of_the_guide() -> anyhow::Result<()> {
        let index = index();
        let html = page(&index, &sample(), Some("/assets/week_ahead-dxh1.css"))?;
        assert!(html.contains("<section class=\"week-ahead\""));
        assert!(!html.contains("<li class=\"game"));
        assert!(html.contains(&format!(
            "<link rel=\"canonical\" href=\"{SITE_URL}/schedule\">"
        )));
        assert!(html.contains(&format!("content=\"{SITE_URL}/schedule\"")));
        assert!(
            html.contains(
                "<link rel=\"stylesheet\" href=\"/assets/week_ahead-dxh1.css\">\n</head>"
            )
        );
        // Everything around the guide, the app's own script included, stays.
        let after = |html: &str| {
            html.split(crate::page::END)
                .nth(1)
                .unwrap_or_default()
                .to_string()
        };
        assert_eq!(after(&html), after(&index));
        Ok(())
    }

    #[test]
    fn finds_the_bundled_stylesheet() -> anyhow::Result<()> {
        let dir = std::env::temp_dir().join(format!("bear-down-week-page-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("assets"))?;
        assert_eq!(stylesheet(&dir), None);
        std::fs::write(dir.join("assets/week_ahead-dxh9.css"), "")?;
        std::fs::write(dir.join("assets/style-dxh1.css"), "")?;
        assert_eq!(
            stylesheet(&dir).as_deref(),
            Some("/assets/week_ahead-dxh9.css")
        );
        std::fs::remove_dir_all(&dir)?;
        Ok(())
    }

    #[test]
    fn labels_read_like_the_app() {
        assert_eq!(time_label("2026-12-20", Some("13:00")), "1:00 PM ET");
        assert_eq!(time_label("2026-12-20", None), "Time not set");
        assert_eq!(
            line_label(Some(-3.5), "CHI", "KC").as_deref(),
            Some("Chiefs by 3.5")
        );
        assert_eq!(
            line_label(Some(7.0), "CHI", "KC").as_deref(),
            Some("Bears by 7")
        );
        assert_eq!(
            line_label(Some(0.0), "CHI", "KC").as_deref(),
            Some("Pick'em")
        );
        assert_eq!(chance_label(0.38, "CHI", "KC"), "Chiefs 62% to win");
        let rule = Tv {
            outlets: vec!["CBS".to_string()],
            regional: true,
            source: None,
            checked: None,
        };
        assert_eq!(tv_label(Some(&rule)), "CBS, in some markets");
        assert_eq!(
            tv_source(Some(&rule)),
            "<span class=\"watch-source\"> (Sunday afternoon rule)</span>"
        );
        let unset = Tv {
            outlets: Vec::new(),
            ..rule
        };
        assert_eq!(tv_label(Some(&unset)), "Channel not set yet");
        assert_eq!(tv_source(Some(&unset)), "");
    }
}
