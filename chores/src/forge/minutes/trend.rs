//! `chores forge minutes --trend <folder>`: how CI minutes move from day to
//! day (Jim, 2026-12-29: "We should track how the minutes are trending not
//! total them for a month"). It reads the daily job files the CI minutes job
//! keeps (`--out`), so it asks no forge for anything.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use serde::Serialize;

use super::stats::{Group, summarize};
use super::time::{civil, epoch};
use super::{JobRun, float};

const PR_CI: &str = "Pull Request CI";
const PUSH_MAIN: &str = "Push Main CI/CD";
/// The newest days the slowest jobs are taken from.
const RECENT_DAYS: usize = 7;

/// One UTC day of one forge.
#[derive(Debug, Default, Clone, Serialize, PartialEq)]
pub struct Day {
    pub day: String,
    pub billed_minutes: f64,
    /// Pull requests (branches) that ran Pull Request CI.
    pub pull_requests: usize,
    pub pr_minutes_each: Option<f64>,
    /// Push Main runs, one for each landing or batch of landings.
    pub landings: usize,
    pub landing_minutes_each: Option<f64>,
}

#[derive(Debug, Serialize)]
pub struct Trend {
    pub forge: String,
    pub days: Vec<Day>,
    /// Billed minutes a job uses over the newest days, biggest first.
    pub slowest: Vec<Group>,
}

/// Every `*.jsonl` file in `dir`, each job once: a day checked twice has two
/// files with the same jobs.
pub fn read_dir(dir: &Path) -> Result<Vec<JobRun>> {
    let mut files: Vec<PathBuf> = std::fs::read_dir(dir)
        .with_context(|| format!("reading {}", dir.display()))?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x == "jsonl"))
        .collect();
    files.sort();
    if files.is_empty() {
        bail!("no .jsonl job files in {}", dir.display());
    }
    let mut seen = BTreeSet::new();
    let mut jobs = Vec::new();
    for file in files {
        for j in super::read_jsonl(&file)? {
            let key = (j.forge.clone(), j.run_id, j.attempt, j.job.clone());
            if seen.insert((key, j.started.clone())) {
                jobs.push(j);
            }
        }
    }
    Ok(jobs)
}

/// One trend for each forge in `jobs`.
pub fn trends(jobs: &[JobRun]) -> Vec<Trend> {
    let mut forges: BTreeMap<&str, BTreeMap<i64, Vec<&JobRun>>> = BTreeMap::new();
    for j in jobs {
        if let Some(at) = epoch(&j.started) {
            let days = forges.entry(&j.forge).or_default();
            days.entry(at.div_euclid(86_400)).or_default().push(j);
        }
    }
    forges
        .into_iter()
        .map(|(forge, days)| {
            let recent: Vec<JobRun> = days
                .values()
                .rev()
                .take(RECENT_DAYS)
                .flatten()
                .map(|j| (*j).clone())
                .collect();
            Trend {
                forge: forge.to_string(),
                days: days.iter().map(|(d, js)| day(*d, js)).collect(),
                slowest: summarize(forge, 1, &recent).by_job,
            }
        })
        .collect()
}

fn day(at: i64, jobs: &[&JobRun]) -> Day {
    let of = |workflow: &str| -> Vec<&&JobRun> {
        jobs.iter().filter(|j| j.workflow == workflow).collect()
    };
    let pr = of(PR_CI);
    let main = of(PUSH_MAIN);
    let pull_requests = pr.iter().map(|j| &j.branch).collect::<BTreeSet<_>>().len();
    let landings = main.iter().map(|j| j.run_id).collect::<BTreeSet<_>>().len();
    Day {
        day: civil(at),
        billed_minutes: jobs.iter().map(|j| j.billed_minutes).sum(),
        pull_requests,
        pr_minutes_each: each(&pr, pull_requests),
        landings,
        landing_minutes_each: each(&main, landings),
    }
}

fn each(jobs: &[&&JobRun], count: usize) -> Option<f64> {
    let n = u64::try_from(count).ok().filter(|n| *n > 0)?;
    Some(jobs.iter().map(|j| j.billed_minutes).sum::<f64>() / float(n))
}

/// Markdown tables: a row for each day, then the jobs to cut next.
pub fn render(trends: &[Trend], top: usize) -> String {
    let mut s = String::new();
    let cell = |v: Option<f64>| v.map_or_else(|| "-".to_string(), |v| format!("{v:.1}"));
    for t in trends {
        let _ = writeln!(
            s,
            "## {} CI minutes by day\n\n| Day (UTC) | Billed min | PRs | Min a PR | Landings | Min a landing |\n| --- | ---: | ---: | ---: | ---: | ---: |",
            t.forge
        );
        for d in &t.days {
            let _ = writeln!(
                s,
                "| {} | {:.0} | {} | {} | {} | {} |",
                d.day,
                d.billed_minutes,
                d.pull_requests,
                cell(d.pr_minutes_each),
                d.landings,
                cell(d.landing_minutes_each)
            );
        }
        let _ = writeln!(
            s,
            "\n### Jobs that use the most, newest {RECENT_DAYS} days\n\n| Job | Runs | Billed min | p50 s | p90 s |\n| --- | ---: | ---: | ---: | ---: |"
        );
        for g in t.slowest.iter().take(top) {
            let _ = writeln!(
                s,
                "| {} | {} | {:.0} | {} | {} |",
                g.name.replace('|', "/"),
                g.jobs,
                g.billed_minutes,
                g.p50_seconds,
                g.p90_seconds
            );
        }
        s.push('\n');
    }
    s
}
