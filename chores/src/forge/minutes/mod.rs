//! `chores forge minutes`: CI minutes and job durations on each forge, from
//! the forges' own APIs, so we can see where CI time goes, catch a job that
//! got slower, and know whether a forge's free minutes will last the month.
//! The budgets live in `forge/ci-budgets.toml`; the analysis behind them is
//! `forge/docs/research/2026-12-ci-minutes.md`.

mod fetch;
#[cfg(test)]
mod fetch_tests;
mod month;
#[cfg(test)]
mod month_tests;
mod stats;
#[cfg(test)]
mod tests;
mod time;
mod trend;
#[cfg(test)]
mod trend_tests;

use std::io::Write as _;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use clap::Args as ClapArgs;
use serde::{Deserialize, Serialize};

use super::client::{Repo, token_for};
use super::http::{Curl, Transport};
use stats::{Budgets, Level, Summary};

/// One finished CI job, as both forges report it.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct JobRun {
    /// `github` or `gitlab`.
    pub forge: String,
    /// The workflow (GitHub) or pipeline name or source (GitLab).
    pub workflow: String,
    pub job: String,
    pub run_id: u64,
    pub attempt: u64,
    /// What started it: `pull_request`, `push`, `schedule`, ...
    pub event: String,
    pub branch: String,
    pub conclusion: String,
    pub started: String,
    pub seconds: u64,
    pub queued_seconds: u64,
    pub runner: String,
    /// Minutes the forge counts against its allowance: GitHub rounds each
    /// job up to the minute and multiplies by the OS factor; GitLab
    /// multiplies the duration by the runner's cost factor. Own runners: 0.
    pub billed_minutes: f64,
}

#[derive(ClapArgs)]
pub struct Args {
    /// The forges to read: `github`, `gitlab` or `<host>/<owner>/<name>`.
    /// Repeat for several. Defaults to both.
    #[arg(long)]
    repo: Vec<String>,
    /// How many whole days (UTC) to read, ending yesterday; today is left
    /// out so the monthly projection uses whole days only.
    #[arg(long, default_value_t = 7)]
    days: i64,
    /// GitLab's minutes this month so far instead, today included: used and
    /// left against its budget in `forge/ci-budgets.toml`, and whether one
    /// more MR fits. Exits 1 when none does.
    #[arg(long, conflicts_with_all = ["repo", "days", "from", "out", "check"])]
    month: bool,
    /// How minutes move from day to day instead, from a folder of daily job
    /// files (`--out`): per day, per pull request and per landing, and the
    /// jobs that use the most. Asks no forge.
    #[arg(long, value_name = "DIR", conflicts_with_all = ["repo", "days", "month", "from", "out", "check"])]
    trend: Option<PathBuf>,
    /// Read jobs from this JSON Lines file (from an earlier --out) instead
    /// of the forges.
    #[arg(long, conflicts_with = "repo")]
    from: Option<PathBuf>,
    /// Write every job as JSON Lines here.
    #[arg(long)]
    out: Option<PathBuf>,
    /// Rows in the workflow and job tables.
    #[arg(long, default_value_t = 20)]
    top: usize,
    /// Parallel API readers.
    #[arg(long, default_value_t = 8)]
    threads: usize,
    /// Check `forge/ci-budgets.toml`; exit 1 when a budget is over.
    #[arg(long)]
    check: bool,
    /// Print the summary as JSON instead of Markdown.
    #[arg(long)]
    json: bool,
}

pub fn run(root: &Path, args: &Args) -> Result<bool> {
    run_with(root, args, &Curl, &token_for)
}

pub fn run_with(
    root: &Path,
    args: &Args,
    transport: &(dyn Transport + Sync),
    token: &dyn Fn(&str) -> Result<String>,
) -> Result<bool> {
    if args.days < 1 {
        bail!("--days must be at least 1");
    }
    if let Some(dir) = &args.trend {
        let trends = trend::trends(&trend::read_dir(dir)?);
        if args.json {
            println!("{}", serde_json::to_string_pretty(&trends)?);
        } else {
            print!("{}", trend::render(&trends, args.top));
        }
        return Ok(true);
    }
    let today = time::today();
    if args.month {
        return this_month(root, args, today, transport, token);
    }
    let from = today - args.days;
    let jobs = if let Some(path) = &args.from {
        read_jsonl(path)?
    } else {
        let specs = if args.repo.is_empty() {
            vec!["github".to_string(), "gitlab".to_string()]
        } else {
            args.repo.clone()
        };
        let mut all = Vec::new();
        for spec in specs {
            let repo = Repo::parse(&spec)?;
            let reader = fetch::Reader {
                token: token(&repo.host)?,
                repo,
                transport,
            };
            all.extend(reader.jobs(from, today, args.threads)?);
        }
        all
    };
    if let Some(out) = &args.out {
        write_jsonl(out, &jobs)?;
    }
    let mut forges: Vec<String> = jobs.iter().map(|j| j.forge.clone()).collect();
    forges.sort();
    forges.dedup();
    let summaries: Vec<Summary> = forges
        .iter()
        .map(|f| stats::summarize(f, args.days, &jobs))
        .collect();
    let checks = if args.check {
        stats::check(&load_budgets(root)?, &summaries)
    } else {
        Vec::new()
    };
    if args.json {
        println!("{}", serde_json::to_string_pretty(&summaries)?);
    } else {
        print!("{}", stats::render(&summaries, &checks, args.top));
    }
    let actions = std::env::var_os("GITHUB_ACTIONS").is_some();
    for line in annotations(&checks, actions) {
        eprintln!("{line}");
    }
    Ok(checks.iter().all(|(l, _)| *l != Level::Over))
}

/// `--month`: GitLab's minutes since the 1st. False when they are at the
/// budget.
fn this_month(
    root: &Path,
    args: &Args,
    today: i64,
    transport: &(dyn Transport + Sync),
    token: &dyn Fn(&str) -> Result<String>,
) -> Result<bool> {
    let budgets = load_budgets(root)?;
    let repo = Repo::parse("gitlab")?;
    let reader = fetch::Reader {
        token: token(&repo.host)?,
        repo,
        transport,
    };
    let jobs = reader.gitlab_jobs_since(month::bounds(today).0)?;
    let month = month::month(today, &jobs, &budgets)?;
    if args.json {
        println!("{}", serde_json::to_string_pretty(&month)?);
    } else {
        print!("{}", month.line());
    }
    Ok(month.one_more_fits)
}

/// The WARN and OVER budget lines for stderr, so a failed check says why in
/// the log and not only in the summary that stdout fills. In GitHub Actions
/// they are `::error::` and `::warning::` annotations.
fn annotations(checks: &[(Level, String)], actions: bool) -> Vec<String> {
    checks
        .iter()
        .filter_map(|(level, line)| {
            let (gh, plain) = match level {
                Level::Ok => return None,
                Level::Warn => ("::warning::", "WARN: "),
                Level::Over => ("::error::", "OVER: "),
            };
            let tail = if *level == Level::Over {
                format!(" (budgets in {BUDGETS})")
            } else {
                String::new()
            };
            Some(format!("{}{line}{tail}", if actions { gh } else { plain }))
        })
        .collect()
}

pub const BUDGETS: &str = "forge/ci-budgets.toml";

fn load_budgets(root: &Path) -> Result<Budgets> {
    let path = root.join(BUDGETS);
    let text =
        std::fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?;
    toml::from_str(&text).with_context(|| format!("parsing {}", path.display()))
}

fn read_jsonl(path: &Path) -> Result<Vec<JobRun>> {
    let text =
        std::fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
    text.lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str(l).context("a line that isn't a job"))
        .collect()
}

fn write_jsonl(path: &Path, jobs: &[JobRun]) -> Result<()> {
    let mut f = std::io::BufWriter::new(
        std::fs::File::create(path).with_context(|| format!("writing {}", path.display()))?,
    );
    for j in jobs {
        serde_json::to_writer(&mut f, j)?;
        f.write_all(b"\n")?;
    }
    Ok(())
}

/// A count (seconds, days, minutes) as a float; ours stay far below 2^52.
#[expect(clippy::cast_precision_loss, reason = "CI counts stay far below 2^52")]
pub(super) fn float(n: u64) -> f64 {
    n as f64
}

/// A non-negative float rounded to a whole count, clamped to `u32` range.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "clamped to 0..=u32::MAX before the cast"
)]
pub(super) fn whole(x: f64) -> u64 {
    x.round().clamp(0.0, f64::from(u32::MAX)) as u64
}
