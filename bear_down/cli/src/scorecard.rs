//! The text of `docs/model-scorecard.md`, from the backtest's forecasts.

use std::fmt::Write as _;

use bear_down_core::EloParams;
use bear_down_core::Schedule;
use bear_down_core::backtest::{
    Forecasts, PlayoffTweak, Scores, SeasonOdds, SingleGames, line_scores, playoff_scores,
};
use bear_down_core::sim::SPREAD_SIGMA;

/// Everything the scorecard shows.
pub struct Scorecard {
    /// The first season scored.
    pub from: u16,
    /// The last season scored.
    pub to: u16,
    /// Seasons simulated for each past week.
    pub simulations: u32,
    pub games: SingleGames,
    /// The simulator's ratings (Elo with the lines' share, decision 0020)
    /// by weeks ahead (the index).
    pub weeks_ahead: Vec<Forecasts>,
    /// Elo alone by weeks ahead, to compare.
    pub weeks_ahead_elo: Vec<Forecasts>,
    pub season_odds: SeasonOdds,
    /// The line's scores for each divisor tried, on the earlier and the
    /// later half of the seasons.
    pub line_sigmas: Vec<(f64, Option<Scores>, Option<Scores>)>,
    /// Elo's playoff-game scores for each change tried, on the earlier and
    /// the later half of the seasons.
    pub playoff_tweaks: Vec<(PlayoffTweak, Option<Scores>, Option<Scores>)>,
    /// The in-game win chance, when the play-by-play snapshots were read.
    pub live: Option<crate::live_scorecard::LiveCard>,
}

/// The divisors compared with [`SPREAD_SIGMA`].
const SIGMAS: [f64; 6] = [10.5, 11.0, SPREAD_SIGMA, 12.0, 13.45, 15.0];

/// The line's scores for each of [`SIGMAS`] on the two halves of the
/// seasons `from..=to`, so a better value has to win on both.
pub fn line_sigmas(
    schedule: &Schedule,
    from: u16,
    to: u16,
) -> Vec<(f64, Option<Scores>, Option<Scores>)> {
    let middle = from + (to - from) / 2;
    SIGMAS
        .iter()
        .map(|&sigma| {
            (
                sigma,
                line_scores(schedule, from..=middle, sigma),
                line_scores(schedule, middle + 1..=to, sigma),
            )
        })
        .collect()
}

/// The playoff changes compared with Elo as it is: a rest bonus for the
/// bye team, and a smaller or larger rating gap (`docs/elo-tuning.md`).
const PLAYOFF_TWEAKS: [(f64, f64); 6] = [
    (0.0, 1.0),
    (20.0, 1.0),
    (40.0, 1.0),
    (0.0, 0.8),
    (0.0, 1.2),
    (20.0, 0.8),
];

/// Elo's playoff-game scores with each of [`PLAYOFF_TWEAKS`] on the two
/// halves of the seasons `from..=to`, so a change has to win on both.
pub fn playoff_tweaks(
    schedule: &Schedule,
    params: EloParams,
    from: u16,
    to: u16,
) -> Vec<(PlayoffTweak, Option<Scores>, Option<Scores>)> {
    let middle = from + (to - from) / 2;
    PLAYOFF_TWEAKS
        .iter()
        .map(|&(bye_rest, gap_scale)| {
            let tweak = PlayoffTweak {
                bye_rest,
                gap_scale,
            };
            (
                tweak,
                playoff_scores(schedule, params, from..=middle, tweak),
                playoff_scores(schedule, params, middle + 1..=to, tweak),
            )
        })
        .collect()
}

const FAVORITE_EDGES: [f64; 10] = [0.5, 0.55, 0.6, 0.65, 0.7, 0.75, 0.8, 0.85, 0.9, 1.0];
const PLAYOFF_EDGES: [f64; 13] = [
    0.0, 0.05, 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9, 0.95, 1.0,
];
const CHAMPION_EDGES: [f64; 9] = [0.0, 0.01, 0.02, 0.05, 0.1, 0.15, 0.2, 0.3, 1.0];
const WEEK_RANGES: [(usize, usize); 6] = [(1, 4), (5, 8), (9, 12), (13, 15), (16, 18), (1, 18)];

fn percent(share: f64) -> String {
    format!("{:.1}%", share * 100.0)
}

/// One `| name | count | Brier | log loss | slope |` row.
fn score_row(out: &mut String, name: &str, forecasts: &Forecasts) {
    let Some(scores) = forecasts.scores() else {
        return;
    };
    let slope = scores
        .slope
        .map_or("n/a".to_string(), |slope| format!("{slope:.2}"));
    let _ = writeln!(
        out,
        "| {name} | {} | {:.4} | {:.4} | {slope} |",
        scores.count, scores.brier, scores.log_loss
    );
}

const SCORE_HEADER: &str = "| Brier score | Log loss | Slope |\n| --- | --- | --- | --- | --- |\n";

fn bins_table(out: &mut String, said: &str, happened: &str, forecasts: &Forecasts, edges: &[f64]) {
    let _ = writeln!(out, "| {said} | Forecasts | Average said | {happened} |");
    out.push_str("| --- | --- | --- | --- |\n");
    for bin in forecasts.bins(edges) {
        let _ = writeln!(
            out,
            "| {} to {} | {} | {} | {} |",
            percent(bin.low),
            percent(bin.high),
            bin.count,
            percent(bin.predicted),
            percent(bin.actual)
        );
    }
    out.push('\n');
}

fn single_games(out: &mut String, card: &Scorecard) {
    let games = &card.games;
    out.push_str("## Single games\n\nThe home team's win chance just before each game.\n\n");
    let _ = write!(out, "| Source | Games {SCORE_HEADER}");
    score_row(out, "Elo, every game", &games.elo);
    score_row(out, "Betting line", &games.line);
    score_row(out, "Elo, games with a line", &games.elo_where_line);
    score_row(out, "Elo, playoff games", &games.elo_playoffs);
    score_row(out, "Betting line, playoff games", &games.line_playoffs);
    out.push_str("\n### The betting line, from the favorite's side\n\n");
    bins_table(
        out,
        "We said the favorite wins",
        "Favorite won",
        &games.line.favorites(),
        &FAVORITE_EDGES,
    );
    out.push_str("### The line's divisor\n\n");
    let _ = writeln!(
        out,
        "A line becomes a win chance as `Φ(spread / divisor)`; the model uses {SPREAD_SIGMA}. \
         A better value has to win on both halves of the seasons.\n"
    );
    out.push_str("| Divisor | Brier, earlier half | Brier, later half | Log loss, earlier | Log loss, later |\n");
    out.push_str("| --- | --- | --- | --- | --- |\n");
    for (sigma, early, late) in &card.line_sigmas {
        if let (Some(early), Some(late)) = (early, late) {
            let _ = writeln!(
                out,
                "| {sigma} | {:.5} | {:.5} | {:.4} | {:.4} |",
                early.brier, late.brier, early.log_loss, late.log_loss
            );
        }
    }
    out.push('\n');
    playoff_tweak_table(out, card);
}

fn playoff_tweak_table(out: &mut String, card: &Scorecard) {
    out.push_str("### Playoff games: rest and the rating gap\n\n");
    let _ = writeln!(
        out,
        "Elo on playoff games with a rest bonus for a team coming off a bye (divisional round \
         only) and the two teams' rating gap scaled, home field aside. The simulator uses a \
         bonus of {} and a scale of 1. A change has to win on both halves of the seasons.\n",
        EloParams::default().bye_rest
    );
    out.push_str(
        "| Bye rest | Gap scale | Brier, earlier half | Brier, later half | Log loss, earlier | Log loss, later |\n",
    );
    out.push_str("| --- | --- | --- | --- | --- | --- |\n");
    for (tweak, early, late) in &card.playoff_tweaks {
        if let (Some(early), Some(late)) = (early, late) {
            let _ = writeln!(
                out,
                "| {} | {} | {:.4} | {:.4} | {:.4} | {:.4} |",
                tweak.bye_rest,
                tweak.gap_scale,
                early.brier,
                late.brier,
                early.log_loss,
                late.log_loss
            );
        }
    }
    out.push('\n');
}

fn weeks_ahead(out: &mut String, card: &Scorecard) {
    out.push_str(
        "## Ratings, weeks ahead\n\nRatings frozen before a week, predicting regular-season games \
         that many weeks later. The simulator plays every game past next week with today's \
         ratings, so these are the chances it uses. They are Elo moved part of the way toward \
         what the betting lines for that week and the next say about each team (decision 0020); \
         Elo alone is beside them.\n\n",
    );
    out.push_str(
        "| Weeks ahead | Games | Brier, with the lines | Brier, Elo alone | Slope, with the lines | Slope, Elo alone |\n\
         | --- | --- | --- | --- | --- | --- |\n",
    );
    let slope = |scores: &Scores| {
        scores
            .slope
            .map_or("n/a".to_string(), |slope| format!("{slope:.2}"))
    };
    for (weeks, (market, elo)) in card
        .weeks_ahead
        .iter()
        .zip(&card.weeks_ahead_elo)
        .enumerate()
    {
        // The last weeks have too few games to score.
        if market.len() < 500 {
            continue;
        }
        if let (Some(market), Some(elo)) = (market.scores(), elo.scores()) {
            let _ = writeln!(
                out,
                "| {weeks} | {} | {:.4} | {:.4} | {} | {} |",
                market.count,
                market.brier,
                elo.brier,
                slope(&market),
                slope(&elo)
            );
        }
    }
    out.push('\n');
}

fn season_goal(
    out: &mut String,
    title: &str,
    happened: &str,
    by_week: &[Forecasts],
    edges: &[f64],
) {
    let _ = writeln!(out, "### {title}\n");
    let _ = write!(out, "| Weeks | Team-weeks {SCORE_HEADER}");
    for (first, last) in WEEK_RANGES {
        let name = format!("{first} to {last}");
        score_row(out, &name, &SeasonOdds::weeks(by_week, first..=last));
    }
    out.push('\n');
    let all = SeasonOdds::weeks(by_week, 1..=by_week.len());
    if let Some(scores) = all.scores() {
        let _ = writeln!(
            out,
            "Always saying the base rate scores {:.4}.\n",
            scores.base_rate_brier
        );
    }
    bins_table(out, "We said", happened, &all, edges);
}

fn season_odds(out: &mut String, card: &Scorecard) {
    let _ = writeln!(
        out,
        "## Season odds\n\nEvery team's odds before each week, from {} simulated seasons built \
         only on what was known then (results before the week, betting lines for it and the \
         next), against what happened. These are the numbers at the top of the page.\n",
        card.simulations
    );
    let odds = &card.season_odds;
    season_goal(
        out,
        "Making the playoffs",
        "Made the playoffs",
        &odds.playoffs,
        &PLAYOFF_EDGES,
    );
    season_goal(
        out,
        "Winning the Super Bowl",
        "Won it",
        &odds.champion,
        &CHAMPION_EDGES,
    );
}

/// The scorecard as Markdown. `date` is the day it was generated.
pub fn render(card: &Scorecard, date: &str) -> String {
    let mut out = String::new();
    let _ = writeln!(
        out,
        "# Model scorecard\n\nHow well bear_down's numbers would have predicted the {} to {} \
         seasons. Generated {date} by `bear_down backtest` (from the `bear_down` folder: \
         `cargo run --release -p bear_down_cli -- backtest`); don't edit it by hand. What the \
         numbers mean for the model is in \
         [plans/2026-12-prediction-model.md](plans/2026-12-prediction-model.md).\n\n\
         - **Brier score:** the mean squared gap between the chance given and what happened. \
         Lower is better; always saying 50% scores 0.25.\n\
         - **Log loss:** like the Brier score, but harder on confident misses.\n\
         - **Slope:** 1.00 is calibrated. Under 1 the odds are too extreme (overconfident); \
         over 1 they are not confident enough.\n",
        card.from, card.to
    );
    single_games(&mut out, card);
    weeks_ahead(&mut out, card);
    season_odds(&mut out, card);
    if let Some(live) = &card.live {
        crate::live_scorecard::render(&mut out, live);
    }
    out.truncate(out.trim_end().len());
    out.push('\n');
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::backtest::build;

    fn card() -> Scorecard {
        let csv = include_str!("../../core/fixtures/seasons.csv");
        let schedule = Schedule::parse(csv).unwrap_or_else(|error| panic!("{error}"));
        build(&schedule, 2022, 20).unwrap_or_else(|error| panic!("{error}"))
    }

    #[test]
    fn has_every_section_and_the_date() {
        let text = render(&card(), "2026-12-05");
        for heading in [
            "# Model scorecard",
            "## Single games",
            "### The betting line, from the favorite's side",
            "### The line's divisor",
            "### Playoff games: rest and the rating gap",
            "## Ratings, weeks ahead",
            "## Season odds",
            "### Making the playoffs",
            "### Winning the Super Bowl",
        ] {
            assert!(text.contains(heading), "missing {heading}");
        }
        assert!(text.contains("the 2022 to 2025 seasons"));
        assert!(text.contains("Generated 2026-12-05"));
        assert!(text.contains("| 11.5 |"));
        assert!(text.ends_with("|\n"));
        assert!(!text.contains("NaN"));
    }

    #[test]
    fn the_same_input_gives_the_same_text() {
        assert_eq!(render(&card(), "x"), render(&card(), "x"));
    }

    #[test]
    fn divisors_are_scored_on_both_halves() {
        let csv = include_str!("../../core/fixtures/seasons.csv");
        let schedule = Schedule::parse(csv).unwrap_or_else(|error| panic!("{error}"));
        let sigmas = line_sigmas(&schedule, 2005, 2025);
        assert_eq!(sigmas.len(), 6);
        assert!(
            sigmas
                .iter()
                .all(|(_, early, late)| early.is_some() && late.is_some())
        );
    }
}
