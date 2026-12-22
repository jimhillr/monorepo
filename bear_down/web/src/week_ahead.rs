//! The week ahead (decision 0018, "fans need no other site"): every game
//! of the guide's week in kickoff order, with its time, betting line, our
//! win chance, where to watch it and how much it matters to the fan's team.
//! It is the menu's Schedule (`/schedule`, decision 0021), drawn by the app
//! and prerendered into `schedule.html` by `cli/src/places/schedule.rs`, which
//! keeps its markup; it reads only `rooting.json`: the
//! schedule and lines from nflverse, the channels from our broadcast file
//! or the league's Sunday afternoon rule (`docs/rooting-json.md`).

use dioxus::prelude::*;
use serde::Deserialize;

use crate::data::{
    Game, Goal, Rooting, no_pick_label, percent, pick_label, swing_percent, timestamp,
};
use crate::kickoff;
use crate::teams;
use crate::watch::outlet_name;
use crate::week_final::{FinalGame, Played};

/// Its own styles, loaded only when the schedule view shows, so the
/// guide's first paint doesn't grow (decision 0018 rule 3).
const STYLE: Asset = asset!("/src/week_ahead.css");

/// How long a guide may go unbuilt before the section says the schedule
/// may have changed: the build runs at least nightly, hourly on game days.
const STALE_AFTER_MS: f64 = 26.0 * 60.0 * 60.0 * 1000.0;

/// Who shows a game, as the CLI writes it (`cli/src/week_ahead.rs`).
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Tv {
    /// Data file codes such as `CBS` or `PRIME`; empty when not set yet.
    pub outlets: Vec<String>,
    /// A Sunday afternoon CBS or FOX game, shown only in some markets.
    #[serde(default)]
    pub regional: bool,
    /// Where the outlets were found; `None` for the Sunday afternoon rule.
    #[serde(default)]
    pub source: Option<String>,
    /// When `source` was checked, `YYYY-MM-DD`.
    #[serde(default)]
    pub checked: Option<String>,
}

/// One row of the week: a game still to come, or a finished one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Row<'a> {
    Upcoming(&'a Game),
    Final(&'a Played),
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

/// Every game of the week, finished or not, in kickoff order: by day,
/// then time, games without a time last on their day. Ties keep the
/// file's order, finished games first.
pub fn kickoff_order<'a>(games: &'a [Game], played: &'a [Played]) -> Vec<Row<'a>> {
    let mut rows: Vec<Row<'a>> = played
        .iter()
        .map(Row::Final)
        .chain(games.iter().map(Row::Upcoming))
        .collect();
    rows.sort_by(|a, b| {
        (a.gameday(), a.gametime().is_none(), a.gametime()).cmp(&(
            b.gameday(),
            b.gametime().is_none(),
            b.gametime(),
        ))
    });
    rows
}

/// The rows split into days, keeping their order: each day's label
/// ("Sun, Dec 20") and its rows.
pub fn by_day<'a>(rows: &[Row<'a>]) -> Vec<(String, Vec<Row<'a>>)> {
    let mut days: Vec<(String, Vec<Row<'a>>)> = Vec::new();
    for &row in rows {
        let day = kickoff::label(row.gameday(), None);
        match days.last_mut() {
            Some((last, list)) if *last == day => list.push(row),
            _ => days.push((day, vec![row])),
        }
    }
    days
}

/// The kickoff time alone ("1:00 PM ET"), or "Time not set".
pub fn time_label(game: &Game) -> String {
    let full = kickoff::label(&game.gameday, game.gametime.as_deref());
    match full.split_once(" · ") {
        Some((_, time)) => time.to_string(),
        None => "Time not set".to_string(),
    }
}

/// The betting line in words: "Chiefs by 3.5", "Pick'em", or `None`
/// without one. nflverse gives the home team's expected margin.
pub fn line_label(game: &Game) -> Option<String> {
    line_label_for(game.spread_line, &game.home, &game.away)
}

/// [`line_label`] for any game's line and teams.
pub fn line_label_for(spread_line: Option<f64>, home: &str, away: &str) -> Option<String> {
    let line = spread_line?;
    if line == 0.0 {
        return Some("Pick'em".to_string());
    }
    let favorite = if line > 0.0 { home } else { away };
    let points = format!("{}", line.abs());
    Some(format!("{} by {points}", teams::nickname(favorite)))
}

/// The favorite's win chance and where it comes from: "Chiefs 62% to win".
pub fn chance_label(game: &Game) -> String {
    let home = game.home_win_probability;
    let (team, chance) = if home >= 0.5 {
        (&game.home, home)
    } else {
        (&game.away, 1.0 - home)
    };
    format!("{} {} to win", teams::nickname(team), percent(chance))
}

/// Who shows the game: "CBS, in some markets", "Prime Video", or why it
/// isn't known.
pub fn tv_label(tv: Option<&Tv>) -> String {
    let Some(tv) = tv else {
        return "not listed".to_string();
    };
    if tv.outlets.is_empty() {
        return "not set yet".to_string();
    }
    let names: Vec<&str> = tv.outlets.iter().map(|code| outlet_name(code)).collect();
    let names = names.join(", ");
    if tv.regional {
        format!("{names}, in some markets")
    } else {
        names
    }
}

/// Where the channel comes from, for the small print: the season file's
/// date and link, or the league's rule.
pub fn tv_source(tv: Option<&Tv>) -> Option<(String, Option<String>)> {
    let tv = tv.filter(|tv| !tv.outlets.is_empty())?;
    match &tv.source {
        None => Some(("Sunday afternoon rule".to_string(), None)),
        Some(source) => {
            let date = tv
                .checked
                .as_deref()
                .map(|day| format!("checked {}", kickoff::label(day, None)))
                .unwrap_or_else(|| "checked".to_string());
            let url = source
                .find("https://")
                .map(|at| source[at..].trim().to_string());
            Some((date, url))
        }
    }
}

/// How much the game matters to `team` on `goal`, the guide's goal tab,
/// at the page's "doesn't matter" `line`: the pick and its swing, or why
/// there is none.
pub fn matters_label(game: &Game, goal: Goal, line: f64) -> (String, bool) {
    let (root, tier) = goal.verdict(game, line);
    let swing = goal.swing(game);
    match root {
        Some(pick) => {
            let lean = swing.lean().is_some();
            (
                format!(
                    "{} · {} {}",
                    pick_label(teams::nickname(&pick), lean),
                    swing_percent(swing.swing),
                    goal.odds_label()
                ),
                true,
            )
        }
        None => (no_pick_label(tier).to_string(), false),
    }
}

/// Whether a guide built at `built_ms` is older than its expected update
/// at `now_ms`.
pub fn is_stale(built_ms: f64, now_ms: f64) -> bool {
    built_ms.is_finite() && now_ms - built_ms > STALE_AFTER_MS
}

/// The week ahead: the menu's Schedule.
#[component]
pub fn WeekAhead(
    rooting: Rooting,
    /// The goal tab picked in the guide, one this guide offers (`App`).
    goal: Goal,
    /// The page's "doesn't matter" line for this browser's A/B arm.
    line: f64,
) -> Element {
    let rows = kickoff_order(&rooting.games, &rooting.played);
    let days = by_day(&rows);
    let built = timestamp(&rooting.generated_at);
    let built_ms = js_sys::Date::parse(&rooting.generated_at);
    let stale = is_stale(built_ms, js_sys::Date::now());
    rsx! {
        document::Stylesheet { href: STYLE }
        section { class: "week-ahead", id: "week-ahead", aria_labelledby: "week-ahead-title",
            h2 { id: "week-ahead-title", "Schedule: {rooting.when()}" }
            p { class: "explain",
                "Tap a finished game for what we said before it."
            }
            if days.is_empty() {
                p { class: "status", "No games this week." }
            }
            for (day, list) in days {
                h3 { class: "week-day", key: "{day}", "{day}" }
                ul { class: "week-games",
                    for row in list {
                        match row {
                            Row::Upcoming(game) => rsx! {
                                WeekGame { key: "{game.id}", game: game.clone(), team: rooting.team.clone(), goal, line }
                            },
                            Row::Final(game) => rsx! {
                                FinalGame { key: "{game.id}", game: game.clone(), team: rooting.team.clone() }
                            },
                        }
                    }
                }
            }
            p { class: "week-source privacy",
                "Games, times and lines: nflverse (CC-BY-4.0). Chances and picks: ours. Updated {built}."
            }
            if stale {
                p { class: "status week-stale",
                    "Not updated since {built}: times or channels may have changed."
                }
            }
        }
    }
}

/// One game of the week.
#[component]
fn WeekGame(game: Game, team: String, goal: Goal, line: f64) -> Element {
    let away = teams::nickname(&game.away);
    let home = teams::nickname(&game.home);
    let own = game.away == team || game.home == team;
    let line_text = line_label(&game);
    let chance = chance_label(&game);
    let tv = tv_label(game.tv.as_ref());
    let source = tv_source(game.tv.as_ref());
    let (matters, pick) = matters_label(&game, goal, line);
    rsx! {
        li { class: if own { "week-game own" } else { "week-game" }, "data-game": "{game.id}",
            span { class: "ds-num week-time", "{time_label(&game)}" }
            span { class: "teams", "{away} at {home}" }
            span { class: "ds-num meta",
                if let Some(text) = line_text {
                    "Line: {text} · "
                }
                "{chance}"
            }
            span { class: "week-tv",
                "TV: {tv}"
                if let Some((text, url)) = source {
                    span { class: "watch-source",
                        " ({text}"
                        if let Some(url) = url {
                            ", "
                            a { href: "{url}", rel: "noopener", "source" }
                        }
                        ")"
                    }
                }
            }
            span { class: if pick { "ds-pill week-matters pick" } else { "ds-pill week-matters" }, "{matters}" }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = include_str!("../public/rooting.json");

    fn sample() -> Rooting {
        match Rooting::parse(SAMPLE) {
            Ok(rooting) => rooting,
            Err(error) => panic!("sample should parse: {error}"),
        }
    }

    fn game(gameday: &str, gametime: Option<&str>) -> Game {
        Game {
            gameday: gameday.to_string(),
            gametime: gametime.map(str::to_string),
            ..sample().games[0].clone()
        }
    }

    #[test]
    fn games_go_in_kickoff_order_and_split_by_day() {
        let games = [
            game("2026-12-20", Some("16:25")),
            game("2026-12-18", Some("20:15")),
            game("2026-12-20", None),
            game("2026-12-20", Some("13:00")),
        ];
        let finished = [crate::week_final::Played {
            id: "final".to_string(),
            gameday: "2026-12-18".to_string(),
            gametime: Some("20:15".to_string()),
            away: "KC".to_string(),
            home: "BUF".to_string(),
            away_score: 27,
            home_score: 20,
            home_win_probability: 0.5,
            champion: crate::week_final::Verdict {
                root_for: None,
                tier: "none".to_string(),
                swing: 0.0,
            },
            spread_line: None,
            tv: None,
        }];
        let ordered = kickoff_order(&games, &finished);
        // A finished game sorts with the rest, ahead of a tie at its kickoff.
        assert!(matches!(ordered[0], Row::Final(_)));
        let times: Vec<(&str, Option<&str>)> = ordered
            .iter()
            .map(|row| (row.gameday(), row.gametime()))
            .collect();
        assert_eq!(
            times,
            [
                ("2026-12-18", Some("20:15")),
                ("2026-12-18", Some("20:15")),
                ("2026-12-20", Some("13:00")),
                ("2026-12-20", Some("16:25")),
                ("2026-12-20", None),
            ]
        );
        let days = by_day(&ordered);
        assert_eq!(days.len(), 2);
        assert_eq!(days[0].0, "Fri, Dec 18");
        assert_eq!(days[1].1.len(), 3);
        let upcoming = |row: Row<'_>| match row {
            Row::Upcoming(game) => time_label(game),
            Row::Final(_) => "Final".to_string(),
        };
        assert_eq!(upcoming(days[1].1[0]), "1:00 PM ET");
        assert_eq!(upcoming(days[1].1[2]), "Time not set");
    }

    #[test]
    fn the_line_names_the_favorite() {
        let mut g = game("2026-12-20", Some("13:00"));
        g.away = "KC".to_string();
        g.home = "CHI".to_string();
        g.spread_line = Some(-3.5);
        assert_eq!(line_label(&g).as_deref(), Some("Chiefs by 3.5"));
        g.spread_line = Some(7.0);
        assert_eq!(line_label(&g).as_deref(), Some("Bears by 7"));
        g.spread_line = Some(0.0);
        assert_eq!(line_label(&g).as_deref(), Some("Pick'em"));
        g.spread_line = None;
        assert_eq!(line_label(&g), None);
        g.home_win_probability = 0.38;
        assert_eq!(chance_label(&g), "Chiefs 62% to win");
    }

    #[test]
    fn tv_says_who_shows_it_and_where_that_comes_from() {
        let rule = Tv {
            outlets: vec!["CBS".to_string()],
            regional: true,
            source: None,
            checked: None,
        };
        assert_eq!(tv_label(Some(&rule)), "CBS, in some markets");
        assert_eq!(
            tv_source(Some(&rule)),
            Some(("Sunday afternoon rule".to_string(), None))
        );
        let listed = Tv {
            outlets: vec!["PRIME".to_string()],
            regional: false,
            source: Some("Thursday night window: https://example.com/tnf".to_string()),
            checked: Some("2026-12-05".to_string()),
        };
        assert_eq!(tv_label(Some(&listed)), "Prime Video");
        assert_eq!(
            tv_source(Some(&listed)),
            Some((
                "checked Sat, Dec 5".to_string(),
                Some("https://example.com/tnf".to_string())
            ))
        );
        let unset = Tv {
            outlets: Vec::new(),
            regional: false,
            source: None,
            checked: None,
        };
        assert_eq!(tv_label(Some(&unset)), "not set yet");
        assert_eq!(tv_source(Some(&unset)), None);
        assert_eq!(tv_label(None), "not listed");
    }

    #[test]
    fn matters_follows_the_guides_verdict_for_each_goal() {
        let rooting = sample();
        let line = bear_down_core::NEGLIGIBLE_SWING;
        for goal in [Goal::SuperBowl, Goal::Playoffs, Goal::NfcNorth] {
            for game in &rooting.games {
                let (label, pick) = matters_label(game, goal, line);
                let (root, _) = goal.verdict(game, line);
                assert_eq!(pick, root.is_some(), "{goal:?} {}", game.id);
                match root {
                    Some(team) => {
                        assert!(label.contains(teams::nickname(&team)), "{label}");
                        assert!(label.ends_with(goal.odds_label()), "{label}");
                    }
                    None => assert!(!label.contains(" odds"), "{label}"),
                }
            }
        }
    }

    #[test]
    fn stale_after_a_missed_nightly_build() {
        let hour = 3_600_000.0;
        assert!(!is_stale(0.0, 25.0 * hour));
        assert!(is_stale(0.0, 27.0 * hour));
        assert!(!is_stale(f64::NAN, 27.0 * hour));
    }
}
