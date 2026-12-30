//! `genai bootstrap`: one-step orchestrator startup check and task plan.

use std::path::Path;
use std::process::ExitCode;

use anyhow::{Context, Result, bail};
use clap::Args as ClapArgs;
use serde::{Deserialize, Serialize};

use genai_model::pacing::{
    DEFAULT_T7, PacingDecision, PacingInput, PacingMode, PacingStatus, WindowStatus,
    conservative_slots, evaluate_pacing,
};
use genai_model::profile::{AgentProfile, detect_vendor};
use genai_model::task_model::{ModelRecommendation, TaskSummary, recommend_worker_model};

use crate::agents_cmd::load_single_profile;
use crate::bootstrap_inventory::{ActiveDraftPr, collect_forge_inventory};
use crate::repo;

/// CLI options for `genai bootstrap`.
#[derive(ClapArgs, Debug)]
pub struct Args {
    /// Vendor profile id (`auto`, `antigravity`, `claude`, ...).
    #[arg(long, default_value = "auto")]
    pub agent: String,
    /// Seven-day utilization in 0.0..=1.0 (requires `--days-to-reset`).
    #[arg(long, requires = "days_to_reset")]
    pub u7: Option<f64>,
    /// Days remaining until the seven-day reset (requires `--u7`).
    #[arg(long, requires = "u7")]
    pub days_to_reset: Option<f64>,
    /// Five-hour utilization in 0.0..=1.0.
    #[arg(long)]
    pub u5: Option<f64>,
    /// Currently working threads (`W`).
    #[arg(long)]
    pub working: Option<usize>,
    /// Run `git fetch github --prune` and `git fetch origin main` before inventorying PRs.
    #[arg(long)]
    pub fetch: bool,
    /// Skip credential and GitHub API checks (local preview only).
    #[arg(long)]
    pub offline: bool,
}

#[derive(Debug, Serialize)]
struct RepoCheck {
    root: String,
    branch: String,
    on_main: bool,
    clean: bool,
    dirty_files: Vec<String>,
    user_name: String,
    user_email: String,
    identity_ok: bool,
    warnings: Vec<String>,
}

#[derive(Debug, Serialize)]
struct AuthCheck {
    method: String,
    authenticated: bool,
    login_command: String,
    note: String,
}

#[derive(Debug, Serialize)]
struct CapacityPlan {
    mode: PacingMode,
    working: usize,
    active_forge_writers: usize,
    forge_writer_cap: usize,
    pr_workers: usize,
    actor_workers: usize,
    pacing: Option<PacingDecision>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
struct ChoreIssue {
    path: String,
    kind: String,
    priority: String,
    #[serde(default)]
    tags: Vec<String>,
    epic: Option<String>,
    order: Option<u64>,
    added: String,
    body: String,
}

#[derive(Debug, Deserialize)]
struct ChorePick {
    issue: ChoreIssue,
    key: String,
    /// The pick's plane (`standards/docs/planes.md`); older chores call it `side`.
    #[serde(alias = "side")]
    plane: String,
    reason: String,
    /// The project's next to-dos, for the same PR; older chores leave it out.
    #[serde(default)]
    batch: Vec<ChoreTogether>,
}

/// A to-do to finish in the same PR as its pick.
#[derive(Debug, Clone, Deserialize, Serialize)]
struct ChoreTogether {
    path: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
struct ChoreTodo {
    path: String,
    line: usize,
    text: String,
}

#[derive(Debug, Deserialize)]
struct NextTaskOutput {
    #[serde(default)]
    picks: Vec<ChorePick>,
    #[serde(default)]
    todos: Vec<ChoreTodo>,
}

#[derive(Debug, Serialize)]
struct RecommendedTask {
    issue: ChoreIssue,
    key: String,
    plane: String,
    selection_reason: String,
    batch: Vec<ChoreTogether>,
    model: ModelRecommendation,
}

#[derive(Debug, Serialize)]
struct BootstrapReport {
    status: String,
    agent: AgentProfile,
    repo: RepoCheck,
    auth: AuthCheck,
    forge_budget: Option<String>,
    active_forge_writers: usize,
    active_draft_prs: Vec<ActiveDraftPr>,
    open_pr_issues: Vec<String>,
    conflicting_projects: Vec<String>,
    hot_files_in_flight: Vec<String>,
    capacity: CapacityPlan,
    next_tasks: Vec<RecommendedTask>,
    next_task_todos: Vec<ChoreTodo>,
}

/// Run `genai bootstrap`.
///
/// # Errors
///
/// Returns an error if vendor detection, profile loading, git inspection, or `chores` fails.
pub fn run(root: &Path, args: &Args, json: bool) -> Result<ExitCode> {
    let vendor_id = resolve_vendor(&args.agent)?;
    let profile = load_single_profile(root, &vendor_id)?;
    let repo_check = inspect_repo(root)?;

    if args.offline {
        return finish_offline(root, args, profile, repo_check, json);
    }

    let Some(token) = repo::github_token(root)? else {
        return finish_needs_login(profile, repo_check, json);
    };

    if args.fetch {
        fetch_remotes(root)?;
    }
    let inventory = collect_forge_inventory(root, &token)?;
    let working = args.working.unwrap_or(inventory.active_forge_writers);
    let (status, capacity) = compute_capacity(
        args,
        &profile,
        working,
        inventory.active_forge_writers,
        inventory.status_override.as_deref(),
    )?;

    let (next_tasks, next_task_todos) = if capacity.pr_workers > 0 {
        pick_tasks(
            root,
            &profile,
            capacity.pr_workers,
            &inventory.open_pr_issues,
            &inventory.conflicting_projects,
        )?
    } else {
        (Vec::new(), Vec::new())
    };

    let report = BootstrapReport {
        status,
        auth: AuthCheck {
            method: profile.capabilities.auth_method.as_str().to_string(),
            authenticated: true,
            login_command: format!("chores creds login --label {}", profile.id),
            note: "GitHub credentials verified via chores creds token (token redacted)."
                .to_string(),
        },
        agent: profile,
        repo: repo_check,
        forge_budget: inventory.forge_budget,
        active_forge_writers: inventory.active_forge_writers,
        active_draft_prs: inventory.active_draft_prs,
        open_pr_issues: inventory.open_pr_issues,
        conflicting_projects: inventory.conflicting_projects,
        hot_files_in_flight: inventory.hot_files_in_flight,
        capacity,
        next_tasks,
        next_task_todos,
    };
    emit_report(&report, json)?;
    Ok(ExitCode::SUCCESS)
}

fn finish_offline(
    root: &Path,
    args: &Args,
    profile: AgentProfile,
    repo_check: RepoCheck,
    json: bool,
) -> Result<ExitCode> {
    let working = args.working.unwrap_or(0);
    let (_, capacity) = compute_capacity(args, &profile, working, 0, Some("offline"))?;
    let (next_tasks, next_task_todos) = if capacity.pr_workers > 0 {
        pick_tasks(root, &profile, capacity.pr_workers, &[], &[])?
    } else {
        (Vec::new(), Vec::new())
    };
    let report = BootstrapReport {
        status: "offline".to_string(),
        auth: AuthCheck {
            method: profile.capabilities.auth_method.as_str().to_string(),
            authenticated: false,
            login_command: format!("chores creds login --label {}", profile.id),
            note: "Skipped credential and GitHub API checks (--offline).".to_string(),
        },
        agent: profile,
        repo: repo_check,
        forge_budget: None,
        active_forge_writers: 0,
        active_draft_prs: Vec::new(),
        open_pr_issues: Vec::new(),
        conflicting_projects: Vec::new(),
        hot_files_in_flight: Vec::new(),
        capacity,
        next_tasks,
        next_task_todos,
    };
    emit_report(&report, json)?;
    Ok(ExitCode::SUCCESS)
}

fn finish_needs_login(
    profile: AgentProfile,
    repo_check: RepoCheck,
    json: bool,
) -> Result<ExitCode> {
    emit_report(&needs_login_report(profile, repo_check), json)?;
    Ok(ExitCode::SUCCESS)
}

fn needs_login_report(profile: AgentProfile, repo_check: RepoCheck) -> BootstrapReport {
    let login_cmd = format!("chores creds login --label {}", profile.id);
    let capacity = CapacityPlan {
        mode: PacingMode::Conservative,
        working: 0,
        active_forge_writers: 0,
        forge_writer_cap: profile.capabilities.forge_writer_cap,
        pr_workers: 0,
        actor_workers: 0,
        pacing: None,
    };
    BootstrapReport {
        status: "needs_login".to_string(),
        auth: AuthCheck {
            method: profile.capabilities.auth_method.as_str().to_string(),
            authenticated: false,
            login_command: login_cmd.clone(),
            note: format!(
                "No active github.com token. Run `{login_cmd}` and approve the secret management URL before spawning workers."
            ),
        },
        agent: profile,
        repo: repo_check,
        forge_budget: None,
        active_forge_writers: 0,
        active_draft_prs: Vec::new(),
        open_pr_issues: Vec::new(),
        conflicting_projects: Vec::new(),
        hot_files_in_flight: Vec::new(),
        capacity,
        next_tasks: Vec::new(),
        next_task_todos: Vec::new(),
    }
}

fn resolve_vendor(requested: &str) -> Result<String> {
    if requested != "auto" {
        return Ok(requested.to_string());
    }
    let antigravity_present =
        Path::new("/home/antigravity").exists() || Path::new("/opt/antigravity").exists();
    let claude_present = Path::new("/mnt/project-files").exists()
        || std::env::var_os("CLAUDECODE").is_some_and(|v| !v.is_empty());
    detect_vendor(antigravity_present, claude_present)
        .map(str::to_string)
        .ok_or_else(|| {
            anyhow::anyhow!(
                "could not auto-detect vendor; pass --agent antigravity or --agent claude"
            )
        })
}

fn inspect_repo(root: &Path) -> Result<RepoCheck> {
    let branch_out = repo::git(root, &["branch", "--show-current"])?;
    let branch = String::from_utf8_lossy(&branch_out.stdout)
        .trim()
        .to_string();
    let on_main = branch == "main";

    let status_out = repo::git(root, &["status", "--porcelain"])?;
    let dirty_files: Vec<String> = String::from_utf8_lossy(&status_out.stdout)
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(str::to_string)
        .collect();
    let clean = dirty_files.is_empty();

    let name_out = repo::git(root, &["config", "user.name"])?;
    let email_out = repo::git(root, &["config", "user.email"])?;
    let user_name = String::from_utf8_lossy(&name_out.stdout).trim().to_string();
    let user_email = String::from_utf8_lossy(&email_out.stdout)
        .trim()
        .to_string();
    let identity_ok = user_name == "jimhillr-agt" && user_email == "agt@jimhillr.com";

    let mut warnings = Vec::new();
    if !on_main {
        warnings.push(format!("checkout is on branch {branch:?}, not main"));
    }
    if !clean {
        warnings.push(format!(
            "working tree has {} uncommitted entry(ies)",
            dirty_files.len()
        ));
    }
    if !identity_ok {
        warnings.push(format!(
            "git identity is {user_name:?} <{user_email}>; expected \"jimhillr-agt\" <agt@jimhillr.com>"
        ));
    }

    Ok(RepoCheck {
        root: root.display().to_string(),
        branch,
        on_main,
        clean,
        dirty_files,
        user_name,
        user_email,
        identity_ok,
        warnings,
    })
}

fn fetch_remotes(root: &Path) -> Result<()> {
    let has_github = repo::git(root, &["remote", "get-url", "github"])?
        .status
        .success();
    let first = if has_github {
        repo::git(root, &["fetch", "github", "--prune"])?
    } else {
        repo::git(root, &["fetch", "origin", "--prune"])?
    };
    if !first.status.success() {
        bail!(
            "git fetch failed: {}",
            String::from_utf8_lossy(&first.stderr).trim()
        );
    }
    let main_out = repo::git(root, &["fetch", "origin", "main"])?;
    if !main_out.status.success() {
        bail!(
            "git fetch origin main failed: {}",
            String::from_utf8_lossy(&main_out.stderr).trim()
        );
    }
    Ok(())
}

fn compute_capacity(
    args: &Args,
    profile: &AgentProfile,
    working: usize,
    active_forge_writers: usize,
    status_override: Option<&str>,
) -> Result<(String, CapacityPlan)> {
    let cap = profile.capabilities.forge_writer_cap;
    if matches!(status_override, Some("stopped" | "rate_limited")) {
        return Ok((
            status_override.unwrap_or("stopped").to_string(),
            CapacityPlan {
                mode: PacingMode::Conservative,
                working,
                active_forge_writers,
                forge_writer_cap: cap,
                pr_workers: 0,
                actor_workers: 0,
                pacing: None,
            },
        ));
    }

    if let (Some(u7), Some(days)) = (args.u7, args.days_to_reset) {
        return six_day_capacity(
            (u7, days, args.u5),
            profile,
            working,
            active_forge_writers,
            status_override,
        );
    }

    let pr_workers = conservative_slots(cap, active_forge_writers, working);
    let plan = CapacityPlan {
        mode: PacingMode::Conservative,
        working,
        active_forge_writers,
        forge_writer_cap: cap,
        pr_workers,
        actor_workers: 0,
        pacing: None,
    };
    Ok((status_override.unwrap_or("ready").to_string(), plan))
}

fn six_day_capacity(
    windows: (f64, f64, Option<f64>),
    profile: &AgentProfile,
    working: usize,
    active_forge_writers: usize,
    status_override: Option<&str>,
) -> Result<(String, CapacityPlan)> {
    let (u7, days, u5) = windows;
    let cap = profile.capabilities.forge_writer_cap;
    let decision = evaluate_pacing(&PacingInput {
        u7,
        days_to_reset: days,
        u5,
        five_hour_status: WindowStatus::Allowed,
        seven_day_status: WindowStatus::Allowed,
        is_using_overage: false,
        working,
        t7: DEFAULT_T7,
        active_forge_writers,
        forge_writer_cap: cap,
        actor_overflow_cap: profile.capabilities.actor_overflow_cap,
    })?;
    let status = match status_override {
        Some(s) => s.to_string(),
        None => match decision.status {
            PacingStatus::Stop => "stopped",
            PacingStatus::Hold5h => "hold_5h",
            PacingStatus::Ahead => "ahead",
            PacingStatus::Behind => "ready",
        }
        .to_string(),
    };
    let plan = CapacityPlan {
        mode: PacingMode::SixDayPacing,
        working,
        active_forge_writers,
        forge_writer_cap: cap,
        pr_workers: decision.pr_workers,
        actor_workers: decision.actor_workers,
        pacing: Some(decision),
    };
    Ok((status, plan))
}

fn pick_tasks(
    root: &Path,
    profile: &AgentProfile,
    count: usize,
    skips: &[String],
    excludes: &[String],
) -> Result<(Vec<RecommendedTask>, Vec<ChoreTodo>)> {
    let cmd_args = next_task_args(count, skips, excludes);
    let arg_refs: Vec<&str> = cmd_args.iter().map(String::as_str).collect();
    let out = repo::run_chores(root, &arg_refs)?;
    if !out.status.success() {
        bail!(
            "chores next-task failed: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        );
    }
    recommend_tasks(&out.stdout, profile)
}

/// Arguments for `chores next-task`, skipping issues already in open PRs and
/// excluding projects other threads are working on.
fn next_task_args(count: usize, skips: &[String], excludes: &[String]) -> Vec<String> {
    let mut cmd_args: Vec<String> = vec![
        "next-task".to_string(),
        "--json".to_string(),
        "--count".to_string(),
        count.to_string(),
    ];
    for skip in skips {
        cmd_args.push("--skip".to_string());
        cmd_args.push(skip.clone());
    }
    for ex in excludes {
        cmd_args.push("--exclude".to_string());
        cmd_args.push(ex.clone());
    }
    if !excludes.is_empty() {
        cmd_args.push("--working".to_string());
        cmd_args.push(excludes.join(","));
    }
    cmd_args
}

/// Turn `chores next-task --json` output into tasks, each with a worker model.
fn recommend_tasks(
    stdout: &[u8],
    profile: &AgentProfile,
) -> Result<(Vec<RecommendedTask>, Vec<ChoreTodo>)> {
    let parsed: NextTaskOutput =
        serde_json::from_slice(stdout).context("parsing chores next-task JSON")?;
    let tasks = parsed
        .picks
        .into_iter()
        .map(|p| {
            let project = issue_project(&p.issue.path);
            let summary = TaskSummary {
                path: p.issue.path.clone(),
                kind: p.issue.kind.clone(),
                priority: p.issue.priority.clone(),
                project,
                tags: p.issue.tags.clone(),
                epic: p.issue.epic.clone(),
                body: p.issue.body.clone(),
            };
            let model = recommend_worker_model(&summary, profile);
            RecommendedTask {
                issue: p.issue,
                key: p.key,
                plane: p.plane,
                selection_reason: p.reason,
                batch: p.batch,
                model,
            }
        })
        .collect();
    Ok((tasks, parsed.todos))
}

fn issue_project(path: &str) -> Option<String> {
    if path.starts_with("issues/") {
        None
    } else {
        path.split('/').next().map(str::to_string)
    }
}

fn emit_report(report: &BootstrapReport, json: bool) -> Result<()> {
    if json {
        println!("{}", serde_json::to_string_pretty(report)?);
    } else {
        print!("{}", render_text(report));
    }
    Ok(())
}

/// The human-readable bootstrap summary, one line per check.
fn render_text(report: &BootstrapReport) -> String {
    let mut lines = vec![
        format!(
            "status: {} | agent: {} ({})",
            report.status, report.agent.id, report.agent.display_name
        ),
        format!(
            "repo: branch={} on_main={} clean={} identity={} <{}> (ok={})",
            report.repo.branch,
            report.repo.on_main,
            report.repo.clean,
            report.repo.user_name,
            report.repo.user_email,
            report.repo.identity_ok
        ),
    ];
    for w in &report.repo.warnings {
        lines.push(format!("  warning: {w}"));
    }
    lines.push(format!(
        "auth: authenticated={} | {}",
        report.auth.authenticated, report.auth.note
    ));
    if !report.auth.authenticated && report.status == "needs_login" {
        lines.push(format!("next: run `{}`", report.auth.login_command));
    }
    if let Some(budget) = &report.forge_budget {
        lines.push(format!("forge_budget: {budget}"));
    }
    lines.push(format!(
        "capacity: mode={:?} active_forge_writers={}/{} working={} -> pr_workers={}, actor_workers={}",
        report.capacity.mode,
        report.capacity.active_forge_writers,
        report.capacity.forge_writer_cap,
        report.capacity.working,
        report.capacity.pr_workers,
        report.capacity.actor_workers
    ));
    inventory_and_task_lines(report, &mut lines);
    let mut text = lines.join("\n");
    text.push('\n');
    text
}

fn inventory_and_task_lines(report: &BootstrapReport, lines: &mut Vec<String>) {
    if !report.conflicting_projects.is_empty() {
        lines.push(format!(
            "excluding projects: {}",
            report.conflicting_projects.join(", ")
        ));
    }
    if !report.hot_files_in_flight.is_empty() {
        lines.push(format!(
            "hot files in flight: {}",
            report.hot_files_in_flight.join(", ")
        ));
    }
    if !report.open_pr_issues.is_empty() {
        lines.push(format!(
            "skipping open-PR issues: {}",
            report.open_pr_issues.join(", ")
        ));
    }
    for (idx, t) in report.next_tasks.iter().enumerate() {
        lines.push(format!(
            "task {}: {} [{} {} | {}] -> model={} ({})",
            idx + 1,
            t.issue.path,
            t.issue.priority,
            t.issue.kind,
            t.plane,
            t.model.model,
            t.model.reason
        ));
        for also in &t.batch {
            lines.push(format!("  same PR: {}", also.path));
        }
    }
}

#[cfg(test)]
#[path = "bootstrap_cmd_tests.rs"]
mod tests;
