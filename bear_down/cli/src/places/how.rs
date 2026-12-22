//! How it works (BEAR-016, decision 0021) as the app draws it once its
//! record has loaded, for `how-it-works.html`: what the model uses and
//! can't see, then the published record (`record.json`, written by
//! `bear_down record score` just before `bear_down page`) and the backtest
//! beside it. The words are `bear_down_core::words::how`, shared with
//! `Accuracy` in `web/src/accuracy.rs`; only the markup is here, and it
//! mirrors the app's. `web/tests/prerender.spec.ts` checks that the app's
//! section lands where this was and reads the same.

use std::fmt::Write as _;

use bear_down_core::words::how::{self as words, Columns, Picks, Score};

use crate::prerender::escape;
use crate::record::report::{Backtest, Goal, Report};

/// A goal's plain values, for the shared words.
fn score(goal: &Goal) -> Score {
    Score {
        scored: goal.scored,
        pending: goal.pending,
        brier: goal.brier,
        base_rate_brier: goal.base_rate_brier,
    }
}

/// The game picks `by_source` scored from `source`, when the record has any.
fn source<'a>(report: &'a Report, source: &str) -> Option<&'a Goal> {
    report
        .by_source
        .iter()
        .find(|record| record.source == source)
        .map(|record| &record.games)
}

/// The headline (`words::headline`) for `report`.
fn headline(report: &Report) -> Option<String> {
    words::headline(
        report.error.is_none(),
        score(&report.games),
        report
            .backtest
            .as_ref()
            .map(|past| (past.from, past.to, score(&past.games))),
    )
}

/// The section, with the record when the build has one.
pub fn body(report: Option<&Report>) -> String {
    let mut html = format!(
        "<section class=\"accuracy\" id=\"accuracy\" aria-labelledby=\"accuracy-title\"><h2 id=\"accuracy-title\">{}</h2><p class=\"accuracy-lead\">{}</p>",
        words::TITLE,
        escape(words::LEAD)
    );
    if let Some(line) = report.and_then(headline) {
        let _ = write!(html, "<p class=\"accuracy-headline\">{}</p>", escape(&line));
    }
    let _ = write!(html, "<h3>{}</h3>", escape(words::USES_HEADING));
    html += &list(&words::USES);
    let _ = write!(html, "<h3>{}</h3>", escape(words::CANT_SEE_HEADING));
    html += &list(&words::CANT_SEE);
    let _ = write!(
        html,
        "<h3 id=\"how-accurate\">{}</h3><p>{}</p>",
        escape(words::ACCURATE_HEADING),
        escape(words::ACCURATE_LEAD)
    );
    if let Some(report) = report {
        html += &record(report);
        if let Some(backtest) = &report.backtest {
            let games_line =
                !words::headline_is_this_season(report.error.is_none(), score(&report.games));
            html += &past_seasons(backtest, games_line);
        }
        let _ = write!(
            html,
            "<p class=\"model-version\">{}</p>",
            escape(&words::model_line(&report.model))
        );
    }
    html += "</section>\n";
    html
}

/// `items` as a list.
fn list(items: &[&str]) -> String {
    let mut html = String::from("<ul>");
    for item in items {
        let _ = write!(html, "<li>{}</li>", escape(item));
    }
    html + "</ul>"
}

/// `line` as a paragraph.
fn para(line: &str) -> String {
    format!("<p>{}</p>", escape(line))
}

/// What the site published this season, scored, behind a tap (`Record`).
fn record(report: &Report) -> String {
    if let Some(error) = &report.error {
        return format!(
            "<h3>{}</h3><p class=\"status\">{}</p>",
            escape(words::RECORD_HEADING),
            escape(&words::unread_line(error))
        );
    }
    let mut html = format!(
        "<details class=\"fold accuracy-more\"><summary><h3>{}</h3></summary>",
        escape(words::RECORD_HEADING)
    );
    html += &para(&words::record_line(
        report.started.as_deref(),
        report.builds,
    ));
    let games = &report.games;
    if games.scored > 0 {
        let (line, elo) = (source(report, "line"), source(report, "elo"));
        let tables = words::pick_tables(score(games), line.map(score), elo.map(score));
        for table in &tables {
            let goal = match table.picks {
                Picks::All => games,
                Picks::Line => line.unwrap_or(games),
                Picks::Elo => elo.unwrap_or(games),
            };
            html += &calibration(&table.caption, words::GAME_COLUMNS, goal);
        }
        if tables.len() > 1
            && let Some(line) =
                words::unsplit_line(source(report, "unknown").map_or(0, |goal| goal.scored))
        {
            html += &para(&line);
        }
        if games.scored < words::FEW_GAMES {
            html += &para(words::FEW_LINE);
        }
    } else if games.pending > 0 {
        html += &para(&words::none_played_line(games.pending));
    }
    if report.playoffs.scored > 0 {
        html += &calibration(
            words::PLAYOFFS_CAPTION,
            words::PLAYOFF_COLUMNS,
            &report.playoffs,
        );
    }
    if report.playoffs.pending > 0 || report.champion.pending > 0 {
        html += &para(&words::season_waiting_line(
            report.playoffs.pending,
            report.champion.pending,
        ));
    }
    if let Some(line) = words::spans_line(&report.models) {
        html += &para(&line);
    }
    html += "</details>";
    html
}

/// The same model run on past seasons, behind a tap (`PastSeasons`).
/// `games_line` says the game picks' Brier score here when the headline
/// didn't.
fn past_seasons(backtest: &Backtest, games_line: bool) -> String {
    let (from, to) = (backtest.from, backtest.to);
    let mut html = format!(
        "<details class=\"fold accuracy-more\"><summary><h3>{}</h3></summary>{}",
        escape(&words::past_heading(from, to)),
        para(words::PAST_LEAD)
    );
    html += &calibration(
        &words::past_playoffs_caption(from, to),
        words::PLAYOFF_COLUMNS,
        &backtest.playoffs,
    );
    html += &calibration(
        words::PAST_GAMES_CAPTION,
        words::GAME_COLUMNS,
        &backtest.games,
    );
    for line in words::past_lines(
        score(&backtest.playoffs),
        score(&backtest.champion),
        score(&backtest.games),
        games_line,
    ) {
        let _ = write!(html, "<p class=\"brier\">{}</p>", escape(&line));
    }
    html += "</details>";
    html
}

/// What was said against what happened, range by range (`Calibration`).
fn calibration(caption: &str, columns: Columns, goal: &Goal) -> String {
    let mut html = format!(
        "<div class=\"calibration-wrap\"><table class=\"calibration\"><caption>{}</caption><thead><tr><th scope=\"col\">{}</th><th scope=\"col\">{}</th><th scope=\"col\">{}</th><th scope=\"col\">{}</th></tr></thead><tbody>",
        escape(caption),
        escape(columns.said),
        escape(columns.unit),
        escape(columns.average),
        escape(columns.happened),
    );
    for bin in &goal.bins {
        let _ = write!(
            html,
            "<tr><th scope=\"row\">{}</th><td>{}</td><td>{}</td><td>{}</td></tr>",
            escape(&words::range(bin.low, bin.high)),
            bin.count,
            escape(&words::whole(bin.said)),
            escape(&words::whole(bin.happened))
        );
    }
    html += "</tbody></table></div>";
    html
}

/// The line about the record for `llms.txt`: how accurate the game picks
/// have been, or `None` before any has been scored.
pub fn llms_line(report: &Report) -> Option<String> {
    words::llms_line(report.error.is_none(), score(&report.games))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Report {
        serde_json::from_str(include_str!("../../../web/public/record.json"))
            .unwrap_or_else(|error| panic!("the sample record should parse: {error}"))
    }

    #[test]
    fn shows_the_model_then_the_record_and_the_backtest() {
        let html = body(Some(&sample()));
        let order = [
            "<h2 id=\"accuracy-title\">How it works</h2>",
            "<h3>What the model uses</h3>",
            "<h3>What it can't see</h3>",
            "<h3 id=\"how-accurate\">How accurate is it?</h3>",
            "<summary><h3>This season's record</h3></summary>",
            "<p>Since December 13, 2026, every build",
            "<caption>Our game picks: 12 played, 4 still to play.</caption>",
            "Too few games to judge yet",
            "<h3>Tested on ",
            "<p class=\"model-version\">Model version 2026-12-05.</p>",
        ];
        let mut at = 0;
        for part in order {
            let found = html[at..]
                .find(part)
                .unwrap_or_else(|| panic!("{part} missing or out of order"));
            at += found + part.len();
        }
        assert!(
            html.contains("<th scope=\"row\">60 to 70%</th><td>5</td><td>64%</td><td>60%</td>")
        );
    }

    #[test]
    fn without_a_record_it_still_says_how_the_model_works() {
        let html = body(None);
        assert!(html.contains("<h3>What the model uses</h3>"));
        assert!(!html.contains("This season's record"));
        let mut unread = sample();
        unread.error = Some("HTTP 503".to_string());
        assert!(record(&unread).contains("couldn't be read for this update (HTTP 503)"));
        assert_eq!(llms_line(&unread), None);
    }

    #[test]
    fn the_game_picks_split_into_line_and_elo_once_elo_has_enough() {
        use crate::record::report::SourceRecord;
        let mut report = sample();
        let goal = |scored| Goal {
            scored,
            ..report.games.clone()
        };
        report.by_source = vec![
            SourceRecord {
                source: "line".to_string(),
                games: goal(9),
            },
            SourceRecord {
                source: "elo".to_string(),
                games: goal(words::SPLIT_AT - 1),
            },
        ];
        let one = record(&report);
        assert_eq!(one.matches("<table").count(), 1);
        assert!(one.contains("<caption>Our game picks: 12 played"));
        report.by_source[1].games = goal(words::SPLIT_AT);
        report.by_source.push(SourceRecord {
            source: "unknown".to_string(),
            games: goal(2),
        });
        let two = record(&report);
        assert_eq!(two.matches("<table").count(), 2);
        let line = two
            .find("<caption>Our game picks from the betting line: 9 played")
            .unwrap_or_else(|| panic!("no line table: {two}"));
        let elo = two
            .find("<caption>Our game picks from Elo ratings, before a line was posted: 30 played")
            .unwrap_or_else(|| panic!("no Elo table: {two}"));
        assert!(line < elo);
        assert!(two.contains("<p>2 played games are in neither table"));
    }

    #[test]
    fn llms_says_how_accurate_the_picks_have_been() {
        let line = llms_line(&sample()).unwrap_or_default();
        assert!(
            line.starts_with("12 of our published game picks have been played"),
            "{line}"
        );
        assert!(line.contains("better than the 0.222"), "{line}");
    }
}
