//! The `infra mint` subcommands, for the Infra Mint workflow.

use super::{Minter, Settings, copy, io, missing_bootstrap, summary, to_remake};
use crate::declared::{DEFAULT_PATH, Declarations};
use anyhow::Context;
use clap::Subcommand;
use std::io::Write;
use std::path::{Path, PathBuf};

#[derive(Subcommand)]
pub enum MintCommand {
    /// Exit 3, naming what is missing, if the bootstrap credentials aren't
    /// set.
    Ready,
    /// Print what a run would remake beyond what is missing: the
    /// credentials whose generation went up since --before. Needs nothing
    /// secret.
    Due {
        #[arg(long, default_value = DEFAULT_PATH)]
        secrets: PathBuf,
        /// The declarations before the merged commit; absent or empty means
        /// none.
        #[arg(long)]
        before: Option<PathBuf>,
        /// The quarterly scheduled run: every quarterly credential is due.
        #[arg(long)]
        scheduled: bool,
    },
    /// Make what the declarations say is due.
    Run {
        #[arg(long, default_value = DEFAULT_PATH)]
        secrets: PathBuf,
        /// The declarations before the merged commit; absent or empty means
        /// none.
        #[arg(long)]
        before: Option<PathBuf>,
        /// The quarterly scheduled run: remake every quarterly credential.
        #[arg(long)]
        scheduled: bool,
    },
}

fn env(name: &str) -> Option<String> {
    std::env::var(name).ok()
}

/// The declarations at `path`, or none when it is missing or empty (the
/// first commit that adds the file). Today's rules aren't applied: the
/// old file only supplies generations, and a commit that changes a rule
/// changes the file with it (run 49565104980 failed on that).
fn before(path: Option<&Path>) -> anyhow::Result<Option<Declarations>> {
    let Some(path) = path else { return Ok(None) };
    match std::fs::read_to_string(path) {
        Ok(text) if text.trim().is_empty() => Ok(None),
        Ok(text) => Declarations::parse_unchecked(&text)
            .map(Some)
            .with_context(|| format!("in {}", path.display())),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e).with_context(|| format!("reading {}", path.display())),
    }
}

fn append(var: &str, text: &str) -> anyhow::Result<()> {
    let Some(path) = env(var).filter(|p| !p.is_empty()) else {
        return Ok(());
    };
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
        .with_context(|| format!("opening {var}"))?;
    file.write_all(text.as_bytes())?;
    Ok(())
}

/// Run a subcommand; answers the process exit code.
pub fn run(command: MintCommand) -> anyhow::Result<i32> {
    match command {
        MintCommand::Ready => Ok(ready()),
        MintCommand::Due {
            secrets,
            before: old,
            scheduled,
        } => {
            let declared = Declarations::load(&secrets)?;
            for id in to_remake(&declared, before(old.as_deref())?.as_ref(), scheduled)? {
                println!("{id}");
            }
            Ok(0)
        }
        MintCommand::Run {
            secrets,
            before: old,
            scheduled,
        } => mint(&secrets, old.as_deref(), scheduled),
    }
}

/// `infra mint ready`: 0, or 3 naming what is missing.
fn ready() -> i32 {
    let missing = missing_bootstrap(&env);
    if missing.is_empty() {
        return 0;
    }
    println!(
        "infra mint: the bootstrap credentials are not set up yet; missing: {}",
        missing.join(" ")
    );
    println!(
        "  (standards/docs/runbooks/infra-credentials-environment.md and github-app-infra.md)"
    );
    3
}

/// `infra mint run`.
fn mint(secrets: &Path, old: Option<&Path>, scheduled: bool) -> anyhow::Result<i32> {
    let missing = missing_bootstrap(&env);
    if !missing.is_empty() {
        eprintln!(
            "infra mint: missing bootstrap credentials: {}",
            missing.join(" ")
        );
        return Ok(3);
    }
    let declared = Declarations::load(secrets)?;
    let remake = to_remake(&declared, before(old)?.as_ref(), scheduled)?;
    let mut http = io::Ureq::new();
    let mut store = io::Gh {
        repository: env("GITHUB_REPOSITORY").unwrap_or_default(),
    };
    let mut log = std::io::stdout();
    let mut settings = Settings::from_env(&env);
    settings.copies = copy::values(&declared, &env);
    let outcome = Minter::new(&mut http, &mut store, &mut io::Keytool, &mut log, settings)
        .run(&declared, remake)?;
    append("GITHUB_STEP_SUMMARY", &summary(&outcome))?;
    append(
        "GITHUB_OUTPUT",
        &format!(
            "deploy={}\nrerun_infra={}\nprojects={}\n",
            outcome.redeploy_state,
            outcome.rerun_infra,
            outcome.redeploy_projects.join(" ")
        ),
    )?;
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::before;
    use std::io::Write;

    /// The file before PR 1656 held Email Sending at zone scope, which
    /// today's rules refuse; `--before` still reads its generations.
    #[test]
    fn an_older_file_that_breaks_a_newer_rule_still_loads() -> anyhow::Result<()> {
        let now = std::fs::read_to_string(crate::declared::DEFAULT_PATH)?;
        let old = now.replacen(
            "account = [\"Email Sending Write\"]\n",
            "zone = [\"Email Sending Write\"]\n",
            1,
        );
        assert_ne!(old, now);
        assert!(crate::declared::Declarations::parse(&old).is_err());
        let mut file = tempfile::NamedTempFile::new()?;
        file.write_all(old.as_bytes())?;
        let loaded = before(Some(file.path()))?;
        assert!(loaded.is_some_and(|d| d.get("auth0-email-smtp").is_some()));
        Ok(())
    }

    /// The file before the commit that retired a kind still loads, without
    /// the credential of that kind.
    #[test]
    fn an_older_file_with_a_retired_kind_still_loads() -> anyhow::Result<()> {
        let old = std::fs::read_to_string(crate::declared::DEFAULT_PATH)?.replacen(
            "id = \"state-read-password\"\nmint = \"password\"",
            "id = \"state-read-password\"\nmint = \"auth0-flow-connection\"",
            1,
        );
        assert!(crate::declared::Declarations::parse(&old).is_err());
        let mut file = tempfile::NamedTempFile::new()?;
        file.write_all(old.as_bytes())?;
        let loaded = before(Some(file.path()))?.unwrap_or_default();
        assert!(loaded.get("auth0-email-smtp").is_some());
        assert!(loaded.get("state-read-password").is_none());
        Ok(())
    }
}
