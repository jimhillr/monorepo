//! The secrets-history step (SEC-001): gitleaks over every commit on every
//! branch and tag, with the rules and ignores `main` has, as
//! `standards/scripts/secrets-check.sh history` runs it.
//!
//! gitleaks reads history by starting `git log -p`, and the image has no git.
//! So the step writes that patch itself ([`crate::history`]) and gives
//! gitleaks a `PATH` whose only program is `git`, a link to this binary, which
//! prints the patch ([`as_git`]).
//!
//! gitleaks counts a git that failed as a clean scan, so the step passes only
//! when gitleaks says it scanned exactly the commits the patch holds. Findings
//! are redacted: a rule, a file, a line and a commit, never the secret.

use std::io::{BufWriter, Write as _};
use std::path::Path;
use std::process::ExitCode;

use gix::ObjectId;
use operate_job_runner::problems::FOUND;
use serde::Deserialize;

use crate::history;

/// Where the image keeps gitleaks (`Dockerfile`).
pub const PROGRAM: &str = "/gitleaks";

/// The name gitleaks starts git by.
pub const GIT: &str = "git";

const CONFIG: &str = ".gitleaks.toml";
const IGNORE: &str = ".gitleaksignore";
const PATCH: &str = "history.patch";
const REPORT: &str = "report.json";

/// What the scan said.
#[derive(Debug, PartialEq, Eq)]
pub struct Said {
    pub exit_code: i32,
    pub log: String,
    /// `<rule> in <file> at <commit>` for each finding, once.
    pub found: Vec<String>,
}

/// A finding in gitleaks' JSON report. The secret and the line it is on are
/// in there redacted, and aren't read.
#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Finding {
    #[serde(rename = "RuleID")]
    rule: String,
    file: String,
    commit: String,
}

/// Scans everything `repo` holds with the rules in the commit `id`, working
/// under `dir`. `git` is the program gitleaks gets as `git`: this one, outside
/// of tests.
///
/// # Errors
///
/// When history can't be read, the commit has no rules, or `program` can't
/// run or didn't scan every commit. None of these is a scan that passed.
#[expect(
    clippy::disallowed_types,
    clippy::disallowed_methods,
    reason = "runs the image's own gitleaks binary, fixed arguments, over the run's folder"
)]
pub fn run(
    repo: &gix::Repository,
    id: ObjectId,
    dir: &Path,
    (program, git): (&Path, &Path),
) -> Result<Said, String> {
    let commits = write_out(repo, id, dir, git)?;
    let out = std::process::Command::new(program)
        .args(["git", "--no-banner", "--no-color", "--verbose", "--redact"])
        .args(["--config", CONFIG, "--gitleaks-ignore-path", IGNORE])
        .args(["--report-format", "json", "--report-path", REPORT])
        .args(["--exit-code", &FOUND.to_string(), "."])
        .env_clear()
        .env("PATH", dir.join("bin"))
        .current_dir(dir)
        .output()
        .map_err(|e| format!("starting {}: {e}", program.display()))?;
    let exit_code = out.status.code().ok_or("it was killed")?;
    let said = String::from_utf8_lossy(&out.stderr);
    let mut log = format!("gitleaks on {commits} commit(s) that added lines (SEC-001)\n");
    log.push_str(&String::from_utf8_lossy(&out.stdout));
    log.push_str(&said);
    if exit_code != 0 && exit_code != FOUND {
        return Err(format!("gitleaks exited with {exit_code}\n{log}"));
    }
    if scanned(&said) != Some(commits) {
        return Err(format!("gitleaks didn't scan all {commits} commits\n{log}"));
    }
    let report = std::fs::read(dir.join(REPORT)).map_err(|e| format!("reading its report: {e}"))?;
    let found = findings(&report)?;
    if found.is_empty() != (exit_code == 0) {
        return Err(format!(
            "gitleaks' report and its exit code disagree\n{log}"
        ));
    }
    Ok(Said {
        exit_code,
        log,
        found,
    })
}

/// How many commits gitleaks says it scanned.
fn scanned(log: &str) -> Option<usize> {
    let line = log.lines().find(|l| l.ends_with(" commits scanned."))?;
    line.split(' ').rev().nth(2)?.parse().ok()
}

/// Each finding by its rule, file and commit.
fn findings(report: &[u8]) -> Result<Vec<String>, String> {
    let all: Vec<Finding> =
        serde_json::from_slice(report).map_err(|e| format!("its report can't be read: {e}"))?;
    let mut found: Vec<String> = all
        .iter()
        .map(|f| {
            let commit: String = f.commit.chars().take(9).collect();
            format!("{} in {} at {commit}", f.rule, f.file)
        })
        .collect();
    found.sort();
    found.dedup();
    Ok(found)
}

/// Writes the rules, the patch and the stand-in git under `dir`. Answers how
/// many commits the patch holds.
#[expect(
    clippy::disallowed_methods,
    clippy::disallowed_types,
    reason = "writes the scan's input into the run's own folder under /tmp/runs"
)]
fn write_out(
    repo: &gix::Repository,
    id: ObjectId,
    dir: &Path,
    git: &Path,
) -> Result<usize, String> {
    std::fs::create_dir_all(dir.join("bin")).map_err(|e| format!("making a folder: {e}"))?;
    let tree = repo
        .find_commit(id)
        .map_err(|e| format!("reading {id}: {e}"))?
        .tree()
        .map_err(|e| format!("reading {id}: {e}"))?;
    for path in [CONFIG, IGNORE] {
        let entry = tree
            .lookup_entry_by_path(path)
            .map_err(|e| format!("reading {path}: {e}"))?
            .ok_or_else(|| format!("{id} has no {path}"))?;
        let file = entry.object().map_err(|e| format!("reading {path}: {e}"))?;
        std::fs::write(dir.join(path), &file.data).map_err(|e| format!("writing {path}: {e}"))?;
    }
    std::os::unix::fs::symlink(git, dir.join("bin").join(GIT))
        .map_err(|e| format!("linking git: {e}"))?;
    let patch = std::fs::File::create(dir.join(PATCH)).map_err(|e| format!("writing: {e}"))?;
    match history::write(repo, &mut BufWriter::new(patch))? {
        0 => Err("found no commits to scan".to_string()),
        commits => Ok(commits),
    }
}

/// This program started as `git`, by gitleaks: `git -C <folder> log ...`
/// prints the folder's patch, and nothing else is answered. Says why on
/// stderr, which gitleaks takes for a failed scan.
#[expect(
    clippy::disallowed_types,
    reason = "reads the patch the step wrote in the run's own folder"
)]
pub fn as_git(args: &[&str]) -> ExitCode {
    let ["-C", dir, "log", ..] = args else {
        return ExitCode::FAILURE;
    };
    let mut out = std::io::stdout().lock();
    let copied = std::fs::File::open(Path::new(dir).join(PATCH))
        .and_then(|mut patch| std::io::copy(&mut patch, &mut out))
        .and_then(|_| out.flush());
    match copied {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("job-runner: printing the history: {e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests;
