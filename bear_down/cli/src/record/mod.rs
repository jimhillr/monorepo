//! `bear_down record`: the published record of past predictions (BEAR-016,
//! `docs/plans/2026-12-prediction-model.md`, finding 5).
//!
//! - `bear_down record append --site <url> --dir <folder>` reads every guide
//!   the live site serves and appends one line for that build to
//!   `<folder>/<season>-week-<nn>.jsonl`. The `Bear Down record` workflow
//!   runs it after each deploy and pushes the folder to the
//!   `bear-down-record` data branch, so the record is what fans were shown.
//! - `bear_down record score --dir <folder> --out <path> [--games <path or
//!   URL>] [--backtest <path>]` scores the record against the results and
//!   writes `record.json` for the page's "How accurate is this?" section.
//!
//! Formats: `docs/rooting-json.md`, "The record".

pub mod entry;
pub mod report;

use std::path::Path;
use std::time::SystemTime;

use anyhow::{Context as _, bail};
use bear_down_core::{BEARS, Schedule, Team};

/// The `record` command's options.
#[derive(Debug, PartialEq)]
pub enum Args {
    Append {
        site: String,
        dir: String,
    },
    Score {
        dir: String,
        out: String,
        games: String,
        backtest: String,
    },
}

/// Where the backtest's scores for the page are committed.
pub const DEFAULT_BACKTEST: &str = "docs/model-scorecard.json";

fn usage() -> String {
    "usage: bear_down record append --site <url> --dir <folder>\n       \
     bear_down record score --dir <folder> --out <path> [--games <path or URL>] [--backtest <path>]"
        .to_string()
}

pub fn parse_args(args: impl IntoIterator<Item = String>) -> anyhow::Result<Args> {
    let mut args = args.into_iter();
    let command = args.next().unwrap_or_default();
    let mut site = None;
    let mut dir = None;
    let mut out = None;
    let mut games = crate::GAMES_URL.to_string();
    let mut backtest = DEFAULT_BACKTEST.to_string();
    while let Some(arg) = args.next() {
        let mut value = || args.next().with_context(|| format!("{arg} needs a value"));
        match arg.as_str() {
            "--site" => site = Some(value()?),
            "--dir" => dir = Some(value()?),
            "--out" => out = Some(value()?),
            "--games" => games = value()?,
            "--backtest" => backtest = value()?,
            other => bail!("unknown argument {other:?}\n{}", usage()),
        }
    }
    let dir = dir.with_context(usage)?;
    match command.as_str() {
        "append" => Ok(Args::Append {
            site: site.with_context(usage)?.trim_end_matches('/').to_string(),
            dir,
        }),
        "score" => Ok(Args::Score {
            dir,
            out: out.with_context(usage)?,
            games,
            backtest,
        }),
        _ => bail!("{}", usage()),
    }
}

pub fn run(args: &Args) -> anyhow::Result<()> {
    match args {
        Args::Append { site, dir } => append(site, Path::new(dir)),
        Args::Score {
            dir,
            out,
            games,
            backtest,
        } => score(Path::new(dir), out, games, backtest),
    }
}

/// The path of a team's guide on the site (decision 0011).
fn guide_path(team: Team) -> String {
    if team.abbr() == BEARS {
        "/rooting.json".to_string()
    } else {
        format!("/teams/{}.json", team.abbr())
    }
}

fn append(site: &str, dir: &Path) -> anyhow::Result<()> {
    let mut guides = Vec::with_capacity(32);
    for team in Team::all() {
        guides.push(crate::read_games(&format!("{site}{}", guide_path(team)))?);
    }
    let commit = crate::read_games(&format!("{site}/version.json"))
        .ok()
        .and_then(|text| entry::commit(&text));
    let Some(entry) = entry::from_guides(&guides, commit)? else {
        eprintln!("bear_down: the season is over; nothing to record");
        return Ok(());
    };
    let added = entry::append(dir, &entry)?;
    eprintln!(
        "bear_down: {} the {} build for {} week {}",
        if added { "recorded" } else { "already had" },
        entry.published_at,
        entry.season,
        entry.week
    );
    Ok(())
}

fn score(dir: &Path, out: &str, games: &str, backtest: &str) -> anyhow::Result<()> {
    let entries = entry::read_all(dir)?;
    let schedule = Schedule::parse(&crate::read_games(games)?).context("games.csv")?;
    let backtest = std::fs::read_to_string(backtest)
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok());
    if backtest.is_none() {
        eprintln!("bear_down: no backtest scores at {backtest:?}; the page shows the record alone");
    }
    let report = report::score(
        &entries,
        &schedule,
        backtest,
        crate::rfc3339(SystemTime::now()),
    );
    std::fs::write(out, serde_json::to_string(&report)?)
        .with_context(|| format!("couldn't write {out}"))?;
    eprintln!(
        "bear_down: wrote {out} ({} builds, {} games scored)",
        report.builds, report.games.scored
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
    fn options_are_read() {
        assert_eq!(
            args(&["append", "--site", "https://x.test/", "--dir", "r"]),
            Ok(Args::Append {
                site: "https://x.test".into(),
                dir: "r".into()
            })
        );
        assert_eq!(
            args(&["score", "--dir", "r", "--out", "o.json", "--games", "g.csv"]),
            Ok(Args::Score {
                dir: "r".into(),
                out: "o.json".into(),
                games: "g.csv".into(),
                backtest: DEFAULT_BACKTEST.into(),
            })
        );
        assert!(args(&["append", "--dir", "r"]).is_err());
        assert!(args(&["score", "--dir", "r"]).is_err());
        assert!(args(&["rewrite", "--dir", "r"]).is_err());
        assert!(args(&["score", "--dir", "r", "--out", "o", "--week", "3"]).is_err());
    }

    #[test]
    fn every_team_has_its_guide_path() {
        assert_eq!(guide_path(Team::BEARS), "/rooting.json");
        let paths: std::collections::HashSet<String> = Team::all().map(guide_path).collect();
        assert_eq!(paths.len(), 32);
    }

    #[test]
    fn the_committed_backtest_scores_parse() {
        let text = include_str!("../../../docs/model-scorecard.json");
        let backtest: report::Backtest =
            serde_json::from_str(text).unwrap_or_else(|error| panic!("{error}"));
        assert!(backtest.games.scored > 5000);
        assert!(backtest.playoffs.scored > 10_000);
        assert!(!backtest.playoffs.bins.is_empty());
    }
}
