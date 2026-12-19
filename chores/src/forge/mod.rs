//! `chores forge`: one client for host API calls, with an adapter per host
//! (GitHub and GitLab today, Forgejo with forge phase 3). Every call checks
//! the write budgets and stops on a rate-limit answer. Tokens come from
//! `chores creds token <host>`, else the environment (forge plan
//! `2026-11-machine-identities.md`, section 3).

mod budget;
mod client;
mod github;
mod gitlab;
mod http;
mod minutes;
mod mr;

use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use clap::{Args, Subcommand};

use budget::{Budget, Limits};
use client::{Client, Flavor, Repo};
use http::Transport;
use mr::{MrRef, NewMr, Status, Update};

#[derive(Subcommand)]
pub enum Command {
    /// Open, update, comment on and read merge requests (GitHub pull
    /// requests) on any forge.
    Mr {
        #[command(subcommand)]
        command: MrCommand,
    },
    /// Show the writes left this hour and the MRs left today on each repo's
    /// host.
    Budget {
        #[command(flatten)]
        target: Target,
    },
    /// CI minutes and job run times on each forge, by workflow, job,
    /// event and week, checked against `forge/ci-budgets.toml` with --check.
    Minutes(minutes::Args),
}

#[derive(Args, Clone)]
pub struct Target {
    /// The repo: `gitlab`, `github`, `<host>/<owner>/<name>` or a clone
    /// URL. Repeat to act on several forges. Defaults to the `origin` remote.
    #[arg(long)]
    repo: Vec<String>,
    /// The machine account the write budget is counted for.
    #[arg(long, default_value = "jimhillr-agt")]
    account: String,
}

#[derive(Subcommand)]
pub enum MrCommand {
    /// Open an MR as a draft (unless --ready) for a pushed branch. When the
    /// branch already has an open MR, prints it instead of opening another.
    Create {
        #[command(flatten)]
        target: Target,
        /// The MR title.
        #[arg(long)]
        title: String,
        /// The description, as a file (`-` for stdin); write it with
        /// `chores pr-body --out`. PR-001 warnings are printed, not fatal.
        #[arg(long)]
        body_file: PathBuf,
        /// The branch to merge. Defaults to the current branch.
        #[arg(long)]
        source: Option<String>,
        /// The branch it merges into.
        #[arg(long, default_value = "main")]
        target_branch: String,
        /// Open it ready for review instead of as a draft.
        #[arg(long)]
        ready: bool,
        /// Labels. Comma separated or repeated.
        #[arg(long, value_delimiter = ',')]
        label: Vec<String>,
        /// Assignees: a person in `standards/reviewers.toml` (`jim`) or a
        /// host login. Pass `--assignee ''` for none.
        #[arg(long, value_delimiter = ',', default_value = "jim")]
        assignee: Vec<String>,
        /// Reviewers to request, named the same way.
        #[arg(long, value_delimiter = ',')]
        reviewer: Vec<String>,
        /// Print JSON instead of text.
        #[arg(long)]
        json: bool,
    },
    /// Change an MR's title, description, draft state or labels, or close it.
    Update {
        /// The MR number (GitLab's !iid, GitHub's #number).
        number: u64,
        #[command(flatten)]
        target: Target,
        #[arg(long)]
        title: Option<String>,
        /// The new description, as a file (`-` for stdin).
        #[arg(long)]
        body_file: Option<PathBuf>,
        /// Move it back to draft (do this before working on it).
        #[arg(long, conflicts_with = "ready")]
        draft: bool,
        /// Mark it ready for review.
        #[arg(long)]
        ready: bool,
        #[arg(long, value_delimiter = ',')]
        add_label: Vec<String>,
        #[arg(long, value_delimiter = ',')]
        remove_label: Vec<String>,
        /// Close it without merging.
        #[arg(long)]
        close: bool,
    },
    /// Add a comment to an MR.
    Comment {
        number: u64,
        #[command(flatten)]
        target: Target,
        /// The comment, as a file (`-` for stdin).
        #[arg(long)]
        body_file: PathBuf,
    },
    /// Read an MR's state, checks and approvals. Exits 1 unless its checks
    /// passed. Give a number, or a branch (defaults to the current one).
    Status {
        number: Option<u64>,
        #[command(flatten)]
        target: Target,
        #[arg(long, conflicts_with = "number")]
        branch: Option<String>,
        /// Print JSON instead of text.
        #[arg(long)]
        json: bool,
    },
}

/// What the commands need from outside: the HTTP transport, the token
/// source and the budget ledger. Tests swap all three.
pub struct Env<'a> {
    pub root: &'a Path,
    pub transport: &'a dyn Transport,
    pub token: &'a dyn Fn(&str) -> Result<String>,
    pub ledger: PathBuf,
    /// Tells secret management to stop minting for a host after a rate limit.
    pub on_stop: fn(&str),
}

/// Runs `chores forge ...` for real. Returns whether it succeeded in the
/// command's own sense (for `status`, whether checks passed).
pub fn run(root: &Path, command: Command) -> Result<bool> {
    let env = Env {
        root,
        transport: &http::Curl,
        token: &client::token_for,
        ledger: budget::default_path(),
        on_stop: client::creds_stop,
    };
    run_with(&env, command)
}

pub fn run_with(env: &Env, command: Command) -> Result<bool> {
    match command {
        Command::Budget { target } => {
            for c in clients(env, &target)? {
                let (writes, mrs) = c.budget().left(&c.repo.host, budget::now())?;
                println!(
                    "{} as {}: {writes} writes left this hour, {mrs} new MRs left today (UTC)",
                    c.repo.host, target.account
                );
            }
            Ok(true)
        }
        Command::Mr { command } => run_mr(env, command),
        Command::Minutes(args) => minutes::run(env.root, &args),
    }
}

fn run_mr(env: &Env, command: MrCommand) -> Result<bool> {
    match command {
        MrCommand::Create {
            target,
            title,
            body_file,
            source,
            target_branch,
            ready,
            label,
            assignee,
            reviewer,
            json,
        } => {
            let body = read(&body_file)?;
            let (_, warnings) = crate::pr_body::check(&body, &[], &[]);
            for w in &warnings {
                eprintln!("warning[PR-001] {w}");
            }
            let source = match source {
                Some(s) => s,
                None => current_branch(env.root)?,
            };
            let mut made = Vec::new();
            for c in clients(env, &target)? {
                let mr = NewMr {
                    title: title.clone(),
                    body: body.clone(),
                    source: source.clone(),
                    target: target_branch.clone(),
                    draft: !ready,
                    labels: label.clone(),
                    assignees: logins(env.root, &c.repo, &assignee)?,
                    reviewers: logins(env.root, &c.repo, &reviewer)?,
                };
                let (r, existed) = create(&c, &mr)?;
                if !json {
                    println!("{} {}", if existed { "exists:" } else { "opened:" }, r.url);
                }
                made.push(serde_json::json!({
                    "host": c.repo.host, "number": r.number, "url": r.url, "existed": existed,
                }));
            }
            if json {
                println!("{}", serde_json::to_string_pretty(&made)?);
            }
            Ok(true)
        }
        MrCommand::Update {
            number,
            target,
            title,
            body_file,
            draft,
            ready,
            add_label,
            remove_label,
            close,
        } => {
            let update = Update {
                title,
                body: body_file.as_deref().map(read).transpose()?,
                draft: (draft || ready).then_some(draft),
                add_labels: add_label,
                remove_labels: remove_label,
                close,
            };
            if update.is_empty() {
                bail!(
                    "nothing to change: pass --title, --body-file, --draft, --ready, a label or --close"
                );
            }
            let c = one_client(env, &target)?;
            let r = match c.repo.flavor {
                Flavor::GitHub => github::update(&c, number, &update)?,
                Flavor::GitLab => gitlab::update(&c, number, &update)?,
            };
            println!("updated: {}", r.url);
            Ok(true)
        }
        MrCommand::Comment {
            number,
            target,
            body_file,
        } => {
            let text = read(&body_file)?;
            let c = one_client(env, &target)?;
            let url = match c.repo.flavor {
                Flavor::GitHub => github::comment(&c, number, &text)?,
                Flavor::GitLab => gitlab::comment(&c, number, &text)?,
            };
            println!("commented: {url}");
            Ok(true)
        }
        MrCommand::Status {
            number,
            target,
            branch,
            json,
        } => status_command(env, number, &target, branch, json),
    }
}

fn status_command(
    env: &Env,
    number: Option<u64>,
    target: &Target,
    branch: Option<String>,
    json: bool,
) -> Result<bool> {
    let clients = if number.is_some() {
        vec![one_client(env, target)?]
    } else {
        clients(env, target)?
    };
    let branch = match (&number, branch) {
        (Some(_), _) => None,
        (None, Some(b)) => Some(b),
        (None, None) => Some(current_branch(env.root)?),
    };
    let mut all: Vec<Status> = Vec::new();
    for c in &clients {
        let n = match (number, &branch) {
            (Some(n), _) => n,
            (None, Some(b)) => match find_open(c, b)? {
                Some(r) => r.number,
                None => bail!("no open MR for branch {b} on {}", c.repo.host),
            },
            (None, None) => unreachable!("a branch is always set without a number"),
        };
        all.push(match c.repo.flavor {
            Flavor::GitHub => github::status(c, n)?,
            Flavor::GitLab => gitlab::status(c, n)?,
        });
    }
    if json {
        println!("{}", serde_json::to_string_pretty(&all)?);
    } else {
        for s in &all {
            print!("{}", mr::render(s));
        }
    }
    Ok(all.iter().all(|s| s.checks == mr::Checks::Passed))
}

fn find_open(c: &Client, branch: &str) -> Result<Option<MrRef>> {
    match c.repo.flavor {
        Flavor::GitHub => github::find_open(c, branch),
        Flavor::GitLab => gitlab::find_open(c, branch),
    }
}

/// Opens the MR, or returns the open one the branch already has.
fn create(c: &Client, mr: &NewMr) -> Result<(MrRef, bool)> {
    if let Some(existing) = find_open(c, &mr.source)? {
        return Ok((existing, true));
    }
    let made = match c.repo.flavor {
        Flavor::GitHub => github::create(c, mr)?,
        Flavor::GitLab => gitlab::create(c, mr)?,
    };
    Ok((made, false))
}

fn repos(env: &Env, target: &Target) -> Result<Vec<Repo>> {
    if target.repo.is_empty() {
        return Ok(vec![Repo::from_remote(env.root, "origin")?]);
    }
    target.repo.iter().map(|r| Repo::parse(r)).collect()
}

fn clients<'a>(env: &Env<'a>, target: &Target) -> Result<Vec<Client<'a>>> {
    let limits = Limits::load(env.root)?;
    repos(env, target)?
        .into_iter()
        .map(|repo| {
            let token = (env.token)(&repo.host)?;
            let budget = Budget::new(env.ledger.clone(), limits, &target.account);
            Ok(Client::new(repo, token, env.transport, budget, env.on_stop))
        })
        .collect()
}

fn one_client<'a>(env: &Env<'a>, target: &Target) -> Result<Client<'a>> {
    let mut all = clients(env, target)?;
    if all.len() != 1 {
        bail!("an MR number belongs to one repo; pass exactly one --repo");
    }
    Ok(all.remove(0))
}

/// Turns people names from `standards/reviewers.toml` into this host's
/// logins; anything else is taken as a login already.
fn logins(root: &Path, repo: &Repo, names: &[String]) -> Result<Vec<String>> {
    let path = root.join("standards/reviewers.toml");
    let file: toml::Table = toml::from_str(
        &std::fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?,
    )?;
    let people = file.get("people").and_then(toml::Value::as_table);
    Ok(names
        .iter()
        .filter(|n| !n.trim().is_empty())
        .map(|n| {
            people
                .and_then(|p| p.get(n.as_str()))
                .and_then(|p| p.get(repo.people_key()))
                .and_then(toml::Value::as_str)
                .unwrap_or(n)
                .to_string()
        })
        .collect())
}

fn current_branch(root: &Path) -> Result<String> {
    let out = std::process::Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["rev-parse", "--abbrev-ref", "HEAD"])
        .output()?;
    let branch = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if !out.status.success() || branch.is_empty() || branch == "HEAD" {
        bail!("not on a branch; pass --source or --branch");
    }
    Ok(branch)
}

fn read(path: &Path) -> Result<String> {
    if path.as_os_str() == "-" {
        let mut s = String::new();
        std::io::Read::read_to_string(&mut std::io::stdin(), &mut s)?;
        Ok(s)
    } else {
        std::fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))
    }
}

#[cfg(test)]
mod tests;
