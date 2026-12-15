//! `chores deploy-envs`: the GitHub environment each project's deploy job
//! runs in, so it holds only its own Cloudflare deploy token (iam decision
//! 0002).
//!
//! A project with an active deploy token in `infra/docs/secrets.toml`
//! deploys from its own `deploy-<project>` environment, which holds that
//! token and nothing else. Any other project deploys from `production`,
//! which holds the shared token, until every project has its own and the
//! shared one is retired (`iam/issues/deploy-token-retire-shared.md`).
//!
//! The mapping comes from `infra/docs/secrets.toml` on the commit the run
//! deploys, never from the project's own files: a change to it is a
//! credential change that only Jim approves, while a product PR may be
//! approved by the reviewer bot.

use std::collections::BTreeMap;
use std::path::Path;

use anyhow::{Context, Result};
use serde::Deserialize;

/// Where the shared deploy token is, for projects without their own.
pub const SHARED: &str = "production";

/// The declarations file, relative to the repository root.
pub const DECLARATIONS: &str = "infra/docs/secrets.toml";

#[derive(Debug, clap::Args)]
pub struct Args {
    /// The project folders the run deploys, as the JSON array the plan job
    /// lists (`["cookbook/cloudflare", "pane/cloudflare"]`).
    #[arg(long)]
    pub projects: String,
}

#[derive(Debug, Default, Deserialize)]
struct Declarations {
    #[serde(default)]
    credential: Vec<Credential>,
}

/// The fields of a credential this reads; the infra project checks the rest.
#[derive(Debug, Deserialize)]
struct Credential {
    #[serde(default)]
    mint: String,
    #[serde(default)]
    project: Option<String>,
    #[serde(default)]
    targets: Vec<String>,
    #[serde(default)]
    active: bool,
}

/// Each project folder's deploy environment, from the declarations text.
pub fn environments(declarations: &str, projects: &[String]) -> Result<BTreeMap<String, String>> {
    let d: Declarations = toml::from_str(declarations).context("parsing the declarations")?;
    let own: BTreeMap<&str, &str> = d
        .credential
        .iter()
        .filter(|c| c.active && c.mint == "cloudflare-token")
        .filter_map(|c| Some((c.project.as_deref()?, c.targets.first()?.as_str())))
        .collect();
    Ok(projects
        .iter()
        .map(|p| {
            let top = p.split('/').next().unwrap_or(p);
            let env = own.get(top).copied().unwrap_or(SHARED);
            (p.clone(), env.to_string())
        })
        .collect())
}

/// Print the mapping as one JSON object.
pub fn run(root: &Path, args: &Args) -> Result<()> {
    let path = root.join(DECLARATIONS);
    let text =
        std::fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?;
    let projects: Vec<String> =
        serde_json::from_str(&args.projects).context("--projects is a JSON array")?;
    println!(
        "{}",
        serde_json::to_string(&environments(&text, &projects)?)?
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEXT: &str = r#"
[[credential]]
id = "cloudflare-deploy"
targets = ["production", "infra"]

[[credential]]
id = "cloudflare-deploy-cookbook"
mint = "cloudflare-token"
project = "cookbook"
targets = ["deploy-cookbook"]
active = true

[[credential]]
id = "sparkhill-authz-key"
mint = "authz-key"
project = "sparkhill"
targets = ["production"]
active = true

[[credential]]
id = "cloudflare-deploy-pane"
mint = "cloudflare-token"
project = "pane"
targets = ["deploy-pane"]
active = false
"#;

    fn map(projects: &[&str]) -> Result<BTreeMap<String, String>> {
        let projects: Vec<String> = projects.iter().map(ToString::to_string).collect();
        environments(TEXT, &projects)
    }

    #[test]
    fn an_active_project_token_gives_every_folder_of_it_its_own_environment() -> Result<()> {
        let m = map(&["cookbook/cloudflare", "cookbook/manage_worker"])?;
        assert_eq!(m["cookbook/cloudflare"], "deploy-cookbook");
        assert_eq!(m["cookbook/manage_worker"], "deploy-cookbook");
        Ok(())
    }

    #[test]
    fn an_inactive_or_missing_token_keeps_the_shared_one() -> Result<()> {
        let m = map(&["pane/cloudflare", "telemetry", "sparkhill/cloudflare"])?;
        assert_eq!(m["pane/cloudflare"], SHARED);
        assert_eq!(
            m["sparkhill/cloudflare"], SHARED,
            "an authz key is no deploy token"
        );
        assert_eq!(m["telemetry"], SHARED);
        Ok(())
    }

    #[test]
    fn a_folder_named_like_a_project_is_not_that_project() -> Result<()> {
        let m = map(&["cookbook_extra/web"])?;
        assert_eq!(m["cookbook_extra/web"], SHARED);
        Ok(())
    }

    #[test]
    fn the_committed_declarations_parse() -> Result<()> {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let text = std::fs::read_to_string(root.join(DECLARATIONS))?;
        let m = environments(&text, &["sponsor".to_string()])?;
        assert!(m["sponsor"] == SHARED || m["sponsor"] == "deploy-sponsor");
        Ok(())
    }
}
