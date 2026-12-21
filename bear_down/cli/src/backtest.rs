//! `bear_down backtest`: scores the model against past seasons and writes
//! `docs/model-scorecard.md` (`docs/plans/2026-12-prediction-model.md`), and
//! the same scores in the page's shape to `docs/model-scorecard.json`, which
//! `bear_down record score` puts beside the published record (BEAR-016).
//!
//! Usage: `bear_down backtest [--games <path or URL>] [--out <path>]
//! [--json <path>] [--snapshots <path>] [--simulations <n>] [--from <year>]`, run from the
//! `bear_down` folder.

use std::time::SystemTime;

use anyhow::{Context as _, bail};

use bear_down_core::backtest::{SeasonOdds, season_odds, single_games, weeks_ahead};
use bear_down_core::{EloParams, GameType, Schedule};

use crate::record::report::{self, Backtest, Goal};
use crate::scorecard::{self, Scorecard};

/// Every 2002 to 2025 game, checked in.
const DEFAULT_GAMES: &str = "core/fixtures/seasons.csv";
const DEFAULT_OUT: &str = "docs/model-scorecard.md";
/// Seasons simulated for each past week. Enough that simulation noise adds
/// under 0.0001 to a Brier score.
const DEFAULT_SIMULATIONS: u32 = 4000;
/// The first season scored; 2002 to 2004 warm the ratings up.
const DEFAULT_FROM: u16 = 2005;

/// The `backtest` command's options.
#[derive(Debug, PartialEq)]
pub struct Args {
    games: String,
    out: String,
    json: String,
    snapshots: String,
    simulations: u32,
    from: u16,
}

pub fn parse_args(args: impl IntoIterator<Item = String>) -> anyhow::Result<Args> {
    let mut parsed = Args {
        games: DEFAULT_GAMES.to_string(),
        out: DEFAULT_OUT.to_string(),
        json: crate::record::DEFAULT_BACKTEST.to_string(),
        snapshots: crate::live_scorecard::DEFAULT_SNAPSHOTS.to_string(),
        simulations: DEFAULT_SIMULATIONS,
        from: DEFAULT_FROM,
    };
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        let mut value = || args.next().with_context(|| format!("{arg} needs a value"));
        match arg.as_str() {
            "--games" => parsed.games = value()?,
            "--out" => parsed.out = value()?,
            "--json" => parsed.json = value()?,
            "--snapshots" => parsed.snapshots = value()?,
            "--simulations" => {
                let text = value()?;
                parsed.simulations = text
                    .parse()
                    .ok()
                    .filter(|count| *count > 0)
                    .with_context(|| format!("--simulations {text:?} is not a count"))?;
            }
            "--from" => {
                let text = value()?;
                parsed.from = text
                    .parse()
                    .ok()
                    .with_context(|| format!("--from {text:?} is not a year"))?;
            }
            other => bail!("unknown argument {other:?}\n{}", usage()),
        }
    }
    Ok(parsed)
}

fn usage() -> String {
    "usage: bear_down backtest [--games <path or URL>] [--out <path>] [--json <path>] [--snapshots <path>] [--simulations <n>] [--from <year>]"
        .to_string()
}

/// The latest season whose Super Bowl has been played.
fn last_finished(schedule: &Schedule) -> Option<u16> {
    schedule
        .games()
        .iter()
        .filter(|game| game.game_type == GameType::SuperBowl && game.is_played())
        .map(|game| game.season)
        .max()
}

/// Scores the model on the seasons from `from` to the last finished one.
pub fn build(schedule: &Schedule, from: u16, simulations: u32) -> anyhow::Result<Scorecard> {
    let to = last_finished(schedule).context("no finished season to score")?;
    if from > to {
        bail!("--from {from} is after the last finished season, {to}");
    }
    let params = EloParams::default();
    let threads = std::thread::available_parallelism().map_or(1, usize::from);
    Ok(Scorecard {
        from,
        to,
        simulations,
        games: single_games(schedule, params, from..=to),
        weeks_ahead: weeks_ahead(schedule, params, from..=to),
        weeks_ahead_elo: weeks_ahead(
            schedule,
            EloParams {
                market_weight: 0.0,
                ..params
            },
            from..=to,
        ),
        season_odds: season_odds(schedule, params, from..=to, simulations, threads)?,
        line_sigmas: scorecard::line_sigmas(schedule, from, to),
        playoff_tweaks: scorecard::playoff_tweaks(schedule, params, from, to),
        live: None,
    })
}

/// The scores the page shows beside the published record: the betting
/// line from the favorite's side (the source of every win chance that has
/// one) and the season odds over every week.
pub fn page_scores(card: &Scorecard) -> Backtest {
    let odds = &card.season_odds;
    let all = |by_week: &[_]| SeasonOdds::weeks(by_week, 1..=by_week.len());
    Backtest {
        from: card.from,
        to: card.to,
        games: Goal::new(&card.games.line.favorites(), 0, &report::GAME_EDGES),
        playoffs: Goal::new(&all(&odds.playoffs), 0, &report::PLAYOFF_EDGES),
        champion: Goal::new(&all(&odds.champion), 0, &report::CHAMPION_EDGES),
    }
}

pub fn run(args: &Args) -> anyhow::Result<()> {
    eprintln!("bear_down: reading {}", args.games);
    let csv = crate::read_games(&args.games)?;
    let schedule = Schedule::parse(&csv).context("games.csv")?;
    let mut card = build(&schedule, args.from, args.simulations)?;
    let snapshots = std::fs::read_to_string(&args.snapshots)
        .with_context(|| format!("couldn't read {}", args.snapshots))?;
    let snapshots = bear_down_core::backtest::parse_snapshots(&snapshots)
        .with_context(|| format!("couldn't parse {}", args.snapshots))?;
    card.live = Some(crate::live_scorecard::build(&snapshots));
    let date = crate::rfc3339(SystemTime::now());
    let text = scorecard::render(&card, date.get(..10).unwrap_or(&date));
    std::fs::write(&args.out, text).with_context(|| format!("couldn't write {}", args.out))?;
    let json = serde_json::to_string_pretty(&page_scores(&card))?;
    std::fs::write(&args.json, json + "\n")
        .with_context(|| format!("couldn't write {}", args.json))?;
    eprintln!(
        "bear_down: wrote {} and {} ({} to {}, {} simulations a week)",
        args.out, args.json, card.from, card.to, card.simulations
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Result<Args, String> {
        parse_args(list.iter().map(|arg| (*arg).to_string())).map_err(|error| error.to_string())
    }

    #[test]
    fn defaults_score_the_fixture() {
        assert_eq!(
            args(&[]),
            Ok(Args {
                games: "core/fixtures/seasons.csv".to_string(),
                out: "docs/model-scorecard.md".to_string(),
                json: "docs/model-scorecard.json".to_string(),
                snapshots: "core/fixtures/live-snapshots.csv".to_string(),
                simulations: 4000,
                from: 2005,
            })
        );
    }

    #[test]
    fn options_are_read() {
        let parsed = args(&[
            "--games",
            "g.csv",
            "--out",
            "o.md",
            "--json",
            "o.json",
            "--simulations",
            "50",
            "--from",
            "2019",
        ]);
        assert_eq!(
            parsed,
            Ok(Args {
                games: "g.csv".to_string(),
                out: "o.md".to_string(),
                json: "o.json".to_string(),
                snapshots: "core/fixtures/live-snapshots.csv".to_string(),
                simulations: 50,
                from: 2019,
            })
        );
    }

    #[test]
    fn bad_options_are_refused() {
        assert!(args(&["--simulations", "0"]).is_err());
        assert!(args(&["--simulations"]).is_err());
        assert!(args(&["--from", "soon"]).is_err());
        assert!(args(&["--week", "3"]).is_err());
    }

    #[test]
    fn scores_up_to_the_last_finished_season() {
        let csv = include_str!("../../core/fixtures/seasons.csv");
        let schedule = Schedule::parse(csv).unwrap_or_else(|error| panic!("{error}"));
        assert_eq!(last_finished(&schedule), Some(2025));
        let card = build(&schedule, 2024, 20).unwrap_or_else(|error| panic!("{error}"));
        assert_eq!((card.from, card.to), (2024, 2025));
        assert_eq!(card.season_odds.playoffs.len(), 19);
        assert!(build(&schedule, 2030, 20).is_err());
    }
}
