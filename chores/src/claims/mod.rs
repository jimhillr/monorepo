//! `chores claims`: stake a claim on a project so parallel agents (and
//! people) don't pick the same work (genai decision 0003). Claims live in
//! the repo, as one file per holder on the `claims` data branch, never in a
//! database (Jim, 2026-12-07). `chores next-task --claims` reads them.
//!
//! An agent claims a project (and the issue file it works) once it picks,
//! renews hourly during long work, and releases when its PR is open or it
//! stops. A claim it forgets expires after 2 hours.

pub mod model;
pub mod store;

use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use model::{Claim, DEFAULT_LEASE_SECS, DEFAULT_MAX_HOLDERS};
use store::{Branch, Change, Stamp};

#[derive(Debug, clap::Args)]
pub struct Args {
    #[command(subcommand)]
    pub action: Action,
}

#[derive(Debug, clap::Subcommand)]
pub enum Action {
    /// Claim a project, and optionally one issue file in it. Replaces this
    /// holder's earlier claim.
    Claim {
        /// A repo path such as `cookbook`, `cahokia/web`, or `repo`.
        project: String,
        /// The issue file (path from the repo root) being worked.
        #[arg(long, default_value = "")]
        item: String,
        /// Who: the vendor and the thread's title (`claude: Fix Safari export`).
        #[arg(long)]
        label: String,
        /// A link to the thread or session, so a person can find it.
        #[arg(long, default_value = "")]
        link: String,
        /// `agent`, `person` or `tool`.
        #[arg(long, default_value = "agent")]
        kind: String,
        /// The project's cap on holders.
        #[arg(long, default_value_t = DEFAULT_MAX_HOLDERS)]
        max_holders: usize,
        /// Minutes until the claim expires unless renewed.
        #[arg(long, default_value_t = DEFAULT_LEASE_SECS / 60)]
        minutes: i64,
    },
    /// Push this holder's claim out by its lease again.
    Renew {
        #[arg(long, default_value_t = DEFAULT_LEASE_SECS / 60)]
        minutes: i64,
    },
    /// Give up this holder's claim.
    Release,
    /// Show every live claim.
    List {
        #[arg(long)]
        json: bool,
    },
}

fn now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_secs()).unwrap_or(i64::MAX))
}

fn env_value(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|v| !v.trim().is_empty())
}

/// The remote the claims branch lives on: `JIMHILLR_CLAIMS_REMOTE`, else
/// `github` (what `chores creds setup` adds), else `origin`.
fn remote(root: &Path) -> String {
    pick_remote(root, env_value("JIMHILLR_CLAIMS_REMOTE"))
}

fn pick_remote(root: &Path, from_env: Option<String>) -> String {
    if let Some(r) = from_env {
        return r;
    }
    let has_github = std::process::Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["remote", "get-url", "github"])
        .output()
        .is_ok_and(|o| o.status.success());
    if has_github { "github" } else { "origin" }.to_string()
}

fn holder_path() -> Option<PathBuf> {
    let home = std::env::var("HOME").ok()?;
    Some(PathBuf::from(home).join(".cache/jimhillr/claims-holder"))
}

/// This session's holder id: `JIMHILLR_CLAIMS_HOLDER`, else the cached one,
/// else a new one (cached when `create`).
fn holder(kind: &str, create: bool) -> Result<String> {
    pick_holder(
        env_value("JIMHILLR_CLAIMS_HOLDER"),
        holder_path().as_deref(),
        kind,
        create,
    )
}

fn pick_holder(
    from_env: Option<String>,
    cache: Option<&Path>,
    kind: &str,
    create: bool,
) -> Result<String> {
    if let Some(h) = from_env {
        return Ok(h);
    }
    let cached = cache
        .and_then(|p| std::fs::read_to_string(p).ok())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());
    if let Some(h) = cached {
        return Ok(h);
    }
    anyhow::ensure!(
        create,
        "this session holds no claim: run `chores claims claim` first"
    );
    let h = format!("{kind}-{}-{}", now(), std::process::id());
    if let Some(p) = cache {
        if let Some(dir) = p.parent() {
            std::fs::create_dir_all(dir)?;
        }
        std::fs::write(p, &h)?;
    }
    Ok(h)
}

/// The live claims' filters, for `next-task --claims`.
pub fn live_filters(root: &Path) -> Result<model::Filters> {
    let remote = remote(root);
    let claims = Branch {
        repo: root,
        remote: &remote,
    }
    .read()?;
    Ok(model::filters(&claims, now()))
}

fn mine(current: &[Claim], holder: &str) -> Result<Claim> {
    current
        .iter()
        .find(|c| c.holder == holder)
        .cloned()
        .context("this session's claim is gone (expired?): claim again")
}

/// A claim's fields from the command line.
struct Ask<'a> {
    project: &'a str,
    item: &'a str,
    label: &'a str,
    link: &'a str,
    kind: &'a str,
}

fn claim(branch: &Branch, ask: &Ask, holder: String, cap: usize, minutes: i64) -> Result<()> {
    let t = now();
    let mine = Claim {
        holder,
        kind: ask.kind.to_string(),
        label: ask.label.to_string(),
        link: ask.link.to_string(),
        project: ask.project.trim().to_string(),
        item: ask.item.trim().to_string(),
        claimed_at: t,
        expires_at: t + minutes * 60,
    };
    let message = format!("claim {} for {}", mine.project, mine.label);
    let stamp = Stamp {
        now: t,
        message: &message,
    };
    let decide = |current: &[Claim]| {
        model::admit(&mine, current, cap, t).map_err(anyhow::Error::msg)?;
        Ok(vec![Change::Put(mine.clone())])
    };
    branch.write(&stamp, decide, |_| {})?;
    println!("claimed {} for {minutes} minutes", mine.project);
    Ok(())
}

fn renew(branch: &Branch, h: &str, minutes: i64) -> Result<()> {
    let t = now();
    let stamp = Stamp {
        now: t,
        message: "renew a claim",
    };
    let decide = |current: &[Claim]| {
        let mut c = mine(current, h)?;
        c.expires_at = t + minutes * 60;
        Ok(vec![Change::Put(c)])
    };
    branch.write(&stamp, decide, |_| {})
}

fn release(branch: &Branch, h: &str) -> Result<()> {
    let stamp = Stamp {
        now: now(),
        message: "release a claim",
    };
    branch.write(&stamp, |_| Ok(vec![Change::Remove(h.to_string())]), |_| {})?;
    println!("released");
    Ok(())
}

fn list(branch: &Branch, json: bool) -> Result<()> {
    let t = now();
    let claims: Vec<Claim> = branch.read()?.into_iter().filter(|c| c.live(t)).collect();
    if json {
        println!("{}", serde_json::to_string_pretty(&claims)?);
    } else {
        print!("{}", model::render(&claims, t));
    }
    Ok(())
}

pub fn run(root: &Path, args: &Args) -> Result<()> {
    let remote = remote(root);
    let branch = Branch {
        repo: root,
        remote: &remote,
    };
    match &args.action {
        Action::Claim {
            project,
            item,
            label,
            link,
            kind,
            max_holders,
            minutes,
        } => {
            let ask = Ask {
                project,
                item,
                label,
                link,
                kind,
            };
            claim(&branch, &ask, holder(kind, true)?, *max_holders, *minutes)
        }
        Action::Renew { minutes } => renew(&branch, &holder("agent", false)?, *minutes),
        Action::Release => release(&branch, &holder("agent", false)?),
        Action::List { json } => list(&branch, *json),
    }
}

#[cfg(test)]
mod tests;
