//! The table `chores priorities` prints and pane reads (`--json`): per
//! half, each project's usage target, actual share, outstanding work and
//! weeks to finish (genai plan 2026-12 work prioritization, section 4).

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;
use std::process::Command;

use serde::Serialize;

use super::model::{Priorities, Status, half_name};
use crate::issue_links::Links;
use crate::issues::Issue;
use crate::planes;

/// The name the root `issues/` folder (repo-wide work) goes by.
pub const REPO: &str = "repo";

#[derive(Debug, Serialize)]
pub struct Report {
    pub updated: Option<String>,
    pub review_by: Option<String>,
    /// How many threads a full week of usage buys (plan section 4).
    pub threads_a_week: u32,
    /// Days of `main` history the merged counts cover.
    pub days: u32,
    pub halves: Vec<Half>,
}

#[derive(Debug, Serialize)]
pub struct Half {
    /// `product` or `other`.
    pub name: &'static str,
    /// The half's share of all usage, in percent.
    pub cap: u32,
    pub spikes: u32,
    /// What the half leaves to its active projects.
    pub unallocated: f64,
    /// The half's actual share of recent work, in percent.
    pub actual: Option<f64>,
    pub rows: Vec<Row>,
}

#[derive(Debug, Serialize)]
pub struct Row {
    pub project: String,
    #[serde(flatten)]
    pub status: Status,
    /// Percent of all usage this project should get.
    pub target: f64,
    /// Percent of recent work it got (threads working now and PRs merged).
    pub actual: Option<f64>,
    pub working: usize,
    pub merged: usize,
    pub max_threads: u32,
    /// Workable issue files (todo and fix, not human, not agent-ignore).
    pub outstanding: usize,
    /// Outstanding threads over threads a week at the target; `None` when
    /// the project gets no usage.
    pub weeks: Option<f64>,
    pub note: Option<String>,
}

/// The inputs besides the file.
pub struct Inputs<'a> {
    pub today: &'a str,
    /// Top-level projects (or `repo`) of the threads working now.
    pub working: &'a [String],
    /// Commits on `main` in the last `days` days, by top-level project.
    pub merged: &'a BTreeMap<String, usize>,
    pub days: u32,
    pub threads_a_week: u32,
}

/// The top-level project an issue or a `--working` entry counts toward.
pub fn top(path: &str) -> String {
    let first = path
        .trim()
        .trim_end_matches('/')
        .split('/')
        .next()
        .unwrap_or("");
    if first.is_empty() || first == "issues" || first == REPO || first.starts_with("epic:") {
        REPO.to_string()
    } else {
        first.to_string()
    }
}

#[allow(clippy::cast_precision_loss)]
fn pct(part: usize, total: usize) -> Option<f64> {
    (total > 0).then_some(part as f64 * 100.0 / total as f64)
}

/// The mean of the working share and the merged share, each counted only
/// when there is any (the same measure as `next-task`'s product share).
fn mean(a: Option<f64>, b: Option<f64>) -> Option<f64> {
    let parts: Vec<f64> = [a, b].into_iter().flatten().collect();
    #[allow(clippy::cast_precision_loss)]
    (!parts.is_empty()).then(|| parts.iter().sum::<f64>() / parts.len() as f64)
}

pub fn build(
    p: &Priorities,
    issues: &[Issue],
    inputs: &Inputs,
    side: &dyn Fn(&str) -> planes::Half,
) -> Report {
    let mut outstanding: BTreeMap<String, usize> = BTreeMap::new();
    let links = Links::new(issues);
    for i in issues
        .iter()
        .filter(|i| !i.is_human() && !i.has_tag("agent-ignore"))
        .filter(|i| matches!(i.kind.as_str(), "todo" | "fix"))
        // The migration is the work, not the fix it makes unnecessary.
        .filter(|i| links.replacements(i).is_empty())
    {
        *outstanding.entry(top(&i.path)).or_default() += 1;
    }
    let mut working: BTreeMap<String, usize> = BTreeMap::new();
    for w in inputs.working.iter().filter(|w| !w.trim().is_empty()) {
        *working.entry(top(w)).or_default() += 1;
    }
    let mut names: Vec<String> = outstanding.keys().cloned().collect();
    names.extend(p.projects.iter().map(|e| e.name.clone()));
    names.extend(working.keys().cloned());
    names.extend(inputs.merged.keys().cloned());
    names.sort();
    names.dedup();
    let total_working: usize = working.values().sum();
    let total_merged: usize = inputs.merged.values().sum();

    let halves = [planes::Half::Product, planes::Half::Other]
        .into_iter()
        .map(|s| {
            let mine: Vec<&String> = names.iter().filter(|n| side(n) == s).collect();
            let status = |n: &str| p.status_of(n, inputs.today);
            let focus: u32 = mine
                .iter()
                .filter_map(|n| match status(n) {
                    Status::Focus(u) => Some(u),
                    _ => None,
                })
                .sum();
            let cap = p.half(s);
            let spikes = p.spikes_of(s);
            let unallocated = f64::from(cap.saturating_sub(focus + spikes));
            // Only active projects with work to do share what is left.
            let sharers = mine
                .iter()
                .filter(|n| {
                    status(n) == Status::Active && outstanding.get(**n).copied().unwrap_or(0) > 0
                })
                .count();
            #[allow(clippy::cast_precision_loss)]
            let share = if sharers > 0 {
                unallocated / sharers as f64
            } else {
                0.0
            };
            let mut rows: Vec<Row> = mine
                .iter()
                .map(|n| {
                    let st = status(n);
                    let out = outstanding.get(*n).copied().unwrap_or(0);
                    let target = match st {
                        Status::Focus(u) => f64::from(u),
                        Status::Active if out > 0 => share,
                        _ => 0.0,
                    };
                    let w = working.get(*n).copied().unwrap_or(0);
                    let m = inputs.merged.get(*n).copied().unwrap_or(0);
                    #[allow(clippy::cast_precision_loss)]
                    let weeks = (target > 0.0)
                        .then(|| out as f64 / (f64::from(inputs.threads_a_week) * target / 100.0));
                    let entry = p.entry(n);
                    Row {
                        project: (*n).clone(),
                        status: st,
                        target,
                        actual: mean(pct(w, total_working), pct(m, total_merged)),
                        working: w,
                        merged: m,
                        max_threads: entry.map_or(
                            super::model::DEFAULT_MAX_THREADS,
                            super::model::Entry::max_threads,
                        ),
                        outstanding: out,
                        weeks,
                        note: entry.and_then(|e| e.note.clone()),
                    }
                })
                .collect();
            rows.sort_by(|a, b| {
                b.target
                    .total_cmp(&a.target)
                    .then(b.outstanding.cmp(&a.outstanding))
                    .then(a.project.cmp(&b.project))
            });
            let w: usize = rows.iter().map(|r| r.working).sum();
            let m: usize = rows.iter().map(|r| r.merged).sum();
            Half {
                name: half_name(s),
                cap,
                spikes,
                unallocated,
                actual: mean(pct(w, total_working), pct(m, total_merged)),
                rows,
            }
        })
        .collect();
    Report {
        updated: p.updated.as_ref().map(super::model::day),
        review_by: p.review_by.as_ref().map(super::model::day),
        threads_a_week: inputs.threads_a_week,
        days: inputs.days,
        halves,
    }
}

/// Commits on `HEAD` in the last `days` days by top-level project: each
/// commit (a gate landing is one squash commit per PR) counts toward the
/// project with the most changed files. A missing git gives no counts.
pub fn merged_by_project(root: &Path, days: u32) -> BTreeMap<String, usize> {
    let mut out = BTreeMap::new();
    if days == 0 {
        return out;
    }
    let Ok(res) = Command::new("git")
        .arg("-C")
        .arg(root)
        .args([
            "log",
            &format!("--since={days}.days"),
            "--no-merges",
            "--name-only",
            "--format=%x00",
        ])
        .output()
    else {
        return out;
    };
    if !res.status.success() {
        return out;
    }
    for commit in String::from_utf8_lossy(&res.stdout).split('\0') {
        let mut counts: BTreeMap<String, usize> = BTreeMap::new();
        for f in commit.lines().map(str::trim).filter(|l| !l.is_empty()) {
            let project = if f.contains('/') && !f.starts_with('.') {
                top(f)
            } else {
                REPO.to_string()
            };
            *counts.entry(project).or_default() += 1;
        }
        if let Some((name, _)) = counts
            .into_iter()
            .max_by(|a, b| a.1.cmp(&b.1).then(b.0.cmp(&a.0)))
        {
            *out.entry(name).or_default() += 1;
        }
    }
    out
}

fn opt_pct(v: Option<f64>) -> String {
    v.map_or_else(|| "-".to_string(), |v| format!("{v:.0}%"))
}

/// The plain-text tables.
pub fn render(r: &Report) -> String {
    let mut s = String::new();
    let _ = writeln!(
        s,
        "Priorities (genai/priorities.toml, updated {}, review by {}). Actual = mean of threads working now and PRs merged in the last {} days; weeks to finish at {} threads a week.",
        r.updated.as_deref().unwrap_or("?"),
        r.review_by.as_deref().unwrap_or("?"),
        r.days,
        r.threads_a_week
    );
    for h in &r.halves {
        let _ = writeln!(
            s,
            "\n{} work: cap {}%, actual {}, spikes {}%, unallocated {:.0}%",
            h.name,
            h.cap,
            opt_pct(h.actual),
            h.spikes,
            h.unallocated
        );
        let _ = writeln!(
            s,
            "  {:<20} {:<7} {:>7} {:>7} {:>8} {:>7} {:>6}",
            "project", "status", "target", "actual", "working", "issues", "weeks"
        );
        for row in h.rows.iter().filter(|row| {
            row.target > 0.0 || row.working > 0 || row.merged > 0 || row.status != Status::Active
        }) {
            let weeks = row.weeks.map_or_else(
                || {
                    if row.outstanding > 0 {
                        "not scheduled".to_string()
                    } else {
                        "-".to_string()
                    }
                },
                |w| format!("{w:.1}"),
            );
            let _ = writeln!(
                s,
                "  {:<20} {:<7} {:>6.1}% {:>7} {:>4} of {} {:>7} {:>6}",
                row.project,
                row.status.name(),
                row.target,
                opt_pct(row.actual),
                row.working,
                row.max_threads,
                row.outstanding,
                weeks
            );
        }
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::issues;

    fn issue(path: &str) -> Issue {
        issues::parse(
            path,
            "---\nkind: todo\npriority: backlog\nadded: 2026-12-08\n---\n\nDo it.\n",
        )
        .unwrap()
    }

    fn side(n: &str) -> planes::Half {
        if ["bear_down", "cahokia", "homer", "psy_ents"].contains(&n) {
            planes::Half::Product
        } else {
            planes::Half::Other
        }
    }

    #[test]
    fn targets_actuals_and_weeks() {
        let p = Priorities::parse(
            "[split]\nproduct = 50\n[spikes]\nproduct = 5\nother = 5\n[[project]]\nname = \"bear_down\"\nusage = 20\n[[project]]\nname = \"homer\"\nstatus = \"low\"\n",
        )
        .unwrap();
        let mut all: Vec<Issue> = (0..6)
            .map(|i| issue(&format!("bear_down/issues/{i}.md")))
            .collect();
        all.push(issue("cahokia/issues/a.md"));
        all.push(issue("psy_ents/issues/a.md"));
        all.push(issue("homer/issues/a.md"));
        all.push(issue("issues/r.md"));
        let merged = BTreeMap::from([("bear_down".to_string(), 1), ("repo".to_string(), 3)]);
        let working = vec!["bear_down".to_string(), "epic:Gate".to_string()];
        let r = build(
            &p,
            &all,
            &Inputs {
                today: "2026-12-08",
                working: &working,
                merged: &merged,
                days: 7,
                threads_a_week: 60,
            },
            &side,
        );
        let product = &r.halves[0];
        assert!((product.unallocated - 25.0).abs() < 1e-9);
        let bd = &product.rows[0];
        assert_eq!(bd.project, "bear_down");
        assert!((bd.target - 20.0).abs() < 1e-9);
        // 6 issues / (60 * 20%) = 0.5 weeks.
        assert!((bd.weeks.unwrap() - 0.5).abs() < 1e-9);
        // working 1 of 2 = 50%, merged 1 of 4 = 25%: mean 37.5%.
        assert!((bd.actual.unwrap() - 37.5).abs() < 1e-9);
        let cahokia = product
            .rows
            .iter()
            .find(|r| r.project == "cahokia")
            .unwrap();
        assert!((cahokia.target - 12.5).abs() < 1e-9);
        let homer = product.rows.iter().find(|r| r.project == "homer").unwrap();
        assert_eq!(homer.status, Status::Low);
        assert!(homer.weeks.is_none());
        let other = &r.halves[1];
        let repo = other.rows.iter().find(|r| r.project == "repo").unwrap();
        assert!((repo.target - 45.0).abs() < 1e-9);
        assert!(render(&r).contains("not scheduled"));
    }

    #[test]
    fn tops() {
        assert_eq!(top("sparkhill/webapp"), "sparkhill");
        assert_eq!(top("epic:Gate"), "repo");
        assert_eq!(top("issues/x.md"), "repo");
        assert_eq!(top("cookbook/issues/x.md"), "cookbook");
    }
}
