//! Schedule (BEAR-018, decision 0021) as the app first draws it, for
//! `schedule.html`: every game of the week in kickoff order, with its
//! time, channel and who to root for, finished games as their
//! score with what we said before them. The words are `schedule_words` and
//! `bear_down_core::words::schedule`, shared with `WeekAhead` in
//! `web/src/week_ahead.rs` and `FinalGame` in `web/src/week_final.rs`;
//! only the markup is here, and it mirrors the app's.
//! `web/tests/prerender.spec.ts` checks that the app's rows land where
//! these were and read the same.

use std::fmt::Write as _;

use bear_down_core::names::nickname;
use bear_down_core::words::schedule::{self as words, Outcome};
use bear_down_core::{Setting, Tier, kickoff, lean_line};

use crate::clinch::Move;
use crate::game_links;
use crate::pick_words::NoSide;
use crate::prerender::{answer, by_rules, escape, kickoff_attr, no_side, now_ms, when};
use crate::rooting::{GameEntry, Guide, SwingEntry};
use crate::schedule_words;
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
        escape(&schedule_words::explain(
            nickname(&guide.team),
            words::EXPLAIN
        )),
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
            Row::Final(game) => finished(game, guide),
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
        "<li class=\"{}\" data-game=\"{}\"{}><span class=\"ds-num week-time\">{}</span><span class=\"teams\">{}</span><span class=\"week-tv\">{}{}</span>",
        if own { "week-game own" } else { "week-game" },
        escape(&game.id),
        kickoff_attr(&game.gameday, game.gametime.as_deref()),
        escape(&words::clock_label(
            status,
            &game.gameday,
            game.gametime.as_deref()
        )),
        escape(&words::matchup(&game.away, &game.home)),
        escape(&words::on_tv(status, &tv_label(game.tv.as_ref()))),
        source(game.tv.as_ref()),
    );
    let (matters, pick) = if status == kickoff::Status::Played {
        (words::UPDATING.to_string(), false)
    } else {
        pick(guide, game)
    };
    let _ = write!(
        html,
        "{}<span class=\"{}\">{}</span></li>",
        game_links::row(
            &game.id,
            team,
            &game_links::listen(
                &game.gameday,
                game.gametime.as_deref(),
                (&game.away, &game.home),
                team,
                now
            )
        ),
        if pick {
            "ds-pill week-matters pick"
        } else {
            "ds-pill week-matters"
        },
        escape(&matters)
    );
    html
}

/// The pill on a game still to come, and whether it holds a pick: what
/// the calculator says of it, or else the rules' side before the odds' own.
/// The Threats place says the same under a rival's name.
pub(super) fn pick(guide: &Guide, game: &GameEntry) -> (String, bool) {
    let team = guide.team.as_str();
    let own = game.away == team || game.home == team;
    if let Some(answer) = schedule_words::settled(answer(guide, game), own) {
        schedule_words::proven(&answer, team)
    } else {
        matters_label(
            &game.champion,
            by_rules(guide, game),
            no_side(guide, game).filter(|_| !own),
        )
    }
}

/// A finished game (`FinalGame`): the score and what it meant, opening
/// onto what we said before it. Closed, as the app draws it.
fn finished(game: &PlayedEntry, guide: &Guide) -> String {
    let team = guide.team.as_str();
    let nick = nickname(team);
    let own = game.away == team || game.home == team;
    let winner = match game.home_score.cmp(&game.away_score) {
        std::cmp::Ordering::Greater => Some(game.home.as_str()),
        std::cmp::Ordering::Less => Some(game.away.as_str()),
        std::cmp::Ordering::Equal => None,
    };
    // What the calculator said before the week's first game, or else the side
    // the rules took, stands in place of the estimate of then
    // (`schedule_words.rs`).
    let answer = guide
        .proven_before
        .as_ref()
        .and_then(|proven| proven.answer(&game.id, own));
    let settled = schedule_words::finished_without_odds(
        answer,
        game.by_rules.as_deref(),
        (team, own),
        winner,
        false,
    );
    let outcome = settled.as_ref().map_or_else(
        || Outcome::of(game.champion.root_for.as_deref(), winner),
        |said| said.outcome,
    );
    let pill = match outcome {
        Outcome::Good => "ds-pill week-matters week-good",
        Outcome::Bad => "ds-pill week-matters week-bad",
        Outcome::Tie | Outcome::NoMatter => "ds-pill week-matters",
    };
    let (label, said) = match settled {
        Some(said) => (said.label, said.said),
        None => (
            words::outcome_label(outcome, &game.champion.tier, nick),
            words::said_before(
                game.champion.root_for.as_deref(),
                game.champion.swing,
                &game.champion.tier,
            ),
        ),
    };
    let mut html = format!(
        "<li class=\"{}\" data-game=\"{}\"><details class=\"week-final\"><summary><span class=\"ds-num week-time\">{}</span><span class=\"ds-num teams\">{}</span><span class=\"{pill}\">{}</span></summary><div class=\"week-before\"><p>{}</p>",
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
    let _ = write!(
        html,
        "<p class=\"week-tv\">{}{}</p>{}</div></details></li>",
        escape(&words::was_on(&tv_label(game.tv.as_ref()))),
        source(game.tv.as_ref()),
        game_links::row(&game.id, team, ""),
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

/// The pick on the Super Bowl goal, at the published "doesn't matter" line,
/// and whether there is one: the side the rules take before the odds' own.
fn matters_label(
    swing: &SwingEntry,
    by_rules: Option<&Move>,
    no_side: Option<NoSide>,
) -> (String, bool) {
    let flips: Vec<Setting> = swing
        .flips_under
        .iter()
        .filter_map(|name| Setting::from_name(name))
        .collect();
    schedule_words::matters(
        by_rules.map(|help| help.root_for.as_str()),
        no_side,
        swing.root_for.as_deref(),
        lean_line(&flips).is_some(),
        Tier::from_name(&swing.tier).unwrap_or(Tier::Negligible),
    )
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
        for gone in ["The line was", "to win", "favored"] {
            assert!(!html.contains(gone), "{gone}: {html}");
        }
        assert!(html.contains("Was on not listed</p>"));
        played.away_score = 10;
        assert!(finished(&played, &guide).contains("Bad for the Bears"));
    }

    /// The estimate from before the week took the Chiefs; the calculator had
    /// proven the Bills' side, and the page had shown that.
    #[test]
    fn a_finished_game_is_good_or_bad_for_the_proven_side() {
        let mut guide = sample();
        let played: PlayedEntry = serde_json::from_value(serde_json::json!({
            "id": "2026_13_KC_BUF", "gameday": "2026-11-26", "gametime": "20:20",
            "away": "KC", "home": "BUF", "away_score": 27, "home_score": 20,
            "home_win_probability": 0.59, "odds_source": "elo",
            "champion": {"root_for": "KC", "tier": "matters", "swing": -0.0123},
            "playoffs": {"root_for": null, "tier": "none", "swing": 0.0}
        }))
        .unwrap_or_else(|error| panic!("{error}"));
        let proven = |lists: serde_json::Value| {
            serde_json::from_value(lists).unwrap_or_else(|error| panic!("{error}"))
        };
        assert!(finished(&played, &guide).contains("Good for the Bears"));
        guide.proven_before = Some(proven(serde_json::json!({
            "version": "4.0",
            "sides": [{"id": "2026_13_KC_BUF", "root_for": "BUF", "by": "curve", "swing": 9}]
        })));
        let html = finished(&played, &guide);
        assert!(html.contains("week-bad\">Bad for the Bears"), "{html}");
        assert!(
            html.contains(
                "<p>We rooted for the Bills: proven, a Bills win gave the Bears the better chance at the Super Bowl.</p>"
            ),
            "{html}"
        );
        assert!(!html.contains('%'), "{html}");
        // A game the search left open keeps the estimate of then.
        guide.proven_before = Some(proven(serde_json::json!({
            "version": "4.0", "sides": [], "out_of_time": ["2026_13_KC_BUF"]
        })));
        assert!(finished(&played, &guide).contains("We rooted for the Chiefs"));
        // So does one the rules had no side in; where they had one, the page
        // named that.
        let mut ruled = played.clone();
        ruled.by_rules = Some("BUF".to_string());
        let html = finished(&ruled, &guide);
        assert!(html.contains("week-bad\">Bad for the Bears"), "{html}");
        assert!(
            html.contains("<p>We rooted for the Bills: by the "),
            "{html}"
        );
        assert!(!html.contains('%'), "{html}");
        guide.proven_before = Some(proven(serde_json::json!({
            "version": "4.0", "sides": [], "cannot_matter": ["2026_13_KC_BUF"]
        })));
        let html = finished(&played, &guide);
        assert!(html.contains("affect the Bears"), "{html}");
        assert!(
            html.contains("no result here could change the Bears"),
            "{html}"
        );
    }

    /// A team that is out, in a week the calculator left open: the odds say
    /// that its own game can't matter.
    #[test]
    fn a_teams_own_game_is_its_pick_once_it_is_out() {
        let mut guide = sample();
        guide.proven = None;
        guide.proven_before = None;
        guide.clinch = None;
        guide.games[0].champion.root_for = None;
        guide.games[0].champion.tier = "none".to_string();
        assert!(!pick(&guide, &guide.games[0]).1);
        guide.games[0].home = "CHI".to_string();
        assert_eq!(
            pick(&guide, &guide.games[0]),
            ("Root for the Bears".to_string(), true)
        );
        let lost: PlayedEntry = serde_json::from_value(serde_json::json!({
            "id": "2026_13_CHI_BUF", "gameday": "2026-11-26", "gametime": "20:20",
            "away": "CHI", "home": "BUF", "away_score": 10, "home_score": 20,
            "home_win_probability": 0.59, "odds_source": "elo",
            "champion": {"root_for": null, "tier": "none", "swing": 0.0},
            "playoffs": {"root_for": null, "tier": "none", "swing": 0.0}
        }))
        .unwrap_or_else(|error| panic!("{error}"));
        let html = finished(&lost, &guide);
        assert!(html.contains("week-bad\">Bad for the Bears"), "{html}");
    }
}
