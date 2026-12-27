//! Which projects already passed `mise run ci` on the inputs a commit has
//! now. Shared by `chores ci-reuse` (a new push to a pull request) and
//! `chores main-deploy` (its landing), so both accept a pass on the same
//! terms. Whenever something can't be read or told apart, there is no pass
//! and the check runs.
//!
//! A pass of project X counts when
//!
//! - the job `ci / ci (X)` succeeded in a `pull_request` run of
//!   `pull-request-ci.yml` on the same branch of this repository. Jobs are
//!   read by run, so a check another workflow or app posts under the same
//!   name is never seen;
//! - that run started at most [`MAX_AGE_HOURS`] before the run it is
//!   compared with, because tools such as Rust `stable` and the runner
//!   image move without a commit;
//! - nothing X depends on differs between what that run tested and the
//!   target commit, main's moves included (`ci_inputs`); and
//! - no newer run of X on the same inputs failed.
//!
//! What a run tested is the PR head merged into main at the time. GitHub
//! records that merge commit as the run's `referenced_workflows` SHA; it is
//! used only when its parents are a commit of main and the run's head.
//! Otherwise the head is compared, and every file any commit on main
//! touched since the branch left it counts as changed, which covers
//! whichever main the run met.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};

use crate::ci_inputs::{Changed, diff, paths, stale};

/// The audit job of Pull Request CI.
pub const PLAN_JOB: &str = "ci / plan";
/// The only workflow whose jobs count.
pub const WORKFLOW: &str = ".github/workflows/pull-request-ci.yml";
/// The reusable workflow that defines the project jobs.
pub const PROJECTS_WORKFLOW: &str = ".github/workflows/mise-projects.yml";
/// How much older than the run it stands in for a pass may be.
pub const MAX_AGE_HOURS: i64 = 24;

/// `GET /repos/{repo}/actions/workflows/pull-request-ci.yml/runs`.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct RunList {
    pub workflow_runs: Vec<Run>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Run {
    pub id: u64,
    pub path: String,
    pub event: String,
    pub head_branch: Option<String>,
    pub head_sha: String,
    pub created_at: String,
    #[serde(default)]
    pub html_url: String,
    #[serde(default)]
    pub head_repository: Option<Repository>,
    #[serde(default)]
    pub referenced_workflows: Option<Vec<ReferencedWorkflow>>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Repository {
    pub full_name: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ReferencedWorkflow {
    pub path: String,
    pub sha: String,
}

/// A page of `GET /repos/{repo}/actions/runs/{id}/jobs`.
#[derive(Debug, Clone, Deserialize)]
struct JobPage {
    jobs: Vec<Job>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Job {
    pub run_id: u64,
    pub name: String,
    #[serde(default)]
    pub conclusion: Option<String>,
}

/// The run that stands for a project's `mise run ci`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Pass {
    pub project: String,
    /// The run's id: its artifacts hold the project's eval results
    /// (`evals landed`).
    pub run: u64,
    pub head: String,
    pub url: String,
    /// What was compared: the tested merge, or the head plus all of main's
    /// commits since the branch left it.
    pub compared: Compared,
}

/// A project whose `ci` passed in `run`, though main changed something it
/// depends on before the landing. No reason to skip `ci`, but still what the
/// approved change scored (`evals landed`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Tested {
    pub project: String,
    pub run: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Compared {
    TestedMerge,
    BranchHead,
}

impl Compared {
    pub fn words(self) -> &'static str {
        match self {
            Self::TestedMerge => "the merge it tested",
            Self::BranchHead => "its head and main's commits since",
        }
    }
}

/// Pull Request CI's runs on one branch, and their jobs.
#[derive(Debug, Clone, Default)]
pub struct History {
    /// Newest first.
    runs: Vec<Run>,
    jobs: Vec<Job>,
}

impl History {
    /// Keeps `pull_request` runs of Pull Request CI on `branch` of `repo`.
    pub fn new(list: RunList, jobs: Vec<Job>, repo: &str, branch: &str) -> Self {
        let mut runs: Vec<Run> = list
            .workflow_runs
            .into_iter()
            .filter(|r| r.path.split('@').next() == Some(WORKFLOW) && r.event == "pull_request")
            .filter(|r| r.head_branch.as_deref() == Some(branch))
            .filter(|r| {
                r.head_repository
                    .as_ref()
                    .is_some_and(|h| h.full_name == repo)
            })
            .collect();
        runs.sort_by(|a, b| (&b.created_at, b.id).cmp(&(&a.created_at, a.id)));
        Self { runs, jobs }
    }

    pub fn read(runs: &Path, jobs: &[PathBuf], repo: &str, branch: &str) -> Result<Self> {
        let list: RunList = read_json(runs)?;
        let mut all = Vec::new();
        for path in jobs {
            all.extend(read_jobs(path)?);
        }
        Ok(Self::new(list, all, repo, branch))
    }

    pub fn run(&self, id: u64) -> Option<&Run> {
        self.runs.iter().find(|r| r.id == id)
    }

    /// The newest run on `head` whose audit job finished, and whether it
    /// passed.
    pub fn audited(&self, head: &str) -> Option<(&Run, bool)> {
        self.runs
            .iter()
            .filter(|r| r.head_sha == head)
            .find_map(|r| {
                self.jobs
                    .iter()
                    .filter(|j| j.run_id == r.id && j.name == PLAN_JOB)
                    .find_map(finished)
                    .map(|ok| (r, ok))
            })
    }

    /// Runs that started before `run`, newest first.
    pub fn before<'a>(&'a self, run: &'a Run) -> impl Iterator<Item = &'a Run> {
        self.runs
            .iter()
            .filter(|r| (&r.created_at, r.id) < (&run.created_at, run.id))
    }

    /// Each project a run finished, and whether it passed.
    fn projects(&self, run: &Run) -> BTreeMap<String, bool> {
        let mut out = BTreeMap::new();
        for job in self.jobs.iter().filter(|j| j.run_id == run.id) {
            let (Some(project), Some(ok)) = (project_of(&job.name), finished(job)) else {
                continue;
            };
            let all_ok = out.entry(project.to_string()).or_insert(true);
            *all_ok = *all_ok && ok;
        }
        out
    }
}

/// `Some(passed)` for a job that ran to its end; `None` for one that was
/// cancelled, skipped or is still running, which says nothing.
fn finished(job: &Job) -> Option<bool> {
    match job.conclusion.as_deref() {
        Some("success") => Some(true),
        None | Some("cancelled" | "skipped") => None,
        Some(_) => Some(false),
    }
}

fn project_of(job: &str) -> Option<&str> {
    job.strip_prefix("ci / ci (")?.strip_suffix(')')
}

/// Where the inputs are compared to.
pub struct Target<'a> {
    pub root: &'a Path,
    /// The commit whose inputs count: a PR's merge commit, or a landing.
    pub commit: &'a str,
    /// main's tip under it: what the PR is merged into, or what the landing
    /// was made on.
    pub main: &'a str,
}

/// Passes that cover the target, from `candidates` (newest first). `as_of`
/// is when the run they stand in for started. `wanted` limits the projects
/// looked for; `None` looks for every one a candidate finished.
pub fn find(
    history: &History,
    candidates: &[&Run],
    target: &Target<'_>,
    as_of: &str,
    wanted: Option<&BTreeSet<String>>,
) -> Result<Vec<Pass>> {
    let mut passes = Vec::new();
    // Settled projects: a newer run with the same inputs passed or failed.
    let mut settled: BTreeSet<String> = BTreeSet::new();
    for run in candidates {
        if !recent(&run.created_at, as_of) {
            continue;
        }
        let open: BTreeMap<String, bool> = history
            .projects(run)
            .into_iter()
            .filter(|(p, _)| !settled.contains(p) && wanted.is_none_or(|w| w.contains(p)))
            .collect();
        if open.is_empty() {
            continue;
        }
        let Some((changed, compared)) = changed_since(target, run)? else {
            continue;
        };
        let stale = stale(target, &changed)?;
        for (project, passed) in open {
            if stale.has(&project) {
                continue;
            }
            settled.insert(project.clone());
            if passed {
                passes.push(Pass {
                    project,
                    run: run.id,
                    head: run.head_sha.clone(),
                    url: run.html_url.clone(),
                    compared,
                });
            }
        }
    }
    passes.sort_by(|a, b| a.project.cmp(&b.project));
    Ok(passes)
}

/// The projects outside `passes` whose newest finished run among
/// `candidates` (newest first, as for [`find`]) passed.
pub fn tested(history: &History, candidates: &[&Run], as_of: &str, passes: &[Pass]) -> Vec<Tested> {
    let mut newest: BTreeMap<String, (u64, bool)> = BTreeMap::new();
    for run in candidates.iter().filter(|r| recent(&r.created_at, as_of)) {
        for (project, passed) in history.projects(run) {
            newest.entry(project).or_insert((run.id, passed));
        }
    }
    newest
        .into_iter()
        .filter(|(project, (_, passed))| *passed && !passes.iter().any(|p| p.project == *project))
        .map(|(project, (run, _))| Tested { project, run })
        .collect()
}

/// `None` when the run's head isn't in this clone or shares no history.
fn changed_since(target: &Target<'_>, run: &Run) -> Result<Option<(Changed, Compared)>> {
    let root = target.root;
    if !has_commit(root, &run.head_sha) {
        return Ok(None);
    }
    if let Some(merge) = tested_merge(target, run) {
        let files = diff(root, &merge, target.commit)?;
        let changed = Changed { files, from: merge };
        return Ok(Some((changed, Compared::TestedMerge)));
    }
    let Ok(fork) = git(root, &["merge-base", &run.head_sha, target.main]) else {
        return Ok(None);
    };
    let mut files = diff(root, &run.head_sha, target.commit)?;
    let range = format!("{fork}..{}", target.main);
    let log = ["log", "-m", "--no-renames", "--format=", "--name-only"];
    files.extend(paths(&git(root, &[&log[..], &["-z", &range]].concat())?));
    let changed = Changed {
        files,
        from: run.head_sha.clone(),
    };
    Ok(Some((changed, Compared::BranchHead)))
}

/// The merge commit the run checked out, when it proves to be one: main at
/// some point, then the run's head.
fn tested_merge(target: &Target<'_>, run: &Run) -> Option<String> {
    let root = target.root;
    let named = run.referenced_workflows.as_ref()?.iter();
    let sha = named
        .filter(|w| w.path.contains(PROJECTS_WORKFLOW))
        .map(|w| w.sha.as_str())
        .find(|s| is_sha(s) && has_commit(root, s))?;
    let line = git(root, &["rev-list", "--parents", "-n", "1", sha]).ok()?;
    let parents: Vec<&str> = line.split_whitespace().skip(1).collect();
    let [base, head] = parents[..] else {
        return None;
    };
    let on_main = git(root, &["merge-base", "--is-ancestor", base, target.main]).is_ok();
    (on_main && head == run.head_sha).then(|| sha.to_string())
}

/// Whether `then` is at most [`MAX_AGE_HOURS`] before `now` and not after
/// it. Both are GitHub's `2026-12-24T07:32:13Z`; anything else is not.
fn recent(then: &str, now: &str) -> bool {
    match (seconds(then), seconds(now)) {
        (Some(then), Some(now)) => (0..=MAX_AGE_HOURS * 3600).contains(&(now - then)),
        _ => false,
    }
}

/// Seconds since 1970 of a UTC timestamp.
fn seconds(text: &str) -> Option<i64> {
    let (date, time) = text.strip_suffix('Z')?.split_once('T')?;
    let numbers = |s: &str, sep: char| -> Option<[i64; 3]> {
        let v: Vec<i64> = s
            .split(sep)
            .map(|n| n.parse().ok())
            .collect::<Option<_>>()?;
        v.try_into().ok()
    };
    let [year, month, day] = numbers(date, '-')?;
    let [hour, minute, second] = numbers(time, ':')?;
    if !(1..=12).contains(&month) {
        return None;
    }
    // Days from the civil calendar, with years that start in March.
    let (y, m) = if month > 2 {
        (year, month - 3)
    } else {
        (year - 1, month + 9)
    };
    let days = 365 * y + y.div_euclid(4) - y.div_euclid(100) + y.div_euclid(400);
    let days = days + (153 * m + 2) / 5 + day - 1 - 719_468;
    Some(days * 86_400 + hour * 3600 + minute * 60 + second)
}

pub fn is_sha(text: &str) -> bool {
    text.len() == 40 && text.bytes().all(|b| b.is_ascii_hexdigit())
}

pub fn has_commit(root: &Path, sha: &str) -> bool {
    git(root, &["cat-file", "-e", &format!("{sha}^{{commit}}")]).is_ok()
}

pub fn git(root: &Path, args: &[&str]) -> Result<String> {
    let out = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .output()
        .context("running git")?;
    if !out.status.success() {
        bail!(
            "git {} failed: {}",
            args.join(" "),
            String::from_utf8_lossy(&out.stderr).trim()
        );
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

pub fn read_json<T: for<'de> Deserialize<'de>>(path: &Path) -> Result<T> {
    let text =
        std::fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
    serde_json::from_str(&text).with_context(|| format!("parsing {}", path.display()))
}

/// One or more pages, one after another, as `gh api --paginate` prints them.
fn read_jobs(path: &Path) -> Result<Vec<Job>> {
    let text =
        std::fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
    let mut jobs = Vec::new();
    for page in serde_json::Deserializer::from_str(&text).into_iter::<JobPage>() {
        jobs.extend(
            page.with_context(|| format!("parsing {}", path.display()))?
                .jobs,
        );
    }
    Ok(jobs)
}

#[cfg(test)]
#[path = "ci_passes_tests.rs"]
pub mod tests;
