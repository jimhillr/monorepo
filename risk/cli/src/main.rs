//! The `risk` command. See `risk/README.md`.

mod check;
mod model_text;
mod summary;
mod surfaces;

use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{Context as _, Result, bail};
use clap::{Parser, Subcommand};
use risk_model::Date;

#[derive(Parser)]
#[command(
    name = "risk",
    about = "Check each project's docs/threat.toml against standards/docs/security.md"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Check every project's docs/threat.toml and docs/risks/ (THR-001 to THR-014; THR-004
    /// runs the shared detectors in standards/radar/detectors.toml).
    Check {
        /// Repo root. Defaults to the nearest directory above the current
        /// one that holds standards/settings.toml.
        #[arg(long)]
        root: Option<PathBuf>,
        /// Only check these projects (top-level directories; a path such as
        /// cookbook/web counts as cookbook). Comma separated or repeated.
        /// Without it every project is checked.
        #[arg(long, value_delimiter = ',')]
        projects: Option<Vec<String>>,
        /// Exit with status 1 on any finding except THR-009. Without it
        /// findings are warnings and the exit status is 0, except that
        /// THR-002 (a file that can't be read) and THR-015 (an ID listed
        /// twice) always exit 1.
        #[arg(long)]
        strict: bool,
        /// The date to check against, YYYY-MM-DD. Defaults to today (UTC).
        #[arg(long)]
        today: Option<Date>,
    },
    /// The PR's security summary: compares the working tree with the merge
    /// base of --base, prints Markdown for the job summary and, with
    /// --labels, writes the labels to set (security, needs-human), one per
    /// line. Exit 0 either way.
    Summary {
        /// Repo root, as for `check`.
        #[arg(long)]
        root: Option<PathBuf>,
        /// The branch the PR merges into, for example origin/main.
        #[arg(long)]
        base: String,
        /// Write the labels to this file, one per line.
        #[arg(long)]
        labels: Option<PathBuf>,
    },
    /// The public surfaces inventory: every host the IaC makes public (each
    /// wrangler.toml, the infra stacks), the threat model surface and
    /// endpoints that claim it, and the domains held, as Markdown (or JSON).
    /// THR-012 and THR-013 are listed; --strict exits 1 on any finding.
    Surfaces {
        /// Repo root, as for `check`.
        #[arg(long)]
        root: Option<PathBuf>,
        /// Print JSON instead of Markdown.
        #[arg(long)]
        json: bool,
        /// Exit with status 1 on any finding.
        #[arg(long)]
        strict: bool,
    },
}

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(code) => code,
        Err(e) => {
            eprintln!("risk: {e:#}");
            ExitCode::from(2)
        }
    }
}

fn run(cli: Cli) -> Result<ExitCode> {
    match cli.command {
        Command::Check {
            root,
            projects,
            strict,
            today,
        } => {
            let root = find_root(root)?;
            let today = today.unwrap_or_else(utc_today);
            let report = check::check(&root, projects.as_deref(), today)?;
            for finding in &report.findings {
                println!("{finding}");
            }
            println!(
                "risk check: {} finding(s) in {} project(s)",
                report.findings.len(),
                report.checked
            );
            let fails = report.findings.iter().any(|f| f.code.can_fail());
            let refused = report.findings.iter().any(|f| f.code.always_fails());
            Ok(if refused || strict && fails {
                ExitCode::FAILURE
            } else {
                ExitCode::SUCCESS
            })
        }
        Command::Summary { root, base, labels } => {
            let root = find_root(root)?;
            let summary = summary::summary(&root, &base)?;
            print!("{}", summary.render());
            if let Some(path) = labels {
                let text: String = summary.labels().iter().map(|l| format!("{l}\n")).collect();
                std::fs::write(&path, text)
                    .with_context(|| format!("writing {}", path.display()))?;
            }
            Ok(ExitCode::SUCCESS)
        }
        Command::Surfaces { root, json, strict } => {
            let root = find_root(root)?;
            let inventory = surfaces::load(&root)?;
            if json {
                println!("{}", serde_json::to_string_pretty(&inventory)?);
            } else {
                print!("{}", surfaces::render(&inventory));
            }
            Ok(if strict && !inventory.findings.is_empty() {
                ExitCode::FAILURE
            } else {
                ExitCode::SUCCESS
            })
        }
    }
}

fn utc_today() -> Date {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    Date::from_days(i64::try_from(secs / 86_400).unwrap_or(0))
}

fn find_root(root: Option<PathBuf>) -> Result<PathBuf> {
    if let Some(root) = root {
        return Ok(root);
    }
    let cwd = std::env::current_dir()?;
    let mut dir: &Path = &cwd;
    loop {
        if dir.join(check::SETTINGS).is_file() {
            return Ok(dir.to_path_buf());
        }
        match dir.parent() {
            Some(parent) => dir = parent,
            None => bail!(
                "no {} above {}; pass --root",
                check::SETTINGS,
                cwd.display()
            ),
        }
    }
}
