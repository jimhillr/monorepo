//! Rolls [`JobRun`] records up into totals by workflow, job, event and week,
//! and checks them against the budgets in `forge/ci-budgets.toml`.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use serde::{Deserialize, Serialize};

use super::time::{epoch, week_of};
use super::{JobRun, float};

#[derive(Debug, Default, Clone, Serialize, PartialEq)]
pub struct Group {
    pub name: String,
    pub jobs: usize,
    pub billed_minutes: f64,
    /// Wall-clock minutes the jobs ran, before rounding and cost factors.
    pub run_minutes: f64,
    pub p50_seconds: u64,
    pub p90_seconds: u64,
    pub failed: usize,
}

#[derive(Debug, Default, Serialize)]
pub struct Summary {
    pub forge: String,
    pub days: i64,
    pub jobs: usize,
    pub billed_minutes: f64,
    /// Billed minutes scaled to a 30-day month from this window.
    pub monthly_minutes: f64,
    pub by_workflow: Vec<Group>,
    pub by_job: Vec<Group>,
    pub by_event: Vec<Group>,
    pub by_week: Vec<Group>,
}

pub fn summarize(forge: &str, days: i64, jobs: &[JobRun]) -> Summary {
    let mine: Vec<&JobRun> = jobs.iter().filter(|j| j.forge == forge).collect();
    let billed: f64 = mine.iter().map(|j| j.billed_minutes).sum();
    Summary {
        forge: forge.to_string(),
        days,
        jobs: mine.len(),
        billed_minutes: billed,
        monthly_minutes: if days > 0 {
            billed * 30.0 / float(u64::try_from(days).unwrap_or(1))
        } else {
            0.0
        },
        by_workflow: group(&mine, |j| j.workflow.clone()),
        by_job: group(&mine, |j| format!("{} / {}", j.workflow, j.job)),
        by_event: group(&mine, |j| j.event.clone()),
        by_week: {
            let mut w = group(&mine, |j| {
                epoch(&j.started).map_or_else(String::new, week_of)
            });
            w.sort_by(|a, b| a.name.cmp(&b.name));
            w
        },
    }
}

/// Groups by `key`, biggest billed minutes first.
fn group(jobs: &[&JobRun], key: impl Fn(&JobRun) -> String) -> Vec<Group> {
    let mut map: BTreeMap<String, Vec<&JobRun>> = BTreeMap::new();
    for j in jobs {
        map.entry(key(j)).or_default().push(j);
    }
    let mut out: Vec<Group> = map
        .into_iter()
        .map(|(name, js)| {
            let mut secs: Vec<u64> = js.iter().map(|j| j.seconds).collect();
            secs.sort_unstable();
            Group {
                name,
                jobs: js.len(),
                billed_minutes: js.iter().map(|j| j.billed_minutes).sum(),
                run_minutes: float(secs.iter().sum::<u64>()) / 60.0,
                p50_seconds: percentile(&secs, 50),
                p90_seconds: percentile(&secs, 90),
                failed: js
                    .iter()
                    .filter(|j| matches!(j.conclusion.as_str(), "failure" | "failed" | "timed_out"))
                    .count(),
            }
        })
        .collect();
    out.sort_by(|a, b| b.billed_minutes.total_cmp(&a.billed_minutes));
    out
}

/// Nearest-rank percentile of sorted values.
fn percentile(sorted: &[u64], p: usize) -> u64 {
    if sorted.is_empty() {
        return 0;
    }
    let rank = (p * sorted.len()).div_ceil(100).max(1);
    sorted[rank - 1]
}

/// `forge/ci-budgets.toml`.
#[derive(Debug, Default, Deserialize)]
pub struct Budgets {
    #[serde(default)]
    pub forge: BTreeMap<String, ForgeBudget>,
    #[serde(default)]
    pub workflow: Vec<WorkflowBudget>,
}

#[derive(Debug, Deserialize)]
pub struct ForgeBudget {
    /// Billed minutes a month this forge may use.
    pub monthly_minutes: f64,
    /// Warn at this share of the budget (default 0.8).
    #[serde(default = "default_warn")]
    pub warn_at: f64,
}

fn default_warn() -> f64 {
    0.8
}

/// A regression guard for one workflow.
#[derive(Debug, Deserialize)]
pub struct WorkflowBudget {
    pub forge: String,
    pub name: String,
    /// Billed minutes a month, projected from the window.
    pub monthly_minutes: Option<f64>,
    /// The 90th percentile of its jobs' run time.
    pub p90_seconds: Option<u64>,
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
pub enum Level {
    Ok,
    Warn,
    Over,
}

/// Each budget's line and level, worst last.
pub fn check(budgets: &Budgets, summaries: &[Summary]) -> Vec<(Level, String)> {
    let mut out = Vec::new();
    for s in summaries {
        if let Some(b) = budgets.forge.get(&s.forge) {
            let share = s.monthly_minutes / b.monthly_minutes.max(1.0);
            let level = if share >= 1.0 {
                Level::Over
            } else if share >= b.warn_at {
                Level::Warn
            } else {
                Level::Ok
            };
            out.push((
                level,
                format!(
                    "{}: {:.0} billed minutes a month projected against {:.0} ({:.0}%)",
                    s.forge,
                    s.monthly_minutes,
                    b.monthly_minutes,
                    share * 100.0
                ),
            ));
        }
        for w in budgets.workflow.iter().filter(|w| w.forge == s.forge) {
            let Some(g) = s.by_workflow.iter().find(|g| g.name == w.name) else {
                continue;
            };
            let monthly =
                g.billed_minutes * 30.0 / float(u64::try_from(s.days.max(1)).unwrap_or(1));
            if let Some(cap) = w.monthly_minutes {
                let level = if monthly > cap {
                    Level::Over
                } else {
                    Level::Ok
                };
                out.push((
                    level,
                    format!(
                        "{} {}: {monthly:.0} minutes a month (budget {cap:.0})",
                        s.forge, w.name
                    ),
                ));
            }
            if let Some(cap) = w.p90_seconds {
                out.push(p90_line(&s.forge, &w.name, g, cap));
            }
        }
    }
    out.sort_by_key(|(l, _)| *l);
    out
}

/// Fewest jobs whose p90 is checked. Below it the p90 is the slowest job or
/// close to it, so one cold-cache run would fail the guard (Pane redeploy
/// on 2026-12-11: four jobs, one 469 s build against 400 s).
pub const MIN_P90_JOBS: usize = 10;

fn p90_line(forge: &str, workflow: &str, g: &Group, cap: u64) -> (Level, String) {
    let p90 = g.p90_seconds;
    if g.jobs < MIN_P90_JOBS {
        return (
            Level::Ok,
            format!(
                "{forge} {workflow}: p90 job {p90} s (budget {cap} s) not checked, only {} jobs (fewer than {MIN_P90_JOBS})",
                g.jobs
            ),
        );
    }
    let level = if p90 > cap { Level::Over } else { Level::Ok };
    (
        level,
        format!("{forge} {workflow}: p90 job {p90} s (budget {cap} s)"),
    )
}

/// A Markdown report, for a terminal or a CI job summary.
pub fn render(summaries: &[Summary], checks: &[(Level, String)], top: usize) -> String {
    let mut s = String::new();
    for sum in summaries {
        let _ = writeln!(
            s,
            "## {} CI minutes, last {} days\n\n{} jobs, {:.0} billed minutes, about {:.0} a month.\n",
            sum.forge, sum.days, sum.jobs, sum.billed_minutes, sum.monthly_minutes
        );
        table(&mut s, "Workflow", &sum.by_workflow, top);
        table(&mut s, "Job", &sum.by_job, top);
        table(&mut s, "Event", &sum.by_event, top);
        table(&mut s, "Week from", &sum.by_week, usize::MAX);
    }
    if !checks.is_empty() {
        s.push_str("## Budgets\n\n");
        for (level, line) in checks {
            let mark = match level {
                Level::Ok => "ok",
                Level::Warn => "WARN",
                Level::Over => "OVER",
            };
            let _ = writeln!(s, "- {mark}: {line}");
        }
    }
    s
}

fn table(s: &mut String, what: &str, groups: &[Group], top: usize) {
    let _ = writeln!(
        s,
        "| {what} | Jobs | Billed min | Run min | p50 s | p90 s | Failed |\n| --- | ---: | ---: | ---: | ---: | ---: | ---: |"
    );
    for g in groups.iter().take(top) {
        let _ = writeln!(
            s,
            "| {} | {} | {:.0} | {:.0} | {} | {} | {} |",
            g.name.replace('|', "/"),
            g.jobs,
            g.billed_minutes,
            g.run_minutes,
            g.p50_seconds,
            g.p90_seconds,
            g.failed
        );
    }
    s.push('\n');
}
