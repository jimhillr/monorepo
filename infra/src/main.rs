//! `infra`: infrastructure as code for the monorepo (decision 0007).
//!
//! `infra synth` writes `out/<stack>/main.tf.json` for every stack, and
//! `infra synth --check` fails when the committed files differ from a fresh
//! synth. `OpenTofu` plans and applies those files; this program never calls a
//! vendor API except `infra mint`. `infra guard <plan.json>` checks a saved plan's JSON against
//! the plan guards (IAC-001 to IAC-006) before it may be applied, and
//! reports whether it changes a credential (decision 0010) or deletes a
//! resource that holds no data (infra decision 0003). `infra scopes
//! --check` fails when a stack needs a permission its credentials in
//! `docs/secrets.toml` don't declare, and `infra mint` makes those
//! credentials for the Infra Mint workflow (secrets decision 0004); it is
//! the one subcommand that calls vendor APIs.

mod constructs;
mod declared;
mod guard;
mod mint;
mod scopes;
mod stacks;
mod synth;
mod tfschema;

use anyhow::Context;
use clap::{Parser, Subcommand};
use plan_rules::{client_ids, hidden, summary};
use std::path::{Path, PathBuf};

#[derive(Parser)]
#[command(about = "Infrastructure as code: synthesize Terraform JSON for OpenTofu")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Write out/<stack>/main.tf.json for every stack.
    Synth {
        /// Fail if the committed files differ from a fresh synth, instead of
        /// writing them.
        #[arg(long)]
        check: bool,
        /// The output directory.
        #[arg(long, default_value = concat!(env!("CARGO_MANIFEST_DIR"), "/out"))]
        out: PathBuf,
    },
    /// Print the `-backend-config` arguments for a stack's state URL on the
    /// state Worker, for `tofu init` in the workflows.
    BackendConfig {
        /// The stack, such as `auth0`.
        stack: String,
        /// The state Worker's origin, such as `https://jimhillr-tofu-state.<subdomain>.workers.dev`.
        origin: String,
    },
    /// Print the state encryption block for a passphrase generation as JSON,
    /// for `TF_ENCRYPTION`: the current passphrase under that generation's
    /// key name, the previous one as the fallback (`tofu.sh` sets it from
    /// `TOFU_STATE_KEY_GEN`).
    Encryption {
        /// The passphrase generation, 1 or more.
        #[arg(value_parser = clap::value_parser!(u32).range(1..))]
        generation: u32,
    },
    /// Check a plan (`tofu show -json plan.tfplan > plan.json`) against the
    /// plan guards; fails on any finding.
    Guard {
        /// The plan's JSON.
        plan: PathBuf,
        /// The free-tier budgets.
        #[arg(long, default_value = concat!(env!("CARGO_MANIFEST_DIR"), "/../standards/radar/limits.toml"))]
        limits: PathBuf,
        /// Write the plan's credential changes and deletes here as JSON,
        /// `{"credential_change": bool, "changes": [...], "delete": bool,
        /// "deletes": [...], "only_unread": bool}`, so the workflow applies it in
        /// `infra-credentials` when `credential_change` is true (decision 0010)
        /// and labels the PR `iac-delete` when `delete` is (infra decision 0003).
        /// `only_unread` means the plan only sets again what its credential
        /// can't read (`plan_rules/src/hidden.rs`).
        #[arg(long)]
        report: Option<PathBuf>,
    },
    /// Name what a refresh-only plan's JSON found changed outside the code,
    /// and write whether any of it is more than what the read credential
    /// can't see.
    Drift {
        /// The refresh-only plan's JSON.
        plan: PathBuf,
        /// Write `{"only_unread": bool}` here (`plan_rules/src/hidden.rs`).
        #[arg(long)]
        report: PathBuf,
    },
    /// Fail when a stack's read or apply credential in docs/secrets.toml
    /// doesn't declare a permission the synthesized stack needs.
    Scopes {
        /// Required: the only mode today.
        #[arg(long)]
        check: bool,
        /// The synthesized stacks.
        #[arg(long, default_value = concat!(env!("CARGO_MANIFEST_DIR"), "/out"))]
        out: PathBuf,
        /// The credential declarations.
        #[arg(long, default_value = declared::DEFAULT_PATH)]
        secrets: PathBuf,
    },
    /// Make the declared credentials into GitHub secrets (Infra Mint).
    #[command(subcommand)]
    Mint(mint::cli::MintCommand),
}

fn main() -> anyhow::Result<()> {
    match Cli::parse().command {
        Command::Synth { check, out } => synth_command(check, &out),
        Command::BackendConfig { stack, origin } => {
            for arg in synth::backend_config_args(&stack, &origin)? {
                println!("{arg}");
            }
            Ok(())
        }
        Command::Encryption { generation } => {
            println!("{}", synth::encryption_for(generation));
            Ok(())
        }
        Command::Scopes {
            check,
            out,
            secrets,
        } => {
            anyhow::ensure!(check, "use `infra scopes --check`");
            scopes::run(&out, &secrets)
        }
        Command::Mint(command) => {
            let code = mint::cli::run(command)?;
            if code != 0 {
                std::process::exit(code);
            }
            Ok(())
        }
        Command::Guard {
            plan,
            limits,
            report,
        } => guard_command(&plan, &limits, report.as_deref()),
        Command::Drift { plan, report } => drift_command(&plan, &report),
    }
}

/// `infra synth [--check]`.
fn synth_command(check: bool, out: &Path) -> anyhow::Result<()> {
    let stacks = stacks::all()?;
    if !check {
        synth::write(&stacks, out)?;
        for stack in &stacks {
            println!("wrote {}", stack.path(out).display());
        }
        return Ok(());
    }
    let stale = synth::stale(&stacks, out)?;
    for path in &stale {
        eprintln!("out of date: {}", path.display());
    }
    anyhow::ensure!(
        stale.is_empty(),
        "run `cargo run -- synth` in infra/ and commit the result"
    );
    Ok(())
}

fn read_plan(plan: &Path) -> anyhow::Result<serde_json::Value> {
    let text =
        std::fs::read_to_string(plan).with_context(|| format!("reading {}", plan.display()))?;
    serde_json::from_str(&text).with_context(|| format!("{} is not plan JSON", plan.display()))
}

/// `infra drift <plan.json>`.
fn drift_command(plan: &Path, report: &Path) -> anyhow::Result<()> {
    let json = read_plan(plan)?;
    for line in summary::drift_lines(&json)? {
        println!("{line}");
    }
    let body = serde_json::json!({ "only_unread": hidden::only_unread_drift(&json) });
    std::fs::write(report, format!("{body}\n"))
        .with_context(|| format!("writing {}", report.display()))
}

/// `infra guard <plan.json>`.
fn guard_command(plan: &Path, limits: &Path, report: Option<&Path>) -> anyhow::Result<()> {
    let json = read_plan(plan)?;
    // First, so a plan the guards fail is still summarized.
    for line in summary::lines(&json)? {
        println!("{line}");
    }
    for line in client_ids::lines(&json) {
        println!("{line}");
    }
    let findings = guard::check(&json, &guard::read_budgets(limits)?);
    for finding in &findings {
        eprintln!("{finding}");
    }
    anyhow::ensure!(
        findings.is_empty(),
        "{} plan guard finding(s) in {}",
        findings.len(),
        plan.display()
    );
    let changes = guard::credential_changes(&json);
    for change in &changes {
        println!(
            "credential change: {} ({}): {}",
            change.address,
            change.actions.join(", "),
            change.attributes.join(", ")
        );
    }
    let deletes = guard::deletes(&json);
    for delete in &deletes {
        println!(
            "delete: the plan {} {} (holds no data; the PR says what goes down and for how long, infra decision 0003)",
            delete.verb, delete.address
        );
    }
    if let Some(report) = report {
        let body = serde_json::json!({
            "credential_change": !changes.is_empty(),
            "changes": changes,
            "delete": !deletes.is_empty(),
            "deletes": deletes,
            "only_unread": hidden::only_unread(&json),
        });
        std::fs::write(report, serde_json::to_string_pretty(&body)? + "\n")
            .with_context(|| format!("writing {}", report.display()))?;
    }
    let note = if changes.is_empty() {
        ""
    } else {
        "; credential changes need Jim's second approval in infra-credentials"
    };
    println!("guard: ok ({}){note}", plan.display());
    Ok(())
}
