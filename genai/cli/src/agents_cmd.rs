//! `genai agents`: load, list, and validate `genai/agents/*.toml` profiles.

use std::fs;
use std::path::Path;
use std::process::ExitCode;

use anyhow::{Context, Result, bail};
use clap::Args as ClapArgs;
use serde::Serialize;

use genai_model::profile::{AgentProfile, parse_profile};

/// CLI options for `genai agents`.
#[derive(ClapArgs, Debug)]
pub struct Args {
    /// Verify `adapter_doc`, `startup_skill`, and `standards/reviewers.toml` budget caps.
    #[arg(long)]
    pub check: bool,
    /// Show or validate only this agent id (e.g. antigravity, claude).
    #[arg(long)]
    pub agent: Option<String>,
    /// Print JSON instead of text.
    #[arg(long)]
    pub json: bool,
}

#[derive(Serialize)]
struct AgentsReport {
    ok: bool,
    profiles: Vec<AgentProfile>,
    errors: Vec<String>,
}

/// Run `genai agents`.
///
/// # Errors
///
/// Returns an error if reading `genai/agents/` or `standards/reviewers.toml` fails.
pub fn run(root: &Path, args: &Args) -> Result<ExitCode> {
    let (profiles, mut errors) = load_profiles(root, args.agent.as_deref())?;
    if args.check {
        let budget_cap = reviewers_thread_budget(root)?;
        for profile in &profiles {
            check_profile_paths(root, profile, budget_cap, &mut errors);
        }
    }

    let ok = errors.is_empty();
    if args.json {
        let report = AgentsReport {
            ok,
            profiles,
            errors,
        };
        println!("{}", serde_json::to_string_pretty(&report)?);
    } else {
        print_text(&profiles, &errors);
    }
    Ok(if ok {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}

/// Load and validate all (or one named) agent profile from `genai/agents/`.
///
/// # Errors
///
/// Returns an error if `genai/agents/` is unreadable or `--agent <id>` does not exist.
pub fn load_single_profile(root: &Path, id: &str) -> Result<AgentProfile> {
    let path = root.join("genai/agents").join(format!("{id}.toml"));
    let text = fs::read_to_string(&path)
        .with_context(|| format!("reading agent profile {}", path.display()))?;
    parse_profile(Some(id), &text).map_err(|e| anyhow::anyhow!("{}: {e}", path.display()))
}

fn load_profiles(root: &Path, filter: Option<&str>) -> Result<(Vec<AgentProfile>, Vec<String>)> {
    let dir = root.join("genai/agents");
    let mut paths: Vec<_> = fs::read_dir(&dir)
        .with_context(|| format!("reading {}", dir.display()))?
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "toml"))
        .collect();
    paths.sort();

    let mut profiles = Vec::new();
    let mut errors = Vec::new();
    for path in paths {
        let stem = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or_default()
            .to_string();
        if let Some(wanted) = filter
            && stem != wanted
        {
            continue;
        }
        let text =
            fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?;
        match parse_profile(Some(&stem), &text) {
            Ok(p) => profiles.push(p),
            Err(e) => errors.push(format!("{}: {e}", path.display())),
        }
    }

    if let Some(wanted) = filter
        && profiles.is_empty()
        && errors.is_empty()
    {
        bail!(
            "no agent profile found for id {wanted:?} in {}",
            dir.display()
        );
    }
    Ok((profiles, errors))
}

fn reviewers_thread_budget(root: &Path) -> Result<usize> {
    #[derive(serde::Deserialize)]
    struct Reviewers {
        budgets: Budgets,
    }
    #[derive(serde::Deserialize)]
    struct Budgets {
        threads: usize,
    }
    let path = root.join("standards/reviewers.toml");
    let text = fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?;
    let parsed: Reviewers =
        toml::from_str(&text).with_context(|| format!("parsing {}", path.display()))?;
    Ok(parsed.budgets.threads)
}

fn check_profile_paths(
    root: &Path,
    profile: &AgentProfile,
    budget_cap: usize,
    errors: &mut Vec<String>,
) {
    if !root.join(&profile.adapter_doc).is_file() {
        errors.push(format!(
            "{}: adapter_doc {:?} does not exist",
            profile.id, profile.adapter_doc
        ));
    }
    if !root.join(&profile.startup_skill).is_file() {
        errors.push(format!(
            "{}: startup_skill {:?} does not exist",
            profile.id, profile.startup_skill
        ));
    }
    if profile.capabilities.forge_writer_cap > budget_cap {
        errors.push(format!(
            "{}: forge_writer_cap ({}) exceeds standards/reviewers.toml [budgets] threads ({budget_cap})",
            profile.id, profile.capabilities.forge_writer_cap
        ));
    }
}

fn print_text(profiles: &[AgentProfile], errors: &[String]) {
    for p in profiles {
        println!(
            "{} ({}) | status={:?} | complex={} | simple={} | telemetry={:?} | isolation={:?} | cap={}/{}",
            p.id,
            p.display_name,
            p.status,
            p.models.worker_complex_model,
            p.models.worker_simple_model,
            p.capabilities.telemetry_mode,
            p.capabilities.workspace_isolation,
            p.capabilities.forge_writer_cap,
            p.capabilities.actor_overflow_cap,
        );
    }
    for err in errors {
        eprintln!("error: {err}");
    }
    if errors.is_empty() {
        println!("agents: ok ({} profile(s))", profiles.len());
    }
}
