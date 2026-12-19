//! `chores secret-builds`: no build runs while a secret is in the
//! environment (risk/docs/plans/2026-12-side-effect-guards.md, layer 3).
//!
//! A dependency's `build.rs` or proc macro runs whatever code it likes at
//! compile time, so a compromised one could read a deploy token out of the
//! environment. Building first, with no secrets, and then uploading what was
//! built closes that door.
//!
//!   SEC-008  A deploy task (`deploy` or `deploy:*`, in a shared task file
//!            in standards/tasks/ or a project's mise.toml) builds: it runs
//!            cargo, worker-build, dx or another build tool, `mise run`s a
//!            task that isn't a deploy task, depends on one, or runs
//!            `wrangler deploy` from a config that still has
//!            `[build]` (wrangler 4 always runs it). Deploy tasks run
//!            with the Cloudflare token set; `mise run release` builds
//!            first, in a step with no secrets.
//!   SEC-009  A workflow step that holds a stored secret (a `secrets.*`
//!            value other than the job's own `GITHUB_TOKEN`, in the step's,
//!            job's or workflow's `env`) runs a build the same way. Steps
//!            listed in standards/secret-builds.toml are known and each has
//!            an issue file; the list only shrinks.
//!
//! Both read the files as text, so a build hidden in a script the task
//! calls (`bash x.sh`) isn't seen; keep builds in the task itself.

mod scan;
mod tasks;
mod workflows;

use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

pub use tasks::check_tasks;
pub use workflows::check_workflows;

/// The allow list for SEC-009.
pub const LIST: &str = "standards/secret-builds.toml";

#[derive(Debug, clap::Args)]
pub struct Args {
    /// Print JSON instead of text.
    #[arg(long)]
    pub json: bool,
}

/// One place that builds while it holds a secret.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Finding {
    pub code: &'static str,
    /// The file, from the repo root.
    pub file: String,
    /// The task name, or `job / step` for a workflow step.
    pub place: String,
    /// What builds, as written.
    pub build: String,
}

/// One known step from the allow list.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
pub struct Known {
    pub workflow: String,
    pub job: String,
    pub step: String,
    /// The issue file that moves the build out of the step.
    pub issue: String,
}

#[derive(Debug, Default, Deserialize)]
struct AllowList {
    #[serde(default)]
    steps: Vec<Known>,
}

/// The result of the check.
#[derive(Debug, Default, Serialize)]
pub struct Report {
    /// Findings not on the allow list: each fails the audit.
    pub findings: Vec<Finding>,
    /// Listed steps that no longer build with a secret (delete their line).
    pub stale: Vec<Known>,
    /// Listed steps still to fix.
    pub known: usize,
}

impl Report {
    pub fn ok(&self) -> bool {
        self.findings.is_empty() && self.stale.is_empty()
    }
}

fn is_known(known: &[Known], f: &Finding) -> bool {
    f.code == "SEC-009"
        && known
            .iter()
            .any(|k| k.workflow == f.file && format!("{} / {}", k.job, k.step) == f.place)
}

/// Split findings into new ones and known ones, and find stale entries.
pub fn compare(findings: Vec<Finding>, known: &[Known]) -> Report {
    let stale = known
        .iter()
        .filter(|k| {
            !findings.iter().any(|f| {
                f.code == "SEC-009"
                    && f.file == k.workflow
                    && f.place == format!("{} / {}", k.job, k.step)
            })
        })
        .cloned()
        .collect();
    let known_count = findings.iter().filter(|f| is_known(known, f)).count();
    Report {
        findings: findings
            .into_iter()
            .filter(|f| !is_known(known, f))
            .collect(),
        stale,
        known: known_count,
    }
}

/// Check the repo at `root`.
pub fn check(root: &Path) -> Result<Report> {
    let text = fs::read_to_string(root.join(LIST)).with_context(|| format!("reading {LIST}"))?;
    let list: AllowList = toml::from_str(&text).with_context(|| format!("parsing {LIST}"))?;
    let mut findings = check_tasks(root)?;
    findings.extend(check_workflows(root)?);
    Ok(compare(findings, &list.steps))
}

/// The report as audit lines.
pub fn render(report: &Report) -> String {
    let mut out = String::new();
    for f in &report.findings {
        let _ = writeln!(
            out,
            "error[{}]: {} ({}) builds while it holds a secret: `{}`. Build in a step with no \
             secrets (`mise run release`) and only upload here (risk/docs/plans/\
             2026-12-side-effect-guards.md, layer 3).",
            f.code, f.file, f.place, f.build
        );
    }
    for k in &report.stale {
        let _ = writeln!(
            out,
            "error[SEC-009]: {} ({} / {}) no longer builds with a secret: delete its entry in {LIST}.",
            k.workflow, k.job, k.step
        );
    }
    if report.ok() {
        let _ = writeln!(
            out,
            "secret-builds: no deploy task or new workflow step builds while it holds a secret \
             ({} known steps left in {LIST})",
            report.known
        );
    }
    out
}

/// Run the check and print it. Returns whether it passed.
pub fn run(root: &Path, args: &Args) -> Result<bool> {
    let report = check(root)?;
    if args.json {
        println!("{}", serde_json::to_string_pretty(&report)?);
    } else {
        print!("{}", render(&report));
    }
    Ok(report.ok())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn finding(code: &'static str, file: &str, place: &str) -> Finding {
        Finding {
            code,
            file: file.into(),
            place: place.into(),
            build: "cargo build".into(),
        }
    }

    #[test]
    fn known_steps_pass_and_stale_ones_fail() {
        let known = vec![
            Known {
                workflow: "w.yml".into(),
                job: "a".into(),
                step: "build".into(),
                issue: "risk/issues/x.md".into(),
            },
            Known {
                workflow: "w.yml".into(),
                job: "a".into(),
                step: "gone".into(),
                issue: "risk/issues/x.md".into(),
            },
        ];
        let report = compare(
            vec![
                finding("SEC-009", "w.yml", "a / build"),
                finding("SEC-008", "standards/tasks/t.toml", "deploy"),
            ],
            &known,
        );
        assert_eq!(report.known, 1);
        assert_eq!(report.findings.len(), 1);
        assert_eq!(report.findings[0].code, "SEC-008");
        assert_eq!(report.stale.len(), 1);
        assert_eq!(report.stale[0].step, "gone");
        assert!(!report.ok());
    }

    #[test]
    fn a_task_finding_is_never_known() {
        let known = vec![Known {
            workflow: "standards/tasks/t.toml".into(),
            job: "deploy".into(),
            step: String::new(),
            issue: String::new(),
        }];
        let report = compare(
            vec![finding("SEC-008", "standards/tasks/t.toml", "deploy")],
            &known,
        );
        assert_eq!(report.findings.len(), 1);
    }
}
