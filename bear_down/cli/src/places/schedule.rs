//! Schedule (BEAR-018, decision 0021) as the app first draws it, for
//! `schedule.html`: every game of the week in kickoff order, with its
//! time, line, win chance, channel and how much it matters, finished games
//! as their score with what we said before them. The words are
//! `bear_down_core::words::schedule`, shared with `WeekAhead` in
//! `web/src/week_ahead.rs` and `FinalGame` in `web/src/week_final.rs`;
//! only the markup is here, and it mirrors the app's.
//! `web/tests/prerender.spec.ts` checks that the app's rows land where
//! these were and read the same.

use std::fmt::Write as _;

use bear_down_core::names::nickname;
use bear_down_core::words::schedule::{self as words, Outcome};
use bear_down_core::{Setting, Tier, kickoff, lean_line};

use crate::clinch::Help;
use crate::prerender::{by_rules, escape, now_ms, when};
use crate::rooting::{GameEntry, Guide, SwingEntry};
use crate::week_ahead::{PlayedEntry, Tv};

/// One row of the week: a game still to come, or a finished one.
enum Row<'a> {
    Upcoming(&'a GameEntry),
    Final(&'a PlayedEntry),
}

impl Row<'_> {
    fn id(&self) -> &str {
        match self {
            Row::Upcoming(game) => &game.id,
            Row::Final(game) => &game.id,
        }
    }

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
    let now = now_ms(guide);
    let mut html = String::from(
        "<section class=\"week-ahead\" id=\"week-ahead\" aria-labelledby=\"week-ahead-title\">",
    );
    let _ = write!(
        html,
        "<h2 id=\"week-ahead-title\">{}</h2><p class=\"explain\">{}</p>",
        escape(&words::heading(&when(guide))),
        escape(words::EXPLAIN),
    );
    if rows.is_empty() {
        let _ = write!(html, "<p class=\"status\">{}</p>", escape(words::NO_GAMES));
    }
    let mut day = None;
    for row in &rows {
        let label = kickoff::day_label(row.id(), row.gameday(), row.gametime());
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
            Row::Upcoming(game) => upcoming(game, guide, now),
            Row::Final(game) => finished(game, &guide.team),
        };
    }
    if day.is_some() {
        html += "</ul>";
    }
    let _ = writeln!(
        html,
        "<p class=\"week-source privacy\">{}</p></section>",
        escape(&words::source_line(&kickoff::moment_label(
            &guide.generated_at
        )))
    );
    html
}

/// A game without a result (`WeekGame`), as the clock has it at `now`, when
/// the guide was built; live scores need the app.
fn upcoming(game: &GameEntry, guide: &Guide, now: f64) -> String {
    let team = guide.team.as_str();
    let status = kickoff::status(&game.gameday, game.gametime.as_deref(), now);
    let own = game.away == team || game.home == team;
    let mut html = format!(
        "<li class=\"{}\" data-game=\"{}\"><span class=\"ds-num week-time\">{}</span><span class=\"teams\">{}</span><span class=\"ds-num meta\">{}</span><span class=\"week-tv\">{}{}</span>",
        if own { "week-game own" } else { "week-game" },
        escape(&game.id),
        escape(&words::clock_label(
            status,
            &game.gameday,
            game.gametime.as_deref()
        )),
        escape(&words::matchup(&game.away, &game.home)),
        escape(&words::odds_line(
            status,
            game.spread_line,
            game.home_win_probability,
            &game.home,
            &game.away
        )),
        escape(&words::on_tv(status, &tv_label(game.tv.as_ref()))),
        source(game.tv.as_ref()),
    );
    let (matters, pick) = if status == kickoff::Status::Played {
        (words::UPDATING.to_string(), false)
    } else {
        matters_label(&game.champion, by_rules(guide, game))
    };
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
    let outcome = Outcome::of(game.champion.root_for.as_deref(), winner);
    let pill = match outcome {
        Outcome::Good => "ds-pill week-matters week-good",
        Outcome::Bad => "ds-pill week-matters week-bad",
        Outcome::Tie | Outcome::NoMatter => "ds-pill week-matters",
    };
    let label = words::outcome_label(outcome, &game.champion.tier, nick);
    let said = words::said_before(
        game.champion.root_for.as_deref(),
        game.champion.swing,
        &game.champion.tier,
    );
    let mut html = format!(
        "<li class=\"{}\" data-game=\"{}\"><details class=\"week-final\"><summary><span class=\"ds-num week-time\">{}</span><span class=\"ds-num teams\">{}</span><span class=\"{pill}\">{}</span></summary><div class=\"week-before\"><p>{}</p><p class=\"meta\">",
        if own {
            "week-game final own"
        } else {
            "week-game final"
        },
        escape(&game.id),
        escape(words::FINAL),
        escape(&words::score_line(
            &game.away,
            game.away_score,
            &game.home,
            game.home_score
        )),
        escape(&label),
        escape(&said),
    );
    if let Some(line) = words::line_label(game.spread_line, &game.home, &game.away) {
        html += &escape(&words::line_was(&line));
    }
    let _ = write!(
        html,
        "{}</p><p class=\"week-tv\">{}{}</p></div></details></li>",
        escape(&words::chance_before(
            game.home_win_probability,
            &game.home,
            &game.away
        )),
        escape(&words::was_on(&tv_label(game.tv.as_ref()))),
        source(game.tv.as_ref()),
    );
    html
}

/// Who shows the game (`words::tv_label`).
fn tv_label(tv: Option<&Tv>) -> String {
    words::tv_label(
        tv.map(|tv| tv.outlets.as_slice()),
        tv.is_some_and(|tv| tv.regional),
    )
}

/// Where the channel comes from, in small print after it: the season
/// file's date and link, or the league's rule.
fn source(tv: Option<&Tv>) -> String {
    let Some(tv) = tv.filter(|tv| !tv.outlets.is_empty()) else {
        return String::new();
    };
    let (text, url) = words::tv_source(tv.source.as_deref(), tv.checked.as_deref());
    let link = url.map_or_else(String::new, |url| {
        format!(", <a href=\"{}\" rel=\"noopener\">source</a>", escape(&url))
    });
    format!(
        "<span class=\"watch-source\"> ({}{link})</span>",
        escape(&text)
    )
}

/// How much the game matters on the Super Bowl goal: the pick and its
/// swing, the side the rules take when the odds take none, or why there is
/// none, at the published "doesn't matter" line.
fn matters_label(swing: &SwingEntry, by_rules: Option<&Help>) -> (String, bool) {
    match &swing.root_for {
        Some(team) => {
            let flips: Vec<Setting> = swing
                .flips_under
                .iter()
                .filter_map(|name| Setting::from_name(name))
                .collect();
            (
                words::matters_label(
                    nickname(team),
                    lean_line(&flips).is_some(),
                    swing.swing,
                    "Super Bowl odds",
                ),
                true,
            )
        }
        None => match by_rules {
            Some(help) => (words::pick_label(nickname(&help.root_for), false), true),
            None => (
                words::no_pick_label(Tier::from_name(&swing.tier).unwrap_or(Tier::Negligible))
                    .to_string(),
                false,
            ),
        },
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
        assert!(html.contains("<h2 id=\"week-ahead-title\">Schedule: Week "));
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
    fn tv_and_its_source_read_like_the_apps() {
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
        assert_eq!(tv_label(None), "not listed");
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
        assert!(html.contains("Was on not listed</p>"));
        played.away_score = 10;
        assert!(finished(&played, "CHI").contains("Bad for the Bears"));
    }
}
