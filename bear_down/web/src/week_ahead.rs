//! The week ahead (decision 0018, "fans need no other site"): every game
//! of the guide's week in kickoff order, with its time, the favorite, where
//! to watch it and who to root for, in words (decision 0024).
//! It is the menu's Schedule (`/schedule`, decision 0021), drawn by the app
//! and prerendered into `schedule.html` by `cli/src/places/schedule.rs`, which
//! keeps its markup; both take their words from `schedule_words.rs` and
//! `bear_down_core::words::schedule`. It reads only `rooting.json`: the
//! schedule and lines from nflverse, the channels from our broadcast file
//! or the league's Sunday afternoon rule (`docs/rooting-json.md`). Once a
//! game kicks off, the live scores (`live.rs`) and the clock say where it
//! stands until the guide has its result.

use bear_down_core::words::schedule as words;
use dioxus::prelude::*;
use serde::Deserialize;

use crate::data::{Game, Rooting};
use crate::game_links::{GameLinks, listen_way};
use crate::kickoff;
use crate::live::{Feed, Score};
use crate::pick_words::NoSide;
use crate::proven_picks::Answer;
use crate::schedule_words;
use crate::week_bar::Span;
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
    pub fn id(&self) -> &str {
        match self {
            Row::Upcoming(game) => &game.id,
            Row::Final(game) => &game.id,
        }
    }

    pub fn gameday(&self) -> &str {
        match self {
            Row::Upcoming(game) => &game.gameday,
            Row::Final(game) => &game.gameday,
        }
    }

    pub fn gametime(&self) -> Option<&str> {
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
        let day = kickoff::day_label(row.id(), row.gameday(), row.gametime());
        match days.last_mut() {
            Some((last, list)) if *last == day => list.push(row),
            _ => days.push((day, vec![row])),
        }
    }
    days
}

/// Who shows the game: "CBS, in some markets", "Prime Video", or why it
/// isn't known.
pub fn tv_label(tv: Option<&Tv>) -> String {
    words::tv_label(
        tv.map(|tv| tv.outlets.as_slice()),
        tv.is_some_and(|tv| tv.regional),
    )
}

/// Where the channel comes from, for the small print: the season file's
/// date and link, or the league's rule.
pub fn tv_source(tv: Option<&Tv>) -> Option<(String, Option<String>)> {
    let tv = tv.filter(|tv| !tv.outlets.is_empty())?;
    Some(words::tv_source(
        tv.source.as_deref(),
        tv.checked.as_deref(),
    ))
}

/// The game's one pick, the same as on Picks, at the page's "doesn't matter"
/// `line`, and whether there is one: the side `by_rules` takes before the
/// odds' own (decision 0024).
pub fn matters_label(
    game: &Game,
    line: f64,
    by_rules: Option<&str>,
    no_side: Option<NoSide>,
) -> (String, bool) {
    let (root, tier) = game.champion.verdict_at(game, line);
    let lean = game.champion.lean().is_some();
    schedule_words::matters(by_rules, no_side, root.as_deref(), lean, tier)
}

/// Whether a guide built at `built_ms` is older than its expected update
/// at `now_ms`.
pub fn is_stale(built_ms: f64, now_ms: f64) -> bool {
    built_ms.is_finite() && now_ms - built_ms > STALE_AFTER_MS
}

/// Where a game the guide has no result for stands. A live score knows
/// better than the clock, which only counts four hours from kickoff.
pub fn stage(game: &Game, score: Option<&Score>, now_ms: f64) -> kickoff::Status {
    match score {
        Some(score) if score.on => kickoff::Status::InProgress,
        Some(_) => kickoff::Status::Played,
        None => kickoff::status(&game.gameday, game.gametime.as_deref(), now_ms),
    }
}

/// The week's games: the menu's Schedule, for the picked week.
#[component]
pub fn WeekAhead(
    /// The week's guide, a past week's with its finals
    /// ([`Rooting::with_finals`]).
    rooting: Rooting,
    /// Where the week is in the season.
    #[props(default = Span::Now)]
    span: Span,
    /// Whether the fan is in the team's home market, for how to listen.
    #[props(default = true)]
    in_market: bool,
    /// The page's "doesn't matter" line for this browser's A/B arm.
    line: f64,
    /// When the app drew this, in ms since the epoch.
    now: f64,
    /// The live scores, when the live Worker has some (BEAR-015).
    live_feed: Signal<Option<Feed>>,
    /// The page's clock, which moves on only while a game is on.
    clock: Signal<f64>,
) -> Element {
    let now = now.max(clock());
    let playing = span == Span::Now;
    let feed = live_feed.read().clone().filter(|_| playing);
    let live_status = crate::live_status(feed.as_ref(), now);
    let no_score = (playing && live_status.is_none())
        .then(|| crate::no_score(&rooting.games, feed.as_ref(), now))
        .flatten();
    let rows = kickoff_order(&rooting.games, &rooting.played);
    let days = by_day(&rows);
    let built = kickoff::moment_label(&rooting.generated_at);
    let built_ms = crate::live::rfc3339_ms(&rooting.generated_at).unwrap_or(f64::NAN);
    // A past week never changes.
    let stale = span != Span::Past && is_stale(built_ms, now);
    let more = match (span, rooting.week) {
        (Span::Past, _) => words::EXPLAIN_PAST.to_string(),
        (Span::Ahead, Some(week)) => bear_down_core::words::week::ahead_note(week),
        _ => words::EXPLAIN.to_string(),
    };
    let explain = schedule_words::explain(crate::teams::nickname(&rooting.team), &more);
    rsx! {
        document::Stylesheet { href: STYLE }
        section { class: "week-ahead", id: "week-ahead", aria_labelledby: "week-ahead-title",
            h2 { id: "week-ahead-title", "{words::heading(&rooting.when())}" }
            p { class: "explain", "{explain}" }
            if days.is_empty() {
                p { class: "status", "{words::NO_GAMES}" }
            }
            if let Some(status) = live_status {
                p { class: "live-status", role: "status",
                    if status.delayed {
                        span { class: "ds-pill delayed", "Delayed" }
                        " "
                    }
                    "{status.text}"
                }
            }
            if let Some(why) = no_score {
                p { class: "live-status", role: "status", "{why}" }
            }
            for (day, list) in days {
                h3 { class: "week-day", key: "{day}", "{day}" }
                ul { class: "week-games",
                    for row in list {
                        match row {
                            Row::Upcoming(game) => rsx! {
                                WeekGame {
                                    key: "{game.id}",
                                    game: game.clone(),
                                    team: rooting.team.clone(),
                                    line,
                                    by_rules: rooting.by_rules(&game.id).map(|help| help.root_for.clone()),
                                    answer: rooting.answer(game),
                                    no_side: rooting.no_side(game).filter(|_| !rooting.own(game)),
                                    in_market,
                                    now,
                                    score: feed.as_ref().and_then(|f| f.score(&game.id, now)),
                                }
                            },
                            Row::Final(game) => rsx! {
                                FinalGame {
                                    key: "{game.id}",
                                    game: game.clone(),
                                    team: rooting.team.clone(),
                                    past: span == Span::Past,
                                    answer: rooting.said_before(game),
                                }
                            },
                        }
                    }
                }
            }
            p { class: "week-source privacy", "{words::source_line(&built)}" }
            if stale {
                p { class: "status week-stale", "{words::stale_line(&built)}" }
            }
        }
    }
}

/// One game of the week without a result in the guide: still to come, on
/// now, or over with the guide still catching up.
#[component]
fn WeekGame(
    game: Game,
    team: String,
    line: f64,
    /// What the calculator says of it, before the rules and the odds.
    answer: Option<Answer>,
    /// The team the rules alone say to root for (BEAR-024).
    by_rules: Option<String>,
    /// What the rules prove of it when they take no side.
    no_side: Option<NoSide>,
    in_market: bool,
    now: f64,
    score: Option<Score>,
) -> Element {
    let stage = stage(&game, score.as_ref(), now);
    let listen = (stage != kickoff::Status::Played)
        .then_some((game.away.as_str(), game.home.as_str()))
        .and_then(|sides| {
            let time = game.gametime.as_deref();
            listen_way(&game.gameday, time, sides, &team, in_market, now)
        });
    let own = game.away == team || game.home == team;
    let time = score.as_ref().map_or_else(
        || words::clock_label(stage, &game.gameday, game.gametime.as_deref()),
        |score| score.detail.clone(),
    );
    let matchup = score.as_ref().map_or_else(
        || words::matchup(&game.away, &game.home),
        |score| score.line.clone(),
    );
    let delayed = score.as_ref().is_some_and(|score| score.delayed);
    let tv = words::on_tv(stage, &tv_label(game.tv.as_ref()));
    let source = tv_source(game.tv.as_ref());
    // No pick on a game that is over, as on its card in the guide.
    let (matters, pick) = if stage == kickoff::Status::Played {
        (words::UPDATING.to_string(), false)
    } else if let Some(answer) = schedule_words::settled(answer, own) {
        schedule_words::proven(&answer, &team)
    } else {
        matters_label(&game, line, by_rules.as_deref(), no_side)
    };
    rsx! {
        li { class: if own { "week-game own" } else { "week-game" }, "data-game": "{game.id}",
            span { class: "ds-num week-time", "{time}" }
            span { class: "teams",
                "{matchup}"
                if delayed {
                    " "
                    span { class: "ds-pill delayed", "Delayed" }
                }
            }
            span { class: "week-tv",
                "{tv}"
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
            GameLinks { id: game.id.clone(), team: team.clone(), listen }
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
            champion: crate::week_final::Verdict {
                root_for: None,
                tier: "none".to_string(),
                swing: 0.0,
            },
            by_rules: None,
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
            Row::Upcoming(game) => words::time_label(&game.gameday, game.gametime.as_deref()),
            Row::Final(_) => "Final".to_string(),
        };
        assert_eq!(upcoming(days[1].1[0]), "1:00 PM ET");
        assert_eq!(upcoming(days[1].1[2]), "Time not set");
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
    fn matters_follows_the_guides_verdict() {
        let line = bear_down_core::NEGLIGIBLE_SWING;
        for game in &sample().games {
            let (label, pick) = matters_label(game, line, None, None);
            let (root, _) = game.champion.verdict_at(game, line);
            assert_eq!(pick, root.is_some(), "{}", game.id);
            match root {
                Some(team) => {
                    assert!(
                        label.contains(bear_down_core::names::nickname(&team)),
                        "{label}"
                    );
                    assert!(!label.contains('%'), "{label}");
                }
                None => assert!(!label.contains(" odds"), "{label}"),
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
