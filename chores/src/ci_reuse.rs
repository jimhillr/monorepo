//! `chores ci-reuse`: on a new push to a pull request, which affected
//! projects skip their job because it already passed on an earlier push
//! with the same inputs. `ci_passes` has the terms. The workflow passes
//! GitHub's answers as files, so the decision is testable offline.
//!
//! A change to CI's own definition reuses nothing.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde::Serialize;

use crate::ci_inputs;
use crate::ci_passes::{self, History, Pass, Run, Target};

#[derive(Debug, clap::Args)]
pub struct Args {
    /// The affected projects, as a JSON array.
    #[arg(long)]
    pub projects: String,
    /// The repository, `owner/name`.
    #[arg(long)]
    pub repo: String,
    /// The pull request's branch.
    #[arg(long)]
    pub branch: String,
    /// This run's ID.
    #[arg(long)]
    pub run: u64,
    /// The branch's Pull Request CI runs, this one included, as
    /// `GET /repos/{repo}/actions/workflows/pull-request-ci.yml/runs` JSON.
    #[arg(long)]
    pub runs: PathBuf,
    /// Earlier runs' jobs, as `GET /repos/{repo}/actions/runs/{id}/jobs` JSON.
    #[arg(long)]
    pub jobs: Vec<PathBuf>,
    /// Also write the answer as JSON to this file.
    #[arg(long)]
    pub json: Option<PathBuf>,
}

#[derive(Debug, Default, PartialEq, Eq, Serialize)]
pub struct Reuse {
    /// Projects whose job runs.
    pub projects: Vec<String>,
    /// Projects an earlier pass covers.
    pub reused: Vec<Pass>,
    /// Why nothing is reused, when that was decided for the whole change.
    pub reason: String,
}

impl Reuse {
    fn none(projects: Vec<String>, reason: &str) -> Self {
        Self {
            projects,
            reused: Vec::new(),
            reason: reason.to_string(),
        }
    }
}

/// `HEAD` is the merge of the pull request into main that this run tests.
fn decide(root: &Path, projects: Vec<String>, history: &History, run: u64) -> Result<Reuse> {
    let line = ci_passes::git(root, &["rev-list", "--parents", "-n", "1", "HEAD"])?;
    let commits: Vec<&str> = line.split_whitespace().collect();
    let [commit, main, head] = commits[..] else {
        return Ok(Reuse::none(projects, "HEAD isn't a merge with the base"));
    };
    let Some(this) = history.run(run).filter(|r| r.head_sha == head) else {
        return Ok(Reuse::none(projects, "this run isn't in the branch's runs"));
    };
    if ci_inputs::defines_ci(root, main, commit)? {
        return Ok(Reuse::none(
            projects,
            "the change edits CI's own definition",
        ));
    }
    let target = Target { root, commit, main };
    let earlier: Vec<&Run> = history.before(this).collect();
    let wanted: BTreeSet<String> = projects.iter().cloned().collect();
    let reused = ci_passes::find(history, &earlier, &target, &this.created_at, Some(&wanted))?;
    let covered: BTreeSet<&str> = reused.iter().map(|p| p.project.as_str()).collect();
    let projects = projects
        .into_iter()
        .filter(|p| !covered.contains(p.as_str()))
        .collect();
    Ok(Reuse {
        projects,
        reused,
        reason: String::new(),
    })
}

/// The record for the job summary.
fn render(reuse: &Reuse) -> String {
    let mut out = String::from("### Projects that already passed\n\n");
    if reuse.reused.is_empty() {
        let why = if reuse.reason.is_empty() {
            "no earlier push passed on the same inputs"
        } else {
            &reuse.reason
        };
        let _ = writeln!(out, "None reused: {why}.");
        return out;
    }
    let _ = writeln!(
        out,
        "| Project | Passed in | Compared with |\n| --- | --- | --- |"
    );
    for p in &reuse.reused {
        let head = p.head.get(..8).unwrap_or(&p.head);
        let _ = writeln!(
            out,
            "| `{}` | [`{head}`]({}) | {} |",
            p.project,
            p.url,
            p.compared.words()
        );
    }
    let _ = writeln!(out, "\nStill to run: {}.", reuse.projects.len());
    out
}

pub fn run(root: &Path, args: &Args) -> Result<()> {
    let projects: Vec<String> =
        serde_json::from_str(&args.projects).context("reading --projects")?;
    let history = History::read(&args.runs, &args.jobs, &args.repo, &args.branch)?;
    let reuse = decide(root, projects, &history, args.run)?;
    print!("{}", render(&reuse));
    if let Some(path) = &args.json {
        std::fs::write(path, serde_json::to_string_pretty(&reuse)?)
            .with_context(|| format!("writing {}", path.display()))?;
    }
    Ok(())
}

#[cfg(test)]
#[path = "ci_reuse_tests.rs"]
mod tests;
