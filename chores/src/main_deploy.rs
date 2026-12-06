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
//! - that PR's head passed `ci / plan` (the audit) and `ci / ci (<project>)`
//!   in Pull Request CI (latest run, GitHub Actions, on that head); and
//! - nothing the project depends on differs between the PR head and the
//!   landed tree: `affected.sh --files` over `git diff head landed`, in full
//!   mode (a shared script or workflow change makes every project stale)
//!   with `--deploy` (sites built from the whole repo are always stale).
//!
//! Any other push (a batch landing, a direct push, a hand-run deploy) gets
//! *full* mode, the old behaviour. Nightly CI still checks every project.
//!
//! Like `deploy-ref`, the command makes no HTTP calls: the workflow passes
//! the PR and its check runs as files, so the decision is testable offline.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};

/// The audit job of Pull Request CI, which must have passed on the head.
pub const PLAN_CHECK: &str = "ci / plan";
/// The app every trusted check run comes from.
const ACTIONS_APP: &str = "github-actions";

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
    /// Pages of `GET /repos/{repo}/commits/{head}/check-runs` JSON.
    #[arg(long)]
    pub checks: Vec<PathBuf>,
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
    pub sha: String,
}

#[derive(Debug, Clone, Deserialize)]
struct CheckRuns {
    check_runs: Vec<CheckRun>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CheckRun {
    pub name: String,
    pub head_sha: String,
    #[serde(default)]
    pub conclusion: Option<String>,
    #[serde(default)]
    pub app: Option<App>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct App {
    pub slug: String,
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
    /// The PR head whose checks count.
    pub head: String,
    /// Projects whose ci passed on the head with the same inputs.
    pub verified: Vec<String>,
    /// Why, one line each.
    pub reasons: Vec<String>,
}

/// Everything the decision reads.
pub struct Input<'a> {
    pub repo: &'a str,
    pub before: &'a str,
    /// Parents of the landed commit.
    pub parents: &'a [String],
    /// Values of its `Merge-request:` trailers.
    pub merge_requests: &'a [String],
    pub pr: Option<&'a Pull>,
    pub checks: &'a [CheckRun],
    /// Projects whose inputs differ between the head and the landed tree.
    /// `None` when the head isn't known.
    pub stale: Option<&'a BTreeSet<String>>,
}

pub fn decide(input: &Input<'_>) -> Plan {
    let full = |reason: String| Plan {
        mode: Mode::Full,
        pr: input.pr.map(|p| p.html_url.clone()).unwrap_or_default(),
        head: input.pr.map(|p| p.head.sha.clone()).unwrap_or_default(),
        verified: Vec::new(),
        reasons: vec![reason],
    };
    if input.before.is_empty() || input.before.bytes().all(|b| b == b'0') {
        return full("no previous tip of main to compare with".to_string());
    }
    if input.parents.len() != 1 || input.parents[0] != input.before {
        return full(format!(
            "the push is not one commit on {}: a batch landing or a direct push runs the full ci",
            short(input.before)
        ));
    }
    let [mr] = input.merge_requests else {
        return full(format!(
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
        return full(format!(
            "{mr} is not a pull request of {}: only GitHub PR checks are read here",
            input.repo
        ));
    };
    let Some(pr) = input.pr.filter(|p| p.number == number) else {
        return full(format!("PR #{number} could not be read"));
    };
    let Some(stale) = input.stale else {
        return full(format!(
            "PR #{number}'s head {} isn't in this clone",
            short(&pr.head.sha)
        ));
    };
    let passed = passed_checks(input.checks, &pr.head.sha);
    if !passed.contains(PLAN_CHECK) {
        return full(format!(
            "`{PLAN_CHECK}` did not pass on PR #{number}'s head {}",
            short(&pr.head.sha)
        ));
    }
    let checked: BTreeSet<String> = passed
        .iter()
        .filter_map(|name| {
            name.strip_prefix("ci / ci (")
                .and_then(|r| r.strip_suffix(')'))
                .map(str::to_string)
        })
        .collect();
    let verified: Vec<String> = checked.difference(stale).cloned().collect();
    let mut reasons = vec![format!(
        "the push landed PR #{number} alone on {}: deploy-only, and ci is skipped where the PR's checks cover it",
        short(input.before)
    )];
    let restale: Vec<&String> = checked.intersection(stale).collect();
    if !restale.is_empty() {
        reasons.push(format!(
            "main changed inputs of {} since the PR head, so they run ci again",
            join(&restale)
        ));
    }
    Plan {
        mode: Mode::DeployOnly,
        pr: pr.html_url.clone(),
        head: pr.head.sha.clone(),
        verified,
        reasons,
    }
}

/// Names of the check runs that passed on `head`, from GitHub Actions. The
/// check-runs endpoint returns only the latest run of each name.
fn passed_checks(checks: &[CheckRun], head: &str) -> BTreeSet<String> {
    checks
        .iter()
        .filter(|c| c.head_sha == head)
        .filter(|c| c.app.as_ref().is_some_and(|a| a.slug == ACTIONS_APP))
        .filter(|c| c.conclusion.as_deref() == Some("success"))
        .map(|c| c.name.clone())
        .collect()
}

fn join(items: &[&String]) -> String {
    items
        .iter()
        .map(|s| format!("`{s}`"))
        .collect::<Vec<_>>()
        .join(", ")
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
        let verified = if plan.verified.is_empty() {
            "none".to_string()
        } else {
            plan.verified
                .iter()
                .map(|p| format!("`{p}`"))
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
    let landed = git(root, &["rev-parse", &format!("{}^{{commit}}", args.landed)])?;
    let parents: Vec<String> = git(root, &["rev-list", "--parents", "-n", "1", &landed])?
        .split_whitespace()
        .skip(1)
        .map(str::to_string)
        .collect();
    let merge_requests: Vec<String> = git(
        root,
        &[
            "log",
            "-1",
            "--format=%(trailers:key=Merge-request,valueonly)",
            &landed,
        ],
    )?
    .lines()
    .map(str::trim)
    .filter(|l| !l.is_empty())
    .map(str::to_string)
    .collect();
    let pr: Option<Pull> = match &args.pr {
        Some(path) => Some(read_json(path)?),
        None => None,
    };
    let mut checks = Vec::new();
    for path in &args.checks {
        let page: CheckRuns = read_json(path)?;
        checks.extend(page.check_runs);
    }
    let stale = match &pr {
        Some(pr) if has_commit(root, &pr.head.sha) => {
            Some(stale_projects(root, &pr.head.sha, &landed)?)
        }
        _ => None,
    };
    let plan = decide(&Input {
        repo: &args.repo,
        before: &args.before,
        parents: &parents,
        merge_requests: &merge_requests,
        pr: pr.as_ref(),
        checks: &checks,
        stale: stale.as_ref(),
    });
    print!("{}", render(&plan));
    if let Some(path) = &args.json {
        std::fs::write(path, serde_json::to_string_pretty(&plan)?)
            .with_context(|| format!("writing {}", path.display()))?;
    }
    Ok(())
}

/// Projects whose inputs differ between `head` and `landed`, by
/// `affected.sh` in full mode with `--deploy`.
fn stale_projects(root: &Path, head: &str, landed: &str) -> Result<BTreeSet<String>> {
    let changed = git(root, &["diff", "--name-only", head, landed])?;
    let mut child = Command::new("bash")
        .arg("standards/scripts/affected.sh")
        .args(["--deploy", "--files"])
        .current_dir(root)
        .env_remove("AFFECTED_CHANGED_ONLY")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .context("running affected.sh")?;
    child
        .stdin
        .take()
        .context("affected.sh stdin")?
        .write_all(changed.as_bytes())?;
    let out = child.wait_with_output().context("running affected.sh")?;
    if !out.status.success() {
        bail!("affected.sh failed");
    }
    let projects: Vec<String> =
        serde_json::from_slice(&out.stdout).context("reading affected.sh output")?;
    Ok(projects.into_iter().collect())
}

fn has_commit(root: &Path, sha: &str) -> bool {
    git(root, &["cat-file", "-e", &format!("{sha}^{{commit}}")]).is_ok()
}

fn git(root: &Path, args: &[&str]) -> Result<String> {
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

fn read_json<T: for<'de> Deserialize<'de>>(path: &Path) -> Result<T> {
    let text =
        std::fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
    serde_json::from_str(&text).with_context(|| format!("parsing {}", path.display()))
}

#[cfg(test)]
#[path = "main_deploy_tests.rs"]
mod tests;
