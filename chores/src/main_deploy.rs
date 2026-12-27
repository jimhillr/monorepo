//! `chores main-deploy`: after a push to main, decide which deploying
//! projects may skip `mise run ci` because their PR's checks already passed
//! on the same inputs (Jim, 2026-12-06, decision card in the CI minutes
//! thread; forge/docs/research/2026-12-ci-minutes.md).
//!
//! Push Main CI/CD used to re-run the full ci in every affected project,
//! though the gate lands only PRs whose checks are green. Now a push that is
//! one gate landing runs in *deploy-only* mode: only projects that deploy
//! are listed, and each skips ci when
//!
//! - the landed commit is one squash on the previous tip (`before`) whose
//!   `Merge-request:` trailer names exactly one PR of this repository;
//! - the PR's approved head passed `ci / plan` (the audit) in Pull Request
//!   CI; and
//! - `ci / ci (<project>)` passed on that head, or on the earlier push that
//!   `chores ci-reuse` accepted in its place, and nothing the project
//!   depends on differs from what landed. `ci_passes` has the terms, the
//!   same for both commands.
//!
//! The approved head comes from the gate's `Gate-run:` trailer: by the time
//! main moves, the gate has moved the PR's branch onto the landing commit
//! (forge decision 0018), so the PR itself no longer names it.
//!
//! Any other push (a batch landing, a direct push, a hand-run deploy) gets
//! *full* mode, the old behavior. Nightly CI still checks every project.
//!
//! Like `deploy-ref`, the command makes no HTTP calls: the workflow passes
//! the PR, its branch's runs and their jobs as files, so the decision is
//! testable offline.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

use crate::ci_inputs;
use crate::ci_passes::{
    self, History, PLAN_JOB, Pass, Run, Target, Tested, git, is_sha, read_json,
};

#[derive(Debug, clap::Args)]
pub struct Args {
    /// The landed commit.
    #[arg(long, default_value = "HEAD")]
    pub landed: String,
    /// main's tip before the push (`github.event.before`).
    #[arg(long)]
    pub before: String,
    /// The repository, `owner/name` (`github.repository`).
    #[arg(long)]
    pub repo: String,
    /// The landed PR, as `GET /repos/{repo}/pulls/{n}` JSON. Leave out when
    /// the commit names no PR.
    #[arg(long)]
    pub pr: Option<PathBuf>,
    /// Pull Request CI's runs on the PR's branch, as
    /// `GET /repos/{repo}/actions/workflows/pull-request-ci.yml/runs` JSON.
    #[arg(long)]
    pub runs: Option<PathBuf>,
    /// Those runs' jobs, as `GET /repos/{repo}/actions/runs/{id}/jobs` JSON.
    #[arg(long)]
    pub jobs: Vec<PathBuf>,
    /// Also write the plan as JSON to this file.
    #[arg(long)]
    pub json: Option<PathBuf>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Pull {
    pub number: u64,
    pub html_url: String,
    pub head: Head,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Head {
    #[serde(rename = "ref")]
    pub branch: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Mode {
    /// Deploy only the projects that deploy; skip ci in `verified` ones.
    DeployOnly,
    /// Run ci, then deploy, in every affected project, as before.
    Full,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Plan {
    pub mode: Mode,
    /// The landed PR's URL, when there is one.
    pub pr: String,
    /// The approved head.
    pub head: String,
    /// Projects whose ci passed on the inputs that landed.
    pub verified: Vec<String>,
    /// The runs that show it.
    pub passes: Vec<Pass>,
    /// Projects that passed too, but on inputs main has changed since. Their
    /// eval results are kept; their ci isn't skipped.
    pub tested: Vec<Tested>,
    /// Why, one line each.
    pub reasons: Vec<String>,
}

/// What the landed commit and the PR say, before any run is read.
pub struct Input<'a> {
    pub repo: &'a str,
    pub before: &'a str,
    /// Parents of the landed commit.
    pub parents: &'a [String],
    /// Values of its `Merge-request:` trailers.
    pub merge_requests: &'a [String],
    /// Values of its `Gate-run:` trailers.
    pub gate_runs: &'a [String],
    pub pr: Option<&'a Pull>,
}

/// The approved head of the one PR the push landed, or why the push isn't
/// one PR's landing.
pub fn landed_head(input: &Input<'_>) -> Result<String, String> {
    if input.before.is_empty() || input.before.bytes().all(|b| b == b'0') {
        return Err("no previous tip of main to compare with".to_string());
    }
    if input.parents.len() != 1 || input.parents[0] != input.before {
        return Err(format!(
            "the push is not one commit on {}: a batch landing or a direct push runs the full ci",
            short(input.before)
        ));
    }
    let [mr] = input.merge_requests else {
        return Err(format!(
            "the commit names {} merge requests, not one",
            input.merge_requests.len()
        ));
    };
    let prefix = format!("https://github.com/{}/pull/", input.repo);
    let Some(number) = mr
        .trim()
        .strip_prefix(&prefix)
        .and_then(|n| n.parse::<u64>().ok())
    else {
        return Err(format!(
            "{mr} is not a pull request of {}: only GitHub PR checks are read here",
            input.repo
        ));
    };
    if input.pr.is_none_or(|p| p.number != number) {
        return Err(format!("PR #{number} could not be read"));
    }
    let [gate_run] = input.gate_runs else {
        return Err(format!(
            "the commit has {} Gate-run trailers, not one, so PR #{number}'s approved head is unknown",
            input.gate_runs.len()
        ));
    };
    gate_run
        .rsplit_once(" on ")
        .map(|(_, sha)| sha.trim())
        .filter(|sha| is_sha(sha))
        .map(str::to_string)
        .ok_or_else(|| format!("the Gate-run trailer names no commit: {gate_run}"))
}

/// The plan for one PR's landing.
fn plan_landing(target: &Target<'_>, pr: &Pull, head: &str, history: &History) -> Result<Plan> {
    let plan = |mode, passes: Vec<Pass>, tested: Vec<Tested>, reason: String| Plan {
        mode,
        pr: pr.html_url.clone(),
        head: head.to_string(),
        verified: passes.iter().map(|p| p.project.clone()).collect(),
        passes,
        tested,
        reasons: vec![reason],
    };
    let number = pr.number;
    let Some((run, true)) = history.audited(head) else {
        let why = format!(
            "`{PLAN_JOB}` did not pass on PR #{number}'s head {}",
            short(head)
        );
        return Ok(plan(Mode::Full, Vec::new(), Vec::new(), why));
    };
    // The head's own run first, then the pushes it could have reused.
    let mut candidates: Vec<&Run> = vec![run];
    if !ci_inputs::defines_ci(target.root, target.main, target.commit)? {
        candidates.extend(history.before(run));
    }
    let passes = ci_passes::find(history, &candidates, target, &run.created_at, None)?;
    let tested = ci_passes::tested(history, &candidates, &run.created_at, &passes);
    let why = format!(
        "the push landed PR #{number} alone on {}: deploy-only, and ci is skipped where the PR's checks cover what landed",
        short(target.main)
    );
    Ok(plan(Mode::DeployOnly, passes, tested, why))
}

fn short(sha: &str) -> &str {
    sha.get(..12).unwrap_or(sha)
}

/// The record for the job summary.
pub fn render(plan: &Plan) -> String {
    let mut out = String::new();
    let title = match plan.mode {
        Mode::DeployOnly => "Main: deploy-only",
        Mode::Full => "Main: full ci",
    };
    let _ = writeln!(out, "### {title}\n");
    if !plan.pr.is_empty() {
        let _ = writeln!(out, "| | |\n| --- | --- |");
        let _ = writeln!(out, "| PR | {} |", plan.pr);
        let _ = writeln!(out, "| PR head | `{}` |", plan.head);
        let verified = if plan.passes.is_empty() {
            "none".to_string()
        } else {
            plan.passes
                .iter()
                .map(|p| format!("[`{}`]({})", p.project, p.url))
                .collect::<Vec<_>>()
                .join(", ")
        };
        let _ = writeln!(out, "| ci already passed | {verified} |\n");
    }
    for r in &plan.reasons {
        let _ = writeln!(out, "- {r}");
    }
    out
}

pub fn run(root: &Path, args: &Args) -> Result<()> {
    let plan = decide(root, args)?;
    print!("{}", render(&plan));
    if let Some(path) = &args.json {
        std::fs::write(path, serde_json::to_string_pretty(&plan)?)
            .with_context(|| format!("writing {}", path.display()))?;
    }
    Ok(())
}

pub fn decide(root: &Path, args: &Args) -> Result<Plan> {
    let landed = git(root, &["rev-parse", &format!("{}^{{commit}}", args.landed)])?;
    let parents: Vec<String> = git(root, &["rev-list", "--parents", "-n", "1", &landed])?
        .split_whitespace()
        .skip(1)
        .map(str::to_string)
        .collect();
    let pr: Option<Pull> = args.pr.as_deref().map(read_json).transpose()?;
    let input = Input {
        repo: &args.repo,
        before: &args.before,
        parents: &parents,
        merge_requests: &trailers(root, &landed, "Merge-request")?,
        gate_runs: &trailers(root, &landed, "Gate-run")?,
        pr: pr.as_ref(),
    };
    let full = |reason: String| Plan {
        mode: Mode::Full,
        pr: pr.as_ref().map_or_default(|p| p.html_url.clone()),
        head: String::new(),
        verified: Vec::new(),
        passes: Vec::new(),
        tested: Vec::new(),
        reasons: vec![reason],
    };
    let head = match landed_head(&input) {
        Ok(head) => head,
        Err(reason) => return Ok(full(reason)),
    };
    let (Some(pr), Some(runs)) = (&pr, &args.runs) else {
        return Ok(full("the PR's runs could not be read".to_string()));
    };
    let history = History::read(runs, &args.jobs, &args.repo, &pr.head.branch)?;
    let target = Target {
        root,
        commit: &landed,
        main: &args.before,
    };
    plan_landing(&target, pr, &head, &history)
}

fn trailers(root: &Path, commit: &str, key: &str) -> Result<Vec<String>> {
    let format = format!("--format=%(trailers:key={key},valueonly)");
    Ok(git(root, &["log", "-1", &format, commit])?
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(str::to_string)
        .collect())
}

#[cfg(test)]
#[path = "main_deploy_tests.rs"]
mod tests;
