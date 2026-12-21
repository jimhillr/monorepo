//! How it works (BEAR-016, decision 0021) as the app draws it once its
//! record has loaded, for `how-it-works.html`: what the model uses and
//! can't see, then the published record (`record.json`, written by
//! `bear_down record score` just before `bear_down page`) and the backtest
//! beside it. Keep it in step with `Accuracy` in `web/src/accuracy.rs`;
//! `web/tests/prerender.spec.ts` checks that the app's section lands where
//! this was and reads the same.

use std::fmt::Write as _;

use crate::prerender::escape;
use crate::record::report::{Backtest, Bin, Goal, Report};

/// Fewer scored games than this and the page says they are too few to
/// judge by (`FEW_GAMES` in `web/src/accuracy.rs`).
const FEW_GAMES: usize = 100;

/// The section, with the record when the build has one.
pub fn body(report: Option<&Report>) -> String {
    let mut html = String::from(
        "<section class=\"accuracy\" id=\"accuracy\" aria-labelledby=\"accuracy-title\"><h2 id=\"accuracy-title\">How it works</h2>",
    );
    html += "<p>We play out the rest of the season 100,000 times, once with each result of each game, and see which result helps your team more.</p>";
    html += "<h3>What the model uses</h3><ul><li>A game's win chance comes from the betting line when one is posted (this week's games and usually next week's), and after that from Elo team ratings, built from game results and moved three quarters of the way toward what those lines say about each team.</li><li>Season odds come from playing out the rest of the season 100,000 times with those chances, letting each team be better or worse than its rating, and applying the NFL's tiebreakers and playoff bracket.</li></ul>";
    html += "<h3>What it can't see</h3><ul><li>Injuries, rest and weather, except as far as the betting line already counts them. Games past next week see them only through this week's and next week's lines.</li><li>News after the line we read: the line can move before kickoff.</li><li>Teams changing late in a season, like resting starters once a seed is settled.</li></ul>";
    html += "<h3 id=\"how-accurate\">How accurate is it?</h3><p>Every number is a chance, not a promise: a team we give 70% should still lose about three times in ten. What you can check is whether our 70% calls come true about 70% of the time.</p>";
    if let Some(report) = report {
        html += &record(report);
        if let Some(backtest) = &report.backtest {
            html += &past_seasons(backtest);
        }
        let _ = write!(
            html,
            "<p class=\"model-version\">Model version {}.</p>",
            escape(&report.model)
        );
    }
    html += "</section>\n";
    html
}

/// What the site published this season, scored (`Record`).
fn record(report: &Report) -> String {
    let mut html = String::from("<h3>What we've said this season</h3>");
    if let Some(error) = &report.error {
        let _ = write!(
            html,
            "<p class=\"status\">The record of past predictions couldn't be read for this update ({}). Nothing is lost: it is kept apart from this page and shows again with the next update.</p>",
            escape(error)
        );
        return html;
    }
    let _ = write!(html, "<p>{}</p>", escape(&record_line(report)));
    let games = &report.games;
    if games.scored > 0 {
        html += &calibration(
            &format!(
                "Our game picks: {} played, {} still to play.",
                games.scored, games.pending
            ),
            "We said the favorite wins",
            "Games",
            "Favorite won",
            games,
        );
        if games.scored < FEW_GAMES {
            html += "<p>That's too few games to judge by: a run of luck either way moves these numbers a lot. The test on past seasons below is the better guide for now.</p>";
        }
        if let Some(line) = brier_line("Game picks", games) {
            let _ = write!(html, "<p class=\"brier\">{}</p>", escape(&line));
        }
    } else if games.pending > 0 {
        let _ = write!(
            html,
            "<p>None of the {} games we've given a chance for has been played yet.</p>",
            games.pending
        );
    }
    if report.playoffs.scored > 0 {
        html += &calibration(
            "Our playoff odds, by what we said at the start of each week.",
            "We said a team makes the playoffs",
            "Team-weeks",
            "Made it",
            &report.playoffs,
        );
    }
    if report.playoffs.pending > 0 || report.champion.pending > 0 {
        let _ = write!(
            html,
            "<p>Season odds are scored once the outcome is known: playoff odds when the playoff field is set ({} waiting), Super Bowl odds when it has been played ({} waiting).</p>",
            report.playoffs.pending, report.champion.pending
        );
    }
    if report.models.len() > 1 {
        let _ = write!(
            html,
            "<p>The record spans more than one version of the model ({}). Each prediction is kept with the version that made it.</p>",
            escape(&report.models.join(", "))
        );
    }
    html
}

/// The same model run on past seasons (`PastSeasons`).
fn past_seasons(backtest: &Backtest) -> String {
    let (from, to) = (backtest.from, backtest.to);
    let mut html = format!(
        "<h3>Tested on {from} to {to}</h3><p>Before trusting it with this season, we ran the same model on every season from {from} to {to}, using only what was known before each week.</p>"
    );
    html += &calibration(
        &format!("Playoff odds, {from} to {to}, at the start of every week."),
        "We said a team makes the playoffs",
        "Team-weeks",
        "Made it",
        &backtest.playoffs,
    );
    html += &calibration(
        "Game win chances from the betting line, from the favorite's side.",
        "We said the favorite wins",
        "Games",
        "Favorite won",
        &backtest.games,
    );
    for line in [
        brier_line("Playoff odds", &backtest.playoffs),
        brier_line("Super Bowl odds", &backtest.champion),
        brier_line("Game win chances", &backtest.games),
    ]
    .into_iter()
    .flatten()
    {
        let _ = write!(html, "<p class=\"brier\">{}</p>", escape(&line));
    }
    html
}

/// What was said against what happened, range by range (`Calibration`).
fn calibration(caption: &str, said: &str, unit: &str, happened: &str, goal: &Goal) -> String {
    let mut html = format!(
        "<div class=\"calibration-wrap\"><table class=\"calibration\"><caption>{}</caption><thead><tr><th scope=\"col\">{said}</th><th scope=\"col\">{unit}</th><th scope=\"col\">Average said</th><th scope=\"col\">{happened}</th></tr></thead><tbody>",
        escape(caption)
    );
    for bin in &goal.bins {
        let _ = write!(
            html,
            "<tr><th scope=\"row\">{}</th><td>{}</td><td>{}</td><td>{}</td></tr>",
            range(bin),
            bin.count,
            whole(bin.said),
            whole(bin.happened)
        );
    }
    html += "</tbody></table></div>";
    html
}

/// A share as a whole percent, as in "70%".
fn whole(share: f64) -> String {
    format!("{:.0}%", share * 100.0)
}

/// A bin's range, as in "60 to 70%".
fn range(bin: &Bin) -> String {
    format!("{:.0} to {}", bin.low * 100.0, whole(bin.high))
}

/// The day of an RFC 3339 time, as "December 13, 2026"; anything else as
/// given.
fn day(rfc3339: &str) -> String {
    const MONTHS: [&str; 12] = [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ];
    let part =
        |range: std::ops::Range<usize>| rfc3339.get(range).and_then(|s| s.parse::<usize>().ok());
    match (part(0..4), part(5..7), part(8..10)) {
        (Some(year), Some(month @ 1..=12), Some(day)) => {
            format!("{} {day}, {year}", MONTHS[month - 1])
        }
        _ => rfc3339.to_string(),
    }
}

/// The record's opening line.
fn record_line(report: &Report) -> String {
    match &report.started {
        None => "We save every build of this page exactly as it is published, starting now. The record will show here once a game we gave a chance for has been played.".to_string(),
        Some(started) => format!(
            "Since {}, every build of this page has been saved exactly as published and is never rebuilt ({} {} so far). Each game is scored on the last win chance we showed before it was played, and season odds on what we showed at the start of each week.",
            day(started),
            report.builds,
            if report.builds == 1 { "build" } else { "builds" },
        ),
    }
}

/// What a Brier score means, beside the bar it has to clear.
fn brier_line(what: &str, goal: &Goal) -> Option<String> {
    let brier = goal.brier?;
    let base = goal.base_rate_brier?;
    let verdict = if brier < base {
        "better than"
    } else {
        "no better than"
    };
    Some(format!(
        "{what}: Brier score {brier:.3}, {verdict} the {base:.3} of always saying how often it happens (lower is better)."
    ))
}

/// The line about the record for `llms.txt`: how accurate the game picks
/// have been, or `None` before any has been scored.
pub fn llms_line(report: &Report) -> Option<String> {
    let games = &report.games;
    let (brier, base) = (games.brier?, games.base_rate_brier?);
    (games.scored > 0 && report.error.is_none()).then(|| {
        let verdict = if brier < base {
            "better than"
        } else {
            "no better than"
        };
        format!(
            "{} of our published game picks have been played; their Brier score is {brier:.3}, {verdict} the {base:.3} of always saying how often the favorite wins (lower is better).",
            games.scored
        )
    })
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
            "<h3>What we've said this season</h3>",
            "<p>Since December 13, 2026, every build",
            "<caption>Our game picks: 12 played, 4 still to play.</caption>",
            "too few games to judge by",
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
        assert!(!html.contains("What we've said"));
        let mut unread = sample();
        unread.error = Some("HTTP 503".to_string());
        assert!(record(&unread).contains("couldn't be read for this update (HTTP 503)"));
        assert_eq!(llms_line(&unread), None);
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
