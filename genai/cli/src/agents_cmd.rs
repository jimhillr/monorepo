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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_git::write;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    const CLAUDE: &str = include_str!("../../agents/claude.toml");

    /// A root with a valid `good` profile (whose docs are missing), a broken
    /// `bad` profile, a non-TOML file and a reviewers budget of `threads`.
    fn fixture_root(threads: usize) -> Result<tempfile::TempDir, std::io::Error> {
        let dir = tempfile::tempdir()?;
        let good = CLAUDE.replace("id = \"claude\"", "id = \"good\"");
        write(dir.path(), "genai/agents/good.toml", &good);
        write(dir.path(), "genai/agents/bad.toml", "id = \"bad\"\n");
        write(dir.path(), "genai/agents/README.md", "# not a profile\n");
        write(
            dir.path(),
            "standards/reviewers.toml",
            &format!("[budgets]\nthreads = {threads}\n"),
        );
        Ok(dir)
    }

    fn args(check: bool, agent: Option<&str>, json: bool) -> Args {
        Args {
            check,
            agent: agent.map(str::to_string),
            json,
        }
    }

    #[test]
    fn loads_every_profile_and_reports_broken_ones() -> TestResult {
        let root = fixture_root(5)?;
        let (profiles, errors) = load_profiles(root.path(), None)?;
        assert_eq!(profiles.len(), 1);
        assert_eq!(profiles[0].id, "good");
        assert_eq!(errors.len(), 1);
        assert!(errors[0].contains("bad.toml"), "{errors:?}");
        Ok(())
    }

    #[test]
    fn agent_filter_keeps_one_profile_or_fails_for_unknown_ids() -> TestResult {
        let root = fixture_root(5)?;
        let (profiles, errors) = load_profiles(root.path(), Some("good"))?;
        assert_eq!(profiles.len(), 1);
        assert_eq!(errors, Vec::<String>::new());
        let err = load_profiles(root.path(), Some("nope"))
            .err()
            .ok_or("unknown agent should fail")?;
        assert!(err.to_string().contains("\"nope\""), "{err}");
        Ok(())
    }

    #[test]
    fn single_profile_loads_by_id_and_fails_when_missing() -> TestResult {
        let root = fixture_root(5)?;
        assert_eq!(load_single_profile(root.path(), "good")?.id, "good");
        assert!(load_single_profile(root.path(), "missing").is_err());
        let err = load_single_profile(root.path(), "bad")
            .err()
            .ok_or("bad profile should fail")?;
        assert!(err.to_string().contains("bad.toml"), "{err}");
        Ok(())
    }

    #[test]
    fn check_flags_missing_docs_and_a_cap_over_the_budget() -> TestResult {
        let root = fixture_root(3)?;
        let profile = load_single_profile(root.path(), "good")?;
        let mut errors = Vec::new();
        check_profile_paths(
            root.path(),
            &profile,
            reviewers_thread_budget(root.path())?,
            &mut errors,
        );
        assert_eq!(errors.len(), 3, "{errors:?}");
        assert!(errors[0].contains("adapter_doc"));
        assert!(errors[1].contains("startup_skill"));
        assert!(errors[2].contains("forge_writer_cap (5) exceeds"));
        Ok(())
    }

    #[test]
    fn check_passes_when_docs_exist_and_cap_fits() -> TestResult {
        let root = fixture_root(5)?;
        let profile = load_single_profile(root.path(), "good")?;
        write(root.path(), &profile.adapter_doc, "doc\n");
        write(root.path(), &profile.startup_skill, "skill\n");
        let code = run(root.path(), &args(true, Some("good"), false))?;
        assert_eq!(code, ExitCode::SUCCESS);
        Ok(())
    }

    #[test]
    fn run_fails_when_any_profile_is_broken() -> TestResult {
        let root = fixture_root(5)?;
        assert_eq!(
            run(root.path(), &args(false, None, true))?,
            ExitCode::FAILURE
        );
        assert_eq!(
            run(root.path(), &args(true, None, false))?,
            ExitCode::FAILURE
        );
        Ok(())
    }

    #[test]
    fn check_needs_a_readable_reviewers_budget() -> TestResult {
        let root = fixture_root(5)?;
        write(root.path(), "standards/reviewers.toml", "[budgets]\n");
        assert!(run(root.path(), &args(true, Some("good"), false)).is_err());
        Ok(())
    }
}
