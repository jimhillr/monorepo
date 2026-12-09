//! `forge`: forge's admin CLI (standards/docs/rust.md, "Admin
//! CLIs"). It talks to git hosts, which `chores` never does (chores reads
//! and writes only the working tree), so it lives here, not in chores.
//!
//! `forge conformance --host <name> --report` runs decision 0001's
//! conformance cases against the host's test repo and writes
//! `conformance-<host>.json`. Exit 0 when every required case passed, 1
//! when one didn't, 2 on an error.

#![cfg_attr(test, allow(clippy::expect_used, clippy::unwrap_used))]

mod cases;
#[cfg(test)]
mod fake_host;
mod git;
mod gitlab;
mod host;
mod hosts;
mod http;
mod report;
mod run;
#[cfg(test)]
mod test_http;

use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Duration;

use anyhow::{Result, bail};
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "forge", about = "forge's admin CLI")]
struct Cli {
    /// The hosts file. Defaults to forge/hosts.toml.
    #[arg(long, global = true)]
    hosts: Option<PathBuf>,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Run the conformance cases against one host's test repo.
    Conformance {
        /// The host's name in hosts.toml.
        #[arg(long)]
        host: String,
        /// Write the JSON report, to this path or to conformance-<host>.json.
        #[arg(long, num_args = 0..=1, default_missing_value = "")]
        report: Option<PathBuf>,
        /// Leave the test changes and branches open, to look at them.
        #[arg(long)]
        keep: bool,
        /// Only cases 1 and 2 (pushes to main that must be refused) and the
        /// read-only case 12, with no MRs. Use it on a real repo.
        #[arg(long)]
        push_only: bool,
        /// Minutes to wait for the test pipelines.
        #[arg(long, default_value_t = 15)]
        wait_minutes: u64,
    },
    /// List the hosts in hosts.toml.
    Hosts,
}

fn main() -> ExitCode {
    match run(std::env::args_os()) {
        Ok(code) => code,
        Err(e) => {
            // Help, version and usage errors print and exit the way clap does.
            if let Some(usage) = e.downcast_ref::<clap::Error>() {
                usage.exit();
            }
            eprintln!("forge: {e:#}");
            ExitCode::from(2)
        }
    }
}

fn run(args: impl IntoIterator<Item = std::ffi::OsString>) -> Result<ExitCode> {
    let cli = Cli::try_parse_from(args)?;
    let path = cli
        .hosts
        .unwrap_or_else(|| PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/hosts.toml")));
    let base = path
        .parent()
        .map(std::path::Path::to_path_buf)
        .unwrap_or_default();
    let hosts = hosts::Hosts::load(&path)?;
    match cli.command {
        Command::Hosts => {
            for h in &hosts.host {
                println!("{}\t{}\t{}", h.name, h.kind, h.project);
            }
        }
        Command::Conformance {
            host,
            report,
            keep,
            push_only,
            wait_minutes,
        } => {
            let cfg = hosts.get(&host)?;
            let mut adapter: Box<dyn host::Host> = match cfg.kind.as_str() {
                "gitlab" => Box::new(gitlab::GitLab::new(cfg)?),
                other => bail!("no adapter for host kind {other} yet (have: gitlab)"),
            };
            let opts = run::Options {
                keep,
                wait: Duration::from_secs(wait_minutes * 60),
                poll: Duration::from_secs(10),
                push_only,
            };
            let r = run::run(adapter.as_mut(), cfg, &base, &opts)?;
            if let Some(out) = report {
                let out = if out.as_os_str().is_empty() {
                    PathBuf::from(format!("conformance-{}.json", cfg.name))
                } else {
                    out
                };
                std::fs::write(&out, serde_json::to_string_pretty(&r)? + "\n")?;
                println!("wrote {}", out.display());
            }
            print!("{}", report::render(&r));
            let failed = if push_only {
                r.cases
                    .iter()
                    .any(|c| matches!(c.id, 1 | 2 | 12) && c.status != cases::Status::Pass)
            } else {
                r.failed_required()
            };
            if failed {
                return Ok(ExitCode::FAILURE);
            }
        }
    }
    Ok(ExitCode::SUCCESS)
}

#[cfg(test)]
mod main_tests;
