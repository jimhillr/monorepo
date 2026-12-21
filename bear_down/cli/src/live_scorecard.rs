//! The "In-game win chances" section of `docs/model-scorecard.md`: the
//! in-game win chance (`bear_down_core::live_chance`) on every past game's
//! score at points on the clock (`core/fixtures/live-snapshots.csv`).

use std::fmt::Write as _;
use std::ops::RangeInclusive;

use bear_down_core::backtest::{Forecasts, LiveGames, Snapshot, live_games, live_log_loss};
use bear_down_core::live_chance::LiveParams;

/// The snapshots `bear_down backtest` reads by default.
pub const DEFAULT_SNAPSHOTS: &str = "core/fixtures/live-snapshots.csv";

/// The seasons the parameters were picked on, and the ones that check them.
const EARLIER: RangeInclusive<u16> = 2011..=2018;
const LATER: RangeInclusive<u16> = 2019..=2025;

/// Time left in regulation, in seconds, for the by-quarter rows.
const PARTS: [(&str, u32, u32); 5] = [
    ("First quarter", 2700, 3600),
    ("Second quarter", 1800, 2699),
    ("Third quarter", 900, 1799),
    ("Fourth quarter, before the last 5 minutes", 301, 899),
    ("Last 5 minutes", 0, 300),
];

const EDGES: [f64; 11] = [0.0, 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9, 1.0];

/// Everything the section shows.
pub struct LiveCard {
    /// The model, the line alone and nflverse on the later seasons.
    pub later: LiveGames,
    /// The model on the later seasons, by part of the game.
    pub parts: Vec<(&'static str, LiveGames)>,
    /// Log loss on the earlier and later seasons for the fitted parameters
    /// and their neighbors, fitted first.
    pub neighbors: Vec<(LiveParams, f64, f64)>,
}

/// Scores the default parameters and their neighbors on `snapshots`.
pub fn build(snapshots: &[Snapshot]) -> LiveCard {
    let fitted = LiveParams::default();
    let all = 0..=u32::MAX;
    let neighbors = [
        fitted,
        LiveParams {
            sigma: fitted.sigma - 1.0,
            ..fitted
        },
        LiveParams {
            sigma: fitted.sigma + 1.0,
            ..fitted
        },
        LiveParams {
            ball_points: 0.0,
            ..fitted
        },
        LiveParams {
            ball_points: fitted.ball_points + 1.0,
            ..fitted
        },
        LiveParams {
            late_seconds: 0.0,
            ..fitted
        },
        LiveParams {
            late_seconds: fitted.late_seconds * 2.0,
            ..fitted
        },
    ]
    .into_iter()
    .map(|params| {
        (
            params,
            live_log_loss(snapshots, params, &EARLIER),
            live_log_loss(snapshots, params, &LATER),
        )
    })
    .collect();
    LiveCard {
        later: live_games(snapshots, fitted, &LATER, &all),
        parts: PARTS
            .iter()
            .map(|&(name, low, high)| (name, live_games(snapshots, fitted, &LATER, &(low..=high))))
            .collect(),
        neighbors,
    }
}

/// One `| name | count | Brier | log loss | slope |` row.
fn row(out: &mut String, name: &str, forecasts: &Forecasts) {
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

fn percent(share: f64) -> String {
    format!("{:.1}%", share * 100.0)
}

/// Appends the section.
pub fn render(out: &mut String, card: &LiveCard) {
    let fitted = LiveParams::default();
    let _ = writeln!(
        out,
        "## In-game win chances\n\n\
         The home team's chance of winning a game in progress, from the score, the time left, \
         who has the ball and the pregame line (`bear_down_core::live_chance`). It is scored on \
         every game's score at nine points on the clock, from 50 minutes left to the last \
         minute, from nflverse play-by-play (`core/fixtures/live-snapshots.csv`, written by \
         `bear_down live-snapshots`). The spread is {} points over a whole game, the ball is \
         worth {} points and the clock counts {} seconds longer than it is, picked on the {} \
         to {} seasons; these rows are {} to {}, which the picking never saw.\n",
        fitted.sigma,
        fitted.ball_points,
        fitted.late_seconds,
        EARLIER.start(),
        EARLIER.end(),
        LATER.start(),
        LATER.end(),
    );
    out.push_str("| Source | Snapshots | Brier score | Log loss | Slope |\n");
    out.push_str("| --- | --- | --- | --- | --- |\n");
    row(out, "This model", &card.later.model);
    row(out, "The pregame line alone", &card.later.line_only);
    row(out, "nflverse's own estimate", &card.later.nflverse);
    out.push_str(
        "\nnflverse's estimate also knows the down, the distance, the field position and the \
         timeouts, which the live scores we show don't carry; it is here as the bar to aim at.\n\n",
    );
    out.push_str("### By part of the game\n\n");
    out.push_str("| Time left | Snapshots | Brier score | Log loss | Slope |\n");
    out.push_str("| --- | --- | --- | --- | --- |\n");
    for (name, games) in &card.parts {
        row(out, name, &games.model);
    }
    out.push_str("\n### What it said against what happened\n\n");
    out.push_str("| We said the home team wins | Snapshots | Average said | Home team won |\n");
    out.push_str("| --- | --- | --- | --- |\n");
    for bin in card.later.model.bins(&EDGES) {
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
    out.push_str("\n### The fitted numbers and their neighbors\n\n");
    out.push_str("A change has to win on both halves of the seasons.\n\n");
    out.push_str("| Spread | Ball | Extra seconds | Log loss, earlier | Log loss, later |\n");
    out.push_str("| --- | --- | --- | --- | --- |\n");
    for (params, earlier, later) in &card.neighbors {
        let _ = writeln!(
            out,
            "| {} | {} | {} | {earlier:.4} | {later:.4} |",
            params.sigma, params.ball_points, params.late_seconds
        );
    }
    out.push('\n');
}

#[cfg(test)]
mod tests {
    use super::*;
    use bear_down_core::backtest::parse_snapshots;

    fn card() -> LiveCard {
        let text = include_str!("../../core/fixtures/live-snapshots.csv");
        build(&parse_snapshots(text).unwrap_or_else(|error| panic!("{error}")))
    }

    #[test]
    fn the_fitted_numbers_beat_their_neighbors_on_both_halves() {
        let card = card();
        let (_, earlier, later) = card.neighbors[0];
        for (params, other_earlier, other_later) in &card.neighbors[1..] {
            assert!(
                earlier < *other_earlier || later < *other_later,
                "{params:?} wins on both halves"
            );
        }
    }

    #[test]
    fn has_every_table() {
        let mut out = String::new();
        render(&mut out, &card());
        for heading in [
            "## In-game win chances",
            "### By part of the game",
            "### What it said against what happened",
            "### The fitted numbers and their neighbors",
            "| This model |",
            "| Last 5 minutes |",
        ] {
            assert!(out.contains(heading), "{heading} missing");
        }
    }
}
