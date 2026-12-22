//! `bear_down record score`: scores the published record of past
//! predictions (BEAR-016, `docs/plans/2026-12-prediction-model.md`, finding
//! 5) against the results and writes `record.json` for the page's "How
//! accurate is this?" section.
//!
//! Usage: `bear_down record score --entries <path or URL> --out <path>
//! [--games <path or URL>] [--backtest <path>] [--live <path or URL>]
//! [--published <path>]`.
//! With `--live`, the guide the site shows before this deploy, it checks
//! the recorder kept that build (`health` in `record.json`).
//! `--published` also writes `archive/published.json`, what the site
//! published for each recorded week, for the archive's "We said then"
//! ([`published`]). It logs, per build, what
//! moved its odds from the build before: a model change, a simulator
//! change, a different simulation count or the schedule (decision 0019
//! point 3). The live Worker keeps the record in Bear Down's own D1
//! database (decision 0016); the deploy reads it with `wrangler d1 execute
//! --json`, and `--entries` takes that answer or plain JSON Lines. When
//! the record can't be read, `record.json` says so instead of showing an
//! empty record, and the build goes on, so a database outage never holds
//! back the guide.
//!
//! Formats: `docs/rooting-json.md`, "The record".

pub mod health;
pub mod published;
pub mod report;

use std::time::SystemTime;

use anyhow::{Context as _, bail};
use bear_down_core::Schedule;
use bear_down_core::record::{Entry, parse_lines};

/// The `record score` command's options.
#[derive(Debug, PartialEq)]
pub struct Args {
    entries: String,
    out: String,
    games: String,
    backtest: String,
    published: Option<String>,
    /// The `rooting.json` the site shows before this deploy, path or URL,
    /// for the health check; `None` skips it.
    live: Option<String>,
}

/// Where the backtest's scores for the page are committed.
pub const DEFAULT_BACKTEST: &str = "docs/model-scorecard.json";

fn usage() -> String {
    "usage: bear_down record score --entries <path or URL> --out <path> [--games <path or URL>] [--backtest <path>] [--live <rooting.json path or URL>] [--published <path>]"
        .to_string()
}

pub fn parse_args(args: impl IntoIterator<Item = String>) -> anyhow::Result<Args> {
    let mut args = args.into_iter();
    if args.next().as_deref() != Some("score") {
        bail!("{}", usage());
    }
    let mut entries = None;
    let mut out = None;
    let mut games = crate::GAMES_URL.to_string();
    let mut backtest = DEFAULT_BACKTEST.to_string();
    let mut published = None;
    let mut live = None;
    while let Some(arg) = args.next() {
        let mut value = || args.next().with_context(|| format!("{arg} needs a value"));
        match arg.as_str() {
            "--entries" => entries = Some(value()?),
            "--out" => out = Some(value()?),
            "--games" => games = value()?,
            "--backtest" => backtest = value()?,
            "--published" => published = Some(value()?),
            "--live" => live = Some(value()?),
            other => bail!("unknown argument {other:?}\n{}", usage()),
        }
    }
    Ok(Args {
        entries: entries.with_context(usage)?,
        out: out.with_context(usage)?,
        games,
        backtest,
        published,
        live,
    })
}

/// The record's entries, or why they couldn't be read.
fn read_entries(source: &str) -> Result<Vec<Entry>, String> {
    let text = crate::read_games(source).map_err(|error| format!("{error:#}"))?;
    parse_lines(&from_d1(&text)?)
}

/// The entries as JSON Lines: `text` as is, or, when it is what `wrangler
/// d1 execute --json` printed for `SELECT entry FROM bear_down_record`,
/// each row's `entry` on its own line.
fn from_d1(text: &str) -> Result<String, String> {
    #[derive(serde::Deserialize)]
    struct Statement {
        results: Vec<Row>,
    }
    #[derive(serde::Deserialize)]
    struct Row {
        entry: String,
    }
    if !text.trim_start().starts_with('[') {
        return Ok(text.to_string());
    }
    let statements: Vec<Statement> = serde_json::from_str(text)
        .map_err(|error| format!("the database's answer isn't rows of entries: {error}"))?;
    Ok(statements
        .iter()
        .flat_map(|statement| &statement.results)
        .map(|row| format!("{}\n", row.entry.trim()))
        .collect())
}

pub fn run(args: &Args) -> anyhow::Result<()> {
    let schedule = Schedule::parse(&crate::read_games(&args.games)?).context("games.csv")?;
    let backtest = std::fs::read_to_string(&args.backtest)
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok());
    if backtest.is_none() {
        eprintln!(
            "bear_down: no backtest scores at {}; the page shows the record alone",
            args.backtest
        );
    }
    let generated_at = crate::rfc3339(SystemTime::now());
    let entries = read_entries(&args.entries);
    if let Some(path) = &args.published {
        // Without a record every week keeps the archive's own note.
        let weeks = entries
            .as_deref()
            .map(published::weeks)
            .unwrap_or(published::Published { weeks: Vec::new() });
        std::fs::write(path, serde_json::to_string(&weeks)?)
            .with_context(|| format!("couldn't write {path}"))?;
        eprintln!("bear_down: wrote {path} ({} weeks)", weeks.weeks.len());
    }
    let mut report = match &entries {
        Ok(entries) => report::score(entries, &schedule, backtest, generated_at.clone()),
        Err(error) => {
            eprintln!(
                "bear_down: the record couldn't be read from {}: {error}",
                args.entries
            );
            report::unavailable(backtest, generated_at.clone())
        }
    };
    let live = args.live.as_deref().and_then(|source| {
        crate::read_games(source)
            .map_err(|error| {
                eprintln!("bear_down: the live guide couldn't be read from {source}: {error:#}")
            })
            .ok()
    });
    report.health = health::health(entries.as_deref().ok(), live.as_deref(), &generated_at);
    if !report.health.ok {
        eprintln!(
            "::warning title=Bear Down record::the record is {:?}: the live build {} isn't kept (newest kept: {})",
            report.health.recording,
            report.health.live.as_deref().unwrap_or("unknown"),
            report.latest.as_deref().unwrap_or("none"),
        );
    }
    for build in &report.moves {
        eprintln!(
            "bear_down: build {} moved by {}",
            build.published_at,
            build.moved_by.describe()
        );
    }
    std::fs::write(&args.out, serde_json::to_string(&report)?)
        .with_context(|| format!("couldn't write {}", args.out))?;
    eprintln!(
        "bear_down: wrote {} ({} builds, {} games scored)",
        args.out, report.builds, report.games.scored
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
            args(&[
                "score",
                "--entries",
                "e.jsonl",
                "--out",
                "o.json",
                "--games",
                "g.csv"
            ]),
            Ok(Args {
                entries: "e.jsonl".into(),
                out: "o.json".into(),
                games: "g.csv".into(),
                backtest: DEFAULT_BACKTEST.into(),
                published: None,
                live: None,
            })
        );
        assert_eq!(
            args(&[
                "score",
                "--entries",
                "e",
                "--out",
                "o",
                "--published",
                "p.json"
            ])
            .map(|a| a.published),
            Ok(Some("p.json".into()))
        );
        assert_eq!(
            args(&[
                "score",
                "--entries",
                "e",
                "--out",
                "o",
                "--live",
                "https://x/rooting.json"
            ])
            .map(|args| args.live),
            Ok(Some("https://x/rooting.json".to_string()))
        );
        assert!(args(&["score", "--out", "o"]).is_err());
        assert!(args(&["score", "--entries", "e"]).is_err());
        assert!(args(&["append", "--entries", "e", "--out", "o"]).is_err());
        assert!(args(&["score", "--entries", "e", "--out", "o", "--week", "3"]).is_err());
    }

    #[test]
    fn the_database_answer_becomes_json_lines() {
        let d1 = r#"[{"results":[{"entry":"{\"a\":1}"},{"entry":"{\"a\":2}"}],"success":true,"meta":{}}]"#;
        assert_eq!(from_d1(d1), Ok("{\"a\":1}\n{\"a\":2}\n".to_string()));
        assert_eq!(from_d1("{\"a\":1}\n"), Ok("{\"a\":1}\n".to_string()));
        assert_eq!(from_d1("[]"), Ok(String::new()));
        assert!(from_d1("[{\"results\":1}]").is_err());
    }

    #[test]
    fn a_record_that_cant_be_read_is_reported_not_empty() {
        let dir = std::env::temp_dir().join(format!("bear_down_record_{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let out = dir.join("record.json");
        let run_with = |entries: &str| {
            run(&Args {
                entries: entries.to_string(),
                out: out.display().to_string(),
                games: "../core/fixtures/seasons.csv".to_string(),
                backtest: "../docs/model-scorecard.json".to_string(),
                published: Some(dir.join("published.json").display().to_string()),
                live: None,
            })
        };
        let missing = dir.join("missing.jsonl").display().to_string();
        assert!(
            run_with(&missing).is_ok(),
            "a missing record never stops the build"
        );
        let written = std::fs::read_to_string(&out).unwrap_or_default();
        let report: report::Report =
            serde_json::from_str(&written).unwrap_or_else(|error| panic!("{error}"));
        assert!(report.error.is_some());
        assert_eq!(report.started, None);
        let published = std::fs::read_to_string(dir.join("published.json")).unwrap_or_default();
        assert_eq!(
            published, r#"{"weeks":[]}"#,
            "every week keeps today's note"
        );
        assert_eq!(
            (report.health.ok, report.health.recording),
            (false, health::Recording::Unread)
        );
        let _ = std::fs::remove_dir_all(&dir);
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
