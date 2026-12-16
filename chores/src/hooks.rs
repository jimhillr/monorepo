//! `chores hooks`: unified check runner for `lefthook` (`pre-commit`,
//! `pre-push`) and CI (`ci`) so local hooks, GitHub Actions, and GitLab CI
//! execute the exact same verification pipeline from one compiled binary
//! (forge decision 0009, QUAL-404).
//!
//! Runs:
//! 1. Secret scan (`secrets-check.sh`, SEC-001)
//! 2. Dependency audit on changed lockfiles (`deps-check.sh`, warnings only)
//! 3. Workflow audit on changed workflows (`workflows-check.sh`, warnings only)
//! 4. Repo audit (`mise run --quiet //:audit` with `COST_PROJECTS` & `RESOURCES_BASE`)
//! 5. In-process license audit (`chores licenses`) when lockfiles or `licenses.toml` changed
//! 6. In-process Agent Skills validation (`chores skills`) when `.agents/` or `.claude/` changed
//! 7. Per-project `mise run ci` for each affected project
//! 8. In-process quality ratchet (`chores quality --check`) for each affected Rust project

use std::collections::BTreeSet;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use anyhow::{Context, Result, bail};
use clap::ValueEnum;

use crate::{licenses, quality, skills};

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum Stage {
    PreCommit,
    PrePush,
    Ci,
}

impl Stage {
    fn as_str(self) -> &'static str {
        match self {
            Stage::PreCommit => "pre-commit",
            Stage::PrePush => "pre-push",
            Stage::Ci => "ci",
        }
    }
}

#[derive(Debug, clap::Args)]
pub struct Args {
    /// Which stage to run: `pre-commit`, `pre-push`, or `ci`.
    pub stage: Stage,
    /// Base git ref for `pre-push` and `ci` (defaults to `AFFECTED_BASE` or
    /// `origin/main`). Pass an empty string in `ci` to check every project.
    #[arg(long)]
    pub base: Option<String>,
}

/// Returns `true` when any changed path is a Cargo/npm lockfile or license
/// policy file.
#[must_use]
pub fn touches_licenses(changed: &[String]) -> bool {
    changed.iter().any(|p| {
        let name = p.rsplit('/').next().unwrap_or(p);
        matches!(name, "Cargo.lock" | "package-lock.json" | "licenses.toml")
    })
}

/// Returns `true` when any changed path affects `.agents/` or `.claude/`
/// skills.
#[must_use]
pub fn touches_skills(changed: &[String]) -> bool {
    changed
        .iter()
        .any(|p| p.starts_with(".agents/") || p.starts_with(".claude/"))
}

/// Runs `chores hooks`, returning `true` if all required checks passed.
pub fn run(root: &Path, args: &Args) -> Result<bool> {
    let stage = args.stage;
    if !command_exists("mise") {
        eprintln!("hooks: mise is not installed, so the CI checks can't run.");
        eprintln!("hooks: Install it (https://mise.jdx.dev/getting-started.html) and try again.");
        return Ok(false);
    }

    let base = args
        .base
        .clone()
        .or_else(|| std::env::var("AFFECTED_BASE").ok())
        .unwrap_or_else(|| "origin/main".to_string());

    let (changed, projects, tree, secrets_args, resources_base) = match stage {
        Stage::PreCommit => {
            let changed = if git_ok(root, &["rev-parse", "-q", "--verify", "MERGE_HEAD"]) {
                eprintln!("hooks: merge in progress; checking changes against MERGE_HEAD");
                git_lines(root, &["diff", "--name-only", "MERGE_HEAD"])?
            } else {
                git_lines(root, &["diff", "--name-only", "HEAD"])?
            };
            let projects = affected_projects(root, &changed, false)?;
            let tree = if git_ok(root, &["diff", "--quiet"]) {
                git_stdout(root, &["write-tree"]).ok()
            } else {
                None
            };
            (
                changed,
                projects,
                tree,
                vec!["staged".to_string()],
                String::new(),
            )
        }
        Stage::PrePush => {
            if base == "origin/main" && !git_ok(root, &["fetch", "--quiet", "origin", "main"]) {
                eprintln!("hooks: couldn't fetch origin/main; using the local copy");
            }
            if !git_ok(root, &["merge-base", &base, "HEAD"])
                && git_stdout(root, &["rev-parse", "--is-shallow-repository"])
                    .map(|s| s.trim() == "true")
                    .unwrap_or(false)
            {
                eprintln!("hooks: shallow clone; fetching full history to find the merge base");
                let _ = git_ok(root, &["fetch", "--quiet", "--unshallow", "origin"]);
            }
            let changed = git_diff_range(root, &base)?;
            let projects = affected_projects(root, &changed, false)?;
            let tree = git_stdout(root, &["rev-parse", "HEAD^{tree}"]).ok();
            (
                changed,
                projects,
                tree,
                vec!["range".to_string(), base.clone()],
                base.clone(),
            )
        }
        Stage::Ci => {
            let (changed, secrets_args, resources_base) = if base.is_empty() {
                (Vec::new(), vec!["history".to_string()], String::new())
            } else {
                (
                    git_diff_range(root, &base)?,
                    vec!["range".to_string(), base.clone()],
                    base.clone(),
                )
            };
            let projects = if base.is_empty() {
                affected_all(root)?
            } else {
                affected_projects(root, &changed, false)?
            };
            (changed, projects, None, secrets_args, resources_base)
        }
    };

    eprintln!(
        "hooks: {}: {} project(s): {}",
        stage.as_str(),
        projects.len(),
        if projects.is_empty() {
            "none".to_string()
        } else {
            projects.join(" ")
        }
    );

    let mut failed: Vec<String> = Vec::new();
    let mut skipped: Vec<String> = Vec::new();

    // 1. SEC-001: secret scan (before clearing GIT_* hook env vars).
    eprintln!("hooks: scanning for secrets ({})", secrets_args.join(" "));
    if !run_script(
        root,
        "standards/scripts/secrets-check.sh",
        &secrets_args,
        None,
    )? {
        failed.push("secrets".to_string());
    }

    // 2 & 3. SEC-003/004/005: warnings only on changed lockfiles and workflows.
    let changed_stdin = changed.join("\n");
    let _ = run_script(
        root,
        "standards/scripts/deps-check.sh",
        &["--files".to_string()],
        Some(&changed_stdin),
    );
    let _ = run_script(
        root,
        "standards/scripts/workflows-check.sh",
        &["--files".to_string()],
        Some(&changed_stdin),
    );

    // Clear git's local hook env vars so child tests using temp git repos
    // don't inherit GIT_DIR / GIT_INDEX_FILE.
    let local_git_vars = git_lines(root, &["rev-parse", "--local-env-vars"]).unwrap_or_default();

    // Build trusted mise env for child commands.
    let trusted_paths = match std::env::var("MISE_TRUSTED_CONFIG_PATHS") {
        Ok(existing) if !existing.is_empty() => format!("{}:{existing}", root.display()),
        _ => root.display().to_string(),
    };

    // 4. Repo audit (COST-*, THR-*, RES-001, etc.).
    eprintln!("hooks: running //:audit");
    let cost_projects = if stage == Stage::Ci && base.is_empty() {
        affected_all(root)?.join(",")
    } else {
        affected_projects(root, &changed, true)?.join(",")
    };
    let mut audit_cmd = Command::new("mise");
    audit_cmd
        .current_dir(root)
        .args(["run", "--quiet", "//:audit"])
        .env("MISE_YES", "1")
        .env("MISE_TRUSTED_CONFIG_PATHS", &trusted_paths)
        .env("COST_PROJECTS", &cost_projects)
        .env("RESOURCES_BASE", &resources_base);
    for var in &local_git_vars {
        audit_cmd.env_remove(var);
    }
    if !audit_cmd
        .status()
        .context("running mise run //:audit")?
        .success()
    {
        failed.push("//:audit".to_string());
    }

    // 5. In-process license audit when lockfiles or licenses.toml changed.
    if touches_licenses(&changed) {
        eprintln!("hooks: running chores licenses (lockfile or policy changed)");
        let lic_args = licenses::Args {
            offline: false,
            base: (!base.is_empty() && stage != Stage::PreCommit).then_some(base.clone()),
            json: false,
            summary: false,
            notices: None,
            lockfiles: Vec::new(),
        };
        if !licenses::run(root, &lic_args)? {
            failed.push("licenses".to_string());
        }
    }

    // 6. In-process Agent Skills validation when skills changed.
    if touches_skills(&changed) {
        eprintln!("hooks: running chores skills (.agents/.claude changed)");
        if !skills::run(root)? {
            failed.push("skills".to_string());
        }
    }

    // 7 & 8. Per-project `mise run ci` + in-process `chores quality --check`.
    let cache_dir = git_path(root, "ci-hooks")?;
    let cached_projects = if stage == Stage::PrePush {
        tree.as_deref()
            .map(|t| read_cache(&cache_dir.join(t)))
            .unwrap_or_default()
    } else {
        BTreeSet::new()
    };

    for project in &projects {
        if stage == Stage::PrePush && cached_projects.contains(project) {
            eprintln!("hooks: {project}: ci already passed for this tree in pre-commit, skipping");
            continue;
        }
        let proj_dir = root.join(project);
        if stage != Stage::Ci
            && let Err(why) = check_tools(&proj_dir, &trusted_paths, &local_git_vars)
        {
            eprintln!("hooks: {project}: not checked here, PR CI checks it: {why}");
            skipped.push(project.clone());
            continue;
        }
        eprintln!("hooks: {project}: mise run ci");
        if !run_project_ci(&proj_dir, stage, &trusted_paths, &local_git_vars)? {
            failed.push(project.clone());
            continue;
        }
        if proj_dir.join("Cargo.toml").is_file() && proj_dir.join("docs/quality.toml").is_file() {
            eprintln!("hooks: {project}: chores quality --check");
            let opts = quality::Options {
                projects: vec![project.clone()],
                mode: quality::Mode::Check,
                accept_rise: false,
                date: None,
                base: None,
            };
            if !quality::run(root, &opts)? {
                failed.push(format!("{project}:quality"));
                continue;
            }
        }
        if stage != Stage::Ci
            && let Some(t) = tree.as_deref()
        {
            let _ = append_cache(&cache_dir, t, project);
        }
    }

    if !failed.is_empty() {
        eprintln!("hooks: FAILED: {}", failed.join(" "));
        eprintln!("hooks: Fix them (mise run fix helps with format and lint) and try again.");
        return Ok(false);
    }
    if !skipped.is_empty() {
        eprintln!(
            "hooks: not checked here (tools missing), PR CI checks them: {}",
            skipped.join(" ")
        );
        eprintln!("hooks: Say so in the PR.");
    }
    eprintln!("hooks: {}: all checks passed", stage.as_str());
    Ok(true)
}

fn command_exists(name: &str) -> bool {
    Command::new(name)
        .arg("--version")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
}

fn git_ok(root: &Path, args: &[&str]) -> bool {
    Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
}

fn git_stdout(root: &Path, args: &[&str]) -> Result<String> {
    let out = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .output()
        .with_context(|| format!("running git {}", args.join(" ")))?;
    if !out.status.success() {
        bail!(
            "git {} failed: {}",
            args.join(" "),
            String::from_utf8_lossy(&out.stderr).trim()
        );
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

fn git_lines(root: &Path, args: &[&str]) -> Result<Vec<String>> {
    let out = git_stdout(root, args)?;
    Ok(out
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(ToString::to_string)
        .collect())
}

fn git_diff_range(root: &Path, base: &str) -> Result<Vec<String>> {
    let range = format!("{base}...HEAD");
    git_lines(root, &["diff", "--name-only", &range])
        .or_else(|_| git_lines(root, &["diff", "--name-only", base]))
}

fn git_path(root: &Path, sub: &str) -> Result<PathBuf> {
    let rel = git_stdout(root, &["rev-parse", "--git-path", sub])?;
    let p = PathBuf::from(rel);
    Ok(if p.is_absolute() { p } else { root.join(p) })
}

fn affected_projects(root: &Path, changed: &[String], with_docs: bool) -> Result<Vec<String>> {
    let mut args = vec!["standards/scripts/affected.sh", "--changed-only"];
    if with_docs {
        args.push("--with-docs");
    }
    args.push("--files");
    let mut child = Command::new("bash")
        .current_dir(root)
        .args(&args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .context("running affected.sh")?;
    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(changed.join("\n").as_bytes());
    }
    let out = child.wait_with_output()?;
    if !out.status.success() {
        bail!("affected.sh failed");
    }
    let list: Vec<String> =
        serde_json::from_slice(&out.stdout).context("parsing affected.sh JSON output")?;
    Ok(list)
}

fn affected_all(root: &Path) -> Result<Vec<String>> {
    let out = Command::new("bash")
        .current_dir(root)
        .arg("standards/scripts/affected.sh")
        .output()
        .context("running affected.sh")?;
    if !out.status.success() {
        bail!("affected.sh failed");
    }
    let list: Vec<String> =
        serde_json::from_slice(&out.stdout).context("parsing affected.sh JSON output")?;
    Ok(list)
}

fn run_script(
    root: &Path,
    script: &str,
    args: &[String],
    stdin_data: Option<&str>,
) -> Result<bool> {
    let mut cmd = Command::new("bash");
    cmd.current_dir(root).arg(script).args(args);
    if stdin_data.is_some() {
        cmd.stdin(Stdio::piped());
    }
    let mut child = cmd.spawn().with_context(|| format!("running {script}"))?;
    if let (Some(data), Some(mut stdin)) = (stdin_data, child.stdin.take()) {
        let _ = stdin.write_all(data.as_bytes());
    }
    Ok(child.wait()?.success())
}

fn check_tools(
    proj_dir: &Path,
    trusted_paths: &str,
    clear_vars: &[String],
) -> std::result::Result<(), String> {
    let mut info = Command::new("mise");
    info.current_dir(proj_dir)
        .args(["tasks", "info", "ci:check-tools"])
        .env("MISE_YES", "1")
        .env("MISE_TRUSTED_CONFIG_PATHS", trusted_paths)
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    for var in clear_vars {
        info.env_remove(var);
    }
    if !info.status().is_ok_and(|s| s.success()) {
        return Ok(());
    }
    let mut run = Command::new("mise");
    run.current_dir(proj_dir)
        .args(["run", "--quiet", "ci:check-tools"])
        .env("MISE_YES", "1")
        .env("MISE_TRUSTED_CONFIG_PATHS", trusted_paths)
        .env("MISE_OFFLINE", "1")
        .env("MISE_TASK_RUN_AUTO_INSTALL", "false");
    for var in clear_vars {
        run.env_remove(var);
    }
    let out = run.output().map_err(|e| e.to_string())?;
    if out.status.success() {
        Ok(())
    } else {
        let msg = format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        let trimmed = msg.trim();
        Err(if trimmed.is_empty() {
            "ci:check-tools failed".to_string()
        } else {
            trimmed.to_string()
        })
    }
}

fn run_project_ci(
    proj_dir: &Path,
    stage: Stage,
    trusted_paths: &str,
    clear_vars: &[String],
) -> Result<bool> {
    let make_mise = |args: &[&str], offline: bool, no_auto: bool| {
        let mut cmd = Command::new("mise");
        cmd.current_dir(proj_dir)
            .args(args)
            .env("MISE_YES", "1")
            .env("MISE_TRUSTED_CONFIG_PATHS", trusted_paths);
        if offline {
            cmd.env("MISE_OFFLINE", "1");
        }
        if no_auto {
            cmd.env("MISE_TASK_RUN_AUTO_INSTALL", "false");
        }
        for var in clear_vars {
            cmd.env_remove(var);
        }
        cmd
    };

    if make_mise(&["install", "--quiet"], false, false)
        .status()?
        .success()
    {
        return Ok(make_mise(&["run", "ci"], false, false).status()?.success());
    }
    if stage == Stage::Ci {
        return Ok(false);
    }
    eprintln!(
        "hooks: {}: tool install failed, retrying with MISE_OFFLINE=1",
        proj_dir.display()
    );
    if make_mise(&["install", "--quiet"], true, false)
        .status()?
        .success()
    {
        return Ok(make_mise(&["run", "ci"], false, false).status()?.success());
    }
    eprintln!(
        "hooks: {}: tools still not installed; running ci with tools on PATH",
        proj_dir.display()
    );
    Ok(make_mise(&["run", "ci"], true, true).status()?.success())
}

fn read_cache(path: &Path) -> BTreeSet<String> {
    fs::read_to_string(path)
        .map(|s| s.lines().map(ToString::to_string).collect())
        .unwrap_or_default()
}

fn append_cache(cache_dir: &Path, tree: &str, project: &str) -> Result<()> {
    fs::create_dir_all(cache_dir)?;
    let mut f = OpenOptions::new()
        .create(true)
        .append(true)
        .open(cache_dir.join(tree))?;
    writeln!(f, "{project}")?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_license_and_skill_changes() {
        assert!(touches_licenses(&["forge/merger/Cargo.lock".to_string()]));
        assert!(touches_licenses(&["standards/licenses.toml".to_string()]));
        assert!(touches_licenses(&["web/package-lock.json".to_string()]));
        assert!(!touches_licenses(&["forge/merger/src/lib.rs".to_string()]));

        assert!(touches_skills(&[
            ".agents/skills/code-review/SKILL.md".to_string()
        ]));
        assert!(touches_skills(&[".claude/skills".to_string()]));
        assert!(!touches_skills(&["AGENTS.md".to_string()]));
    }
}
