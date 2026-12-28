//! `bear_down ahead --dir <dir>`: every team's guide for each week of the
//! season still to come, for the app's week picker (BEAR-025). Each is the
//! guide for that week as things stand now: the results so far count, and
//! the games before it that aren't played yet, this week's included, are
//! simulated like the rest. What the rules say of each game is worked out
//! the same way, over every way those games can end.
//!
//! The files go to `<dir>/<season>-week-<nn>.json` for the Bears and
//! `<dir>/teams/<team>/<season>-week-<nn>.json` for every other team, as the
//! archive's do ([`crate::archive`]), with an `index.json` that lists the
//! weeks. They are apart from the archive because a past week never changes,
//! and these change with every final. The format is in
//! `docs/rooting-json.md`.

use std::path::Path;
use std::time::{Instant, SystemTime};

use anyhow::{Context, bail};
use bear_down_core::{Schedule, Season, Team};

use crate::archive::{self, Week};

/// The `ahead` subcommand's options.
#[derive(Debug, PartialEq)]
pub struct Args {
    /// A local path or an http(s) URL for `games.csv`.
    games: String,
    /// Where to write the guides and their index.
    dir: String,
    /// How many seasons to simulate; `None` uses the weekly default.
    simulations: Option<u32>,
}

const USAGE: &str =
    "usage: bear_down ahead --dir <dir> [--games <path or URL>] [--simulations <n>]";

pub fn parse_args(args: impl IntoIterator<Item = String>) -> anyhow::Result<Args> {
    let mut args = args.into_iter();
    let (mut games, mut dir, mut simulations) = (crate::GAMES_URL.to_string(), None, None);
    while let Some(arg) = args.next() {
        let mut value = || args.next().with_context(|| format!("{arg} needs a value"));
        match arg.as_str() {
            "--games" => games = value()?,
            "--dir" => dir = Some(value()?),
            "--simulations" => {
                let text = value()?;
                simulations = Some(
                    text.parse()
                        .ok()
                        .filter(|count| *count >= 1)
                        .with_context(|| format!("--simulations {text:?} is not a count"))?,
                );
            }
            other => bail!("unknown argument {other:?}\n{USAGE}"),
        }
    }
    Ok(Args {
        games,
        dir: dir.with_context(|| format!("bear_down ahead needs --dir\n{USAGE}"))?,
        simulations,
    })
}

pub fn run(args: &Args) -> anyhow::Result<()> {
    let schedule = crate::schedule::parse(&crate::read_games(&args.games)?)?;
    let mut teams = vec![Team::BEARS];
    teams.extend(Team::all().filter(|&team| team != Team::BEARS));
    let started = Instant::now();
    let weeks = write(Path::new(&args.dir), &schedule, args.simulations, &teams)?;
    eprintln!(
        "bear_down: {} weeks to come for {} teams to {}, in {:.1} s",
        weeks.len(),
        teams.len(),
        args.dir,
        started.elapsed().as_secs_f64()
    );
    Ok(())
}

/// The regular-season weeks after the one being played, in order. None in
/// the playoffs: who plays next isn't known.
pub fn weeks(season: &Season<'_>) -> Vec<Week> {
    let Some(current) = season.current_week() else {
        return Vec::new();
    };
    season
        .weeks()
        .filter(|week| {
            week.number > current.number
                && week.games().iter().all(|game| !game.game_type.is_playoff())
        })
        .map(|week| Week {
            season: season.year,
            week: week.number,
        })
        .collect()
}

/// Writes every week to come for `teams` into `dir`, the first team's in
/// `dir` itself, with the index. Files from an earlier build are replaced,
/// and a week that isn't to come any more leaves the index.
fn write(
    dir: &Path,
    schedule: &Schedule,
    simulations: Option<u32>,
    teams: &[Team],
) -> anyhow::Result<Vec<Week>> {
    let first = *teams.first().context("the weeks to come need a team")?;
    let season = schedule.latest_season().context("games.csv has no games")?;
    let generated_at = crate::rfc3339(SystemTime::now());
    let weeks = weeks(&season);
    std::fs::create_dir_all(dir).with_context(|| format!("couldn't create {}", dir.display()))?;
    for &week in &weeks {
        let guides =
            crate::guides::build_ahead(schedule, week.week, simulations, &generated_at, teams)
                .with_context(|| format!("week {}", week.week))?;
        // Each game is simulated on every core; the rules are worked out for
        // a team at a time.
        let guides: Vec<_> = teams.iter().copied().zip(guides).collect();
        archive::on_every_core(guides, |(team, mut guide)| {
            crate::week_ahead::fill(&mut guide, &season)?;
            guide.clinch = crate::clinch::section_ahead(&season, team, week.week);
            let path = dir.join(week.path(team, first));
            if let Some(folder) = path.parent() {
                std::fs::create_dir_all(folder)
                    .with_context(|| format!("couldn't create {}", folder.display()))?;
            }
            std::fs::write(&path, crate::to_json(&guide)?)
                .with_context(|| format!("couldn't write {}", path.display()))
        })?;
    }
    archive::write_index(dir, &weeks)?;
    Ok(weeks)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The 2026 season with its first 15 weeks played.
    const WEEK_15: &str = include_str!("../../core/fixtures/season-2026-week-15.csv");

    fn parse(args: &[&str]) -> anyhow::Result<Args> {
        parse_args(args.iter().map(ToString::to_string))
    }

    #[test]
    fn arguments() -> anyhow::Result<()> {
        assert_eq!(
            parse(&["--dir", "ahead", "--games", "g.csv", "--simulations", "50"])?,
            Args {
                games: "g.csv".to_string(),
                dir: "ahead".to_string(),
                simulations: Some(50),
            }
        );
        assert_eq!(parse(&["--dir", "ahead"])?.games, crate::GAMES_URL);
        for bad in [
            &["--games", "g.csv"][..],
            &["--dir"],
            &["--dir", "ahead", "--simulations", "0"],
            &["--dir", "ahead", "--week", "17"],
        ] {
            assert!(parse(bad).is_err(), "{bad:?}");
        }
        Ok(())
    }

    #[test]
    fn writes_each_week_to_come_with_this_weeks_games_left_open() -> anyhow::Result<()> {
        let schedule = Schedule::parse(WEEK_15)?;
        let chiefs = Team::from_abbr("KC").context("KC is a team")?;
        let dir = std::env::temp_dir().join(format!("bear_down_ahead_{}", std::process::id()));
        let written = write(&dir, &schedule, Some(200), &[Team::BEARS, chiefs])?;
        // Week 16 is being played, so it is the live guide's.
        let numbers: Vec<u8> = written.iter().map(|week| week.week).collect();
        assert_eq!(numbers, [17, 18]);
        let read = |name: &str| -> anyhow::Result<serde_json::Value> {
            Ok(serde_json::from_str(&std::fs::read_to_string(
                dir.join(name),
            )?)?)
        };
        assert_eq!(
            read("index.json")?["weeks"][1],
            serde_json::json!({"season": 2026, "week": 18})
        );
        for (name, team) in [
            ("2026-week-17.json", "CHI"),
            ("teams/KC/2026-week-17.json", "KC"),
        ] {
            let guide = read(name)?;
            assert_eq!(guide["team"], team);
            assert_eq!(guide["week"], 17);
            let games = guide["games"].as_array().context("games")?;
            assert_eq!(games.len(), 16);
            for game in games {
                let id = game["id"].as_str().unwrap_or_default();
                assert!(id.starts_with("2026_17_"), "{id}");
            }
            assert_eq!(guide.get("played"), None);
        }
        std::fs::remove_dir_all(dir)?;
        Ok(())
    }

    #[test]
    fn no_week_is_to_come_from_the_last_one_on() -> anyhow::Result<()> {
        let schedule = Schedule::parse(include_str!("../../core/fixtures/seasons.csv"))?;
        let last = schedule.as_of(2024, 18)?;
        assert_eq!(weeks(&last.latest_season().context("a season")?), []);
        Ok(())
    }
}
