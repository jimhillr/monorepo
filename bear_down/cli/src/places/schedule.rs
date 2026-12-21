//! Schedule (BEAR-018, decision 0021) as the app first draws it, for
//! `schedule.html`: every game of the week in kickoff order, with its
//! time, line, win chance, channel and how much it matters, finished games
//! as their score with what we said before them. Keep it in step with
//! `WeekAhead` in `web/src/week_ahead.rs` and `FinalGame` in
//! `web/src/week_final.rs`; `web/tests/prerender.spec.ts` checks that the
//! app's rows land where these were and read the same.

use std::fmt::Write as _;

use bear_down_core::names::nickname;
use bear_down_core::{Setting, kickoff, lean_line};

use crate::prerender::{escape, percent, timestamp, when};
use crate::rooting::{GameEntry, Guide, SwingEntry};
use crate::week_ahead::{PlayedEntry, Tv};

/// One row of the week: a game still to come, or a finished one.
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

/// The schedule's section, as the app's `WeekAhead` draws it.
pub fn body(guide: &Guide) -> String {
    let nick = escape(nickname(&guide.team));
    let mut rows: Vec<Row<'_>> = guide
        .played
        .iter()
        .map(Row::Final)
        .chain(guide.games.iter().map(Row::Upcoming))
        .collect();
    // By day, then time, games without a time last on their day; ties keep
    // the file's order, finished games first (`kickoff_order`).
    rows.sort_by(|a, b| {
        (a.gameday(), a.gametime().is_none(), a.gametime()).cmp(&(
            b.gameday(),
            b.gametime().is_none(),
            b.gametime(),
        ))
    });
    let mut html = String::from(
        "<section class=\"week-ahead\" id=\"week-ahead\" aria-labelledby=\"week-ahead-title\">",
    );
    let _ = write!(
        html,
        "<h2 id=\"week-ahead-title\">The week ahead: {}</h2><p class=\"explain\">Every game this week in kickoff order, with who shows it and how much it matters to the {nick}. Tap a finished game for what we said before it. Times are US Eastern.</p>",
        escape(&when(guide)),
    );
    if rows.is_empty() {
        html += "<p class=\"status\">No games this week.</p>";
    }
    let mut day = None;
    for row in &rows {
        let label = kickoff::label(row.gameday(), None);
        if day.as_ref() != Some(&label) {
            if day.is_some() {
                html += "</ul>";
            }
            let _ = write!(
                html,
                "<h3 class=\"week-day\">{}</h3><ul class=\"week-games\">",
                escape(&label)
            );
            day = Some(label);
        }
        html += &match row {
            Row::Upcoming(game) => upcoming(game, &guide.team),
            Row::Final(game) => finished(game, &guide.team),
        };
    }
    if day.is_some() {
        html += "</ul>";
    }
    let _ = writeln!(
        html,
        "<p class=\"week-source privacy\">Schedule, kickoff times and betting lines from nflverse (CC-BY-4.0); win chances and picks are ours. Updated {}.</p></section>",
        escape(&timestamp(&guide.generated_at))
    );
    html
}

/// A game still to come (`WeekGame`).
fn upcoming(game: &GameEntry, team: &str) -> String {
    let own = game.away == team || game.home == team;
    let mut html = format!(
        "<li class=\"{}\" data-game=\"{}\"><span class=\"ds-num week-time\">{}</span><span class=\"teams\">{} at {}</span><span class=\"ds-num meta\">",
        if own { "week-game own" } else { "week-game" },
        escape(&game.id),
        escape(&time_label(game)),
        escape(nickname(&game.away)),
        escape(nickname(&game.home)),
    );
    if let Some(line) = line_label(game.spread_line, &game.home, &game.away) {
        let _ = write!(html, "Line: {} \u{b7} ", escape(&line));
    }
    let _ = write!(
        html,
        "{}</span><span class=\"week-tv\">TV: {}{}</span>",
        escape(&chance_label(
            game.home_win_probability,
            &game.home,
            &game.away
        )),
        escape(&tv_label(game.tv.as_ref())),
        source(game.tv.as_ref()),
    );
    let (matters, pick) = matters_label(&game.champion);
    let _ = write!(
        html,
        "<span class=\"{}\">{}</span></li>",
        if pick {
            "ds-pill week-matters pick"
        } else {
            "ds-pill week-matters"
        },
        escape(&matters)
    );
    html
}

/// A finished game (`FinalGame`): the score and what it meant, opening
/// onto what we said before it. Closed, as the app draws it.
fn finished(game: &PlayedEntry, team: &str) -> String {
    let nick = nickname(team);
    let own = game.away == team || game.home == team;
    let winner = match game.home_score.cmp(&game.away_score) {
        std::cmp::Ordering::Greater => Some(game.home.as_str()),
        std::cmp::Ordering::Less => Some(game.away.as_str()),
        std::cmp::Ordering::Equal => None,
    };
    let (pill, label) = match (game.champion.root_for.as_deref(), winner) {
        (Some(root), Some(won)) if root == won => (
            "ds-pill week-matters week-good",
            format!("Good for the {nick}"),
        ),
        (Some(_), Some(_)) => (
            "ds-pill week-matters week-bad",
            format!("Bad for the {nick}"),
        ),
        (Some(_), None) => (
            "ds-pill week-matters",
            "A tie: neither result we measured".to_string(),
        ),
        (None, _) if game.champion.tier == "none" => (
            "ds-pill week-matters",
            format!("Couldn't affect the {nick}"),
        ),
        (None, _) => (
            "ds-pill week-matters",
            format!("Barely mattered to the {nick}"),
        ),
    };
    let away = (nickname(&game.away), game.away_score);
    let home = (nickname(&game.home), game.home_score);
    let (first, second) = if game.away_score > game.home_score {
        (away, home)
    } else {
        (home, away)
    };
    let said = match &game.champion.root_for {
        Some(root) => format!(
            "We rooted for the {}: +{} Super Bowl odds.",
            nickname(root),
            percent(game.champion.swing.abs())
        ),
        None if game.champion.tier == "none" => "We said it couldn't matter.".to_string(),
        None => "We said it didn't matter.".to_string(),
    };
    let mut html = format!(
        "<li class=\"{}\" data-game=\"{}\"><details class=\"week-final\"><summary><span class=\"ds-num week-time\">Final</span><span class=\"ds-num teams\">{} {}, {} {}</span><span class=\"{pill}\">{}</span></summary><div class=\"week-before\"><p>{}</p><p class=\"meta\">",
        if own {
            "week-game final own"
        } else {
            "week-game final"
        },
        escape(&game.id),
        escape(first.0),
        first.1,
        escape(second.0),
        second.1,
        escape(&label),
        escape(&said),
    );
    if let Some(line) = line_label(game.spread_line, &game.home, &game.away) {
        let _ = write!(html, "The line was {}. ", escape(&line));
    }
    let _ = write!(
        html,
        "We had the {}.</p><p class=\"week-tv\">Was on {}{}</p></div></details></li>",
        escape(&chance_label(
            game.home_win_probability,
            &game.home,
            &game.away
        )),
        escape(&tv_label(game.tv.as_ref())),
        source(game.tv.as_ref()),
    );
    html
}

/// The kickoff time alone ("1:00 PM ET"), or "Time not set".
fn time_label(game: &GameEntry) -> String {
    let full = kickoff::label(&game.gameday, game.gametime.as_deref());
    match full.split_once(" \u{b7} ") {
        Some((_, time)) => time.to_string(),
        None => "Time not set".to_string(),
    }
}

/// The betting line in words: "Chiefs by 3.5", "Pick'em", or `None`
/// without one. nflverse gives the home team's expected margin.
fn line_label(spread_line: Option<f64>, home: &str, away: &str) -> Option<String> {
    let line = spread_line?;
    if line == 0.0 {
        return Some("Pick'em".to_string());
    }
    let favorite = if line > 0.0 { home } else { away };
    Some(format!("{} by {}", nickname(favorite), line.abs()))
}

/// The favorite's win chance: "Chiefs 62% to win".
fn chance_label(home_win_probability: f64, home: &str, away: &str) -> String {
    let (team, chance) = if home_win_probability >= 0.5 {
        (home, home_win_probability)
    } else {
        (away, 1.0 - home_win_probability)
    };
    format!("{} {} to win", nickname(team), percent(chance))
}

/// Who shows the game: "CBS, in some markets", "Prime Video", or why it
/// isn't known.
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

/// A channel or stream code from the data files, in words (`outlet_name`
/// in `web/src/watch.rs`).
pub fn outlet_name(code: &str) -> &str {
    match code {
        "NFLN" => "NFL Network",
        "PRIME" => "Prime Video",
        "NETFLIX" => "Netflix",
        "YOUTUBE" => "YouTube",
        "LOCAL" => "local station",
        other => other,
    }
}

/// Where the channel comes from, in small print after it: the season
/// file's date and link, or the league's rule.
fn source(tv: Option<&Tv>) -> String {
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
            source
                .find("https://")
                .map(|at| source[at..].trim().to_string()),
        ),
    };
    let link = url.map_or_else(String::new, |url| {
        format!(", <a href=\"{}\" rel=\"noopener\">source</a>", escape(&url))
    });
    format!(
        "<span class=\"watch-source\"> ({}{link})</span>",
        escape(&text)
    )
}

/// How much the game matters on the Super Bowl goal: the pick and its
/// swing, or why there is none, at the published "doesn't matter" line.
fn matters_label(swing: &SwingEntry) -> (String, bool) {
    match &swing.root_for {
        Some(team) => {
            let flips: Vec<Setting> = swing
                .flips_under
                .iter()
                .filter_map(|name| Setting::from_name(name))
                .collect();
            let verb = if lean_line(&flips).is_some() {
                "Probably the"
            } else {
                "Root for the"
            };
            (
                format!(
                    "{verb} {} \u{b7} +{} Super Bowl odds",
                    nickname(team),
                    percent(swing.swing.abs())
                ),
                true,
            )
        }
        None => (
            match swing.tier.as_str() {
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

    fn sample() -> Guide {
        serde_json::from_str(include_str!("../../../web/public/rooting.json"))
            .unwrap_or_else(|error| panic!("the sample guide should parse: {error}"))
    }

    #[test]
    fn lists_every_game_of_the_week_by_day() {
        let guide = sample();
        let html = body(&guide);
        assert_eq!(
            html.matches("<li class=\"week-game").count(),
            guide.games.len() + guide.played.len()
        );
        assert!(html.contains("<h2 id=\"week-ahead-title\">The week ahead: Week "));
        assert_eq!(
            html.matches("<ul class=\"week-games\">").count(),
            html.matches("</ul>").count()
        );
        assert!(html.contains("<h3 class=\"week-day\">"));
        for game in &guide.games {
            assert!(
                html.contains(&format!("data-game=\"{}\"", game.id)),
                "{}",
                game.id
            );
        }
    }

    #[test]
    fn labels_read_like_the_apps() {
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
            source(Some(&rule)),
            "<span class=\"watch-source\"> (Sunday afternoon rule)</span>"
        );
        let listed = Tv {
            outlets: vec!["PRIME".to_string()],
            regional: false,
            source: Some("Thursday night window: https://example.com/tnf".to_string()),
            checked: Some("2026-12-05".to_string()),
        };
        assert_eq!(tv_label(Some(&listed)), "Prime Video");
        assert!(
            source(Some(&listed))
                .contains("(checked Sat, Dec 5, <a href=\"https://example.com/tnf\"")
        );
        assert_eq!(tv_label(None), "Channel not in our guide");
    }

    #[test]
    fn a_finished_game_says_what_it_meant() {
        let mut guide = sample();
        let json = serde_json::json!({
            "id": "2026_13_KC_BUF", "gameday": "2026-11-26", "gametime": "20:20",
            "away": "KC", "home": "BUF", "away_score": 27, "home_score": 20,
            "home_win_probability": 0.59, "odds_source": "line",
            "champion": {"root_for": "KC", "tier": "matters", "swing": -0.0123},
            "playoffs": {"root_for": null, "tier": "none", "swing": 0.0},
            "spread_line": -3.5
        });
        let parse = || -> PlayedEntry {
            serde_json::from_value(json.clone()).unwrap_or_else(|error| panic!("{error}"))
        };
        guide.played = vec![parse()];
        let mut played = parse();
        let html = body(&guide);
        assert!(html.contains("<span class=\"ds-num teams\">Chiefs 27, Bills 20</span><span class=\"ds-pill week-matters week-good\">Good for the Bears</span>"));
        assert!(html.contains("<p>We rooted for the Chiefs: +1.2% Super Bowl odds.</p>"));
        assert!(html.contains("The line was Chiefs by 3.5. We had the Bills 59% to win.</p>"));
        assert!(html.contains("Was on Channel not in our guide</p>"));
        played.away_score = 10;
        assert!(finished(&played, "CHI").contains("Bad for the Bears"));
    }
}
