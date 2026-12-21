//! `chores schedules`: the inventory of every scheduled process the repo
//! runs or relies on, built from the files that define them, never from a
//! hand-kept list (Jim, 2026-12-01: no hidden crons; every scheduled
//! process is visible to Jim and documented in the repo).
//!
//!   SCH-001  Every agent scheduled task doc in `standards/docs/scheduled-tasks/`
//!            has front matter with `name`, `runner`, `schedule`, `timezone`
//!            and `state` (`live` or `off`); a `live` one names its `trigger`.
//!   SCH-002  With `--live`, an export of the agent vendor's scheduled tasks
//!            matches the docs: every enabled recurring task has a doc that
//!            names its trigger, is `live` and has the same schedule, and
//!            every `live` doc has an enabled task.
//!   SCH-003  With `--live-workers`, an export of the crons Cloudflare runs
//!            matches the `wrangler.toml` crons: a cron with no definition
//!            is an error, a defined cron that doesn't run is shown `off`.
//!   SCH-004  No file defines a schedule this command can't read (a
//!            `wrangler.json(c)` cron, a GitLab pipeline schedule job),
//!            or a Worker whose code sets Durable Object alarms with no
//!            `alarms.toml` beside its `wrangler.toml`.
//!
//! The rules and the doc format are in
//! `standards/docs/scheduled-tasks/README.md`.

mod alarms;
mod dependabot;
mod guard;
mod jobs;
mod live;
mod sources;
mod workers;

use std::fmt::Write as _;
use std::path::Path;

use anyhow::Result;
use serde::Serialize;

use live::compare_live;
use sources::parse_doc;

/// Where the docs of agent scheduled tasks live.
pub const DOCS_DIR: &str = "standards/docs/scheduled-tasks";

/// One scheduled process.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Entry {
    /// What runs it: `agent:<runner>`, `github-actions`, `cloudflare-cron`,
    /// `cloudflare-alarm`, `job-engine` or `dependabot`.
    pub kind: String,
    pub name: String,
    /// The cron expression (for `dependabot`, its interval, day and time;
    /// for `cloudflare-alarm`, in words).
    pub schedule: String,
    pub timezone: String,
    /// `live` or `off` (workflows and Worker crons on main are `live`).
    pub state: String,
    /// The file that defines or documents it, from the repo root.
    pub source: String,
}

/// The inventory and the SCH-001 problems found while reading it.
#[derive(Debug, Default, Serialize)]
pub struct Inventory {
    pub entries: Vec<Entry>,
    pub problems: Vec<String>,
}

/// Reads every scheduled process from the repo.
pub fn inventory(root: &Path) -> Result<Inventory> {
    let mut inv = Inventory::default();
    for (path, text) in sources::read_docs(root)? {
        match parse_doc(&text) {
            Ok(doc) => inv.entries.push(doc.entry(&path)),
            Err(e) => inv.problems.push(format!("error[SCH-001] {path}: {e}")),
        }
    }
    inv.entries.extend(sources::workflows(root)?);
    inv.entries.extend(sources::worker_crons(root)?);
    let (alarms, problems) = alarms::entries(root, &sources::wrangler_files(root)?)?;
    inv.entries.extend(alarms);
    inv.problems.extend(problems);
    let (job_entries, job_problems) = jobs::entries(root)?;
    inv.entries.extend(job_entries);
    inv.problems.extend(job_problems);
    inv.entries.extend(dependabot::entries(root)?);
    inv.problems.extend(guard::unread(root)?);
    Ok(inv)
}

/// The inventory as a Markdown table, problems after it.
pub fn render(inv: &Inventory) -> String {
    let mut out = String::from(
        "| Kind | Name | Schedule | Time zone | State | Source |\n| --- | --- | --- | --- | --- | --- |\n",
    );
    for e in &inv.entries {
        let _ = writeln!(
            out,
            "| {} | {} | `{}` | {} | {} | {} |",
            e.kind, e.name, e.schedule, e.timezone, e.state, e.source
        );
    }
    let live = inv.entries.iter().filter(|e| e.state == "live").count();
    let _ = writeln!(
        out,
        "\n{} scheduled processes, {live} live.",
        inv.entries.len()
    );
    for p in &inv.problems {
        let _ = writeln!(out, "{p}");
    }
    out
}

/// The `chores schedules` command: prints the inventory (or only the
/// problems with `check`), compares with a live export when given one, and
/// returns failure on any problem.
pub fn run(
    root: &Path,
    check: bool,
    live: Option<&str>,
    live_workers: Option<&str>,
    json: bool,
    jobs_json: bool,
    sync_jobs: Option<&str>,
) -> Result<std::process::ExitCode> {
    if jobs_json {
        println!("{}", jobs::jobs_json(root)?);
        return Ok(std::process::ExitCode::SUCCESS);
    }
    if let Some(url) = sync_jobs {
        println!("{}", jobs::sync_jobs(root, url)?);
        return Ok(std::process::ExitCode::SUCCESS);
    }
    let mut inv = inventory(root)?;
    if let Some(export) = live {
        inv.problems.extend(compare_live(root, export)?);
    }
    if let Some(export) = live_workers {
        let problems = workers::compare(&mut inv.entries, export)?;
        inv.problems.extend(problems);
    }
    if json {
        println!("{}", serde_json::to_string_pretty(&inv)?);
    } else if check {
        for p in &inv.problems {
            println!("{p}");
        }
    } else {
        print!("{}", render(&inv));
    }
    Ok(if inv.problems.is_empty() {
        std::process::ExitCode::SUCCESS
    } else {
        std::process::ExitCode::FAILURE
    })
}
