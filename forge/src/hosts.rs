//! `hosts.toml`: the git hosts the conformance suite runs against.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Hosts {
    #[serde(default)]
    pub host: Vec<HostConfig>,
}

/// One host. Only `kind = "gitlab"` has an adapter so far; GitHub and
/// Forgejo come in phases 2 and 3 of the roadmap.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HostConfig {
    pub name: String,
    pub kind: String,
    pub api: String,
    pub web: String,
    pub project: String,
    #[serde(default = "default_main")]
    pub main: String,
    /// The environment variable holding the agent's token. Never the value.
    pub token_env: String,
    /// The only accounts that may push or merge main.
    pub owners: Vec<String>,
    /// Merge service accounts that may also hold Maintain: they merge
    /// approved changes but never approve (forge decision 0005).
    #[serde(default)]
    pub mergers: Vec<String>,
    /// The CI file the host must run, relative to the hosts file.
    pub expected_ci: PathBuf,
    #[serde(default = "default_max_writes")]
    pub max_writes: u32,
    /// A standing change the owner approved once, for case 5's positive
    /// check. The suite only starts new pipelines on it: it never pushes to
    /// its branch (that voids the approval) and never closes it.
    #[serde(default)]
    pub gate_standing_change: Option<u64>,
}

fn default_main() -> String {
    "main".into()
}

fn default_max_writes() -> u32 {
    40
}

impl Hosts {
    pub fn parse(text: &str) -> Result<Self> {
        let hosts: Self = toml::from_str(text)?;
        for h in &hosts.host {
            if h.owners.is_empty() {
                bail!("host {}: owners is empty", h.name);
            }
            if h.max_writes == 0 || h.max_writes > 150 {
                bail!(
                    "host {}: max_writes must be 1 to 150 (the hourly write budget)",
                    h.name
                );
            }
        }
        Ok(hosts)
    }

    pub fn load(path: &Path) -> Result<Self> {
        let text =
            std::fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
        Self::parse(&text).with_context(|| format!("parsing {}", path.display()))
    }

    pub fn get(&self, name: &str) -> Result<&HostConfig> {
        self.host.iter().find(|h| h.name == name).with_context(|| {
            let names: Vec<&str> = self.host.iter().map(|h| h.name.as_str()).collect();
            format!("no host {name} in hosts.toml (have: {})", names.join(", "))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_the_shipped_hosts_file() {
        let hosts = Hosts::parse(include_str!("../hosts.toml")).unwrap();
        let h = hosts.get("gitlab-monorepo").unwrap();
        assert_eq!(h.kind, "gitlab");
        assert_eq!(h.owners, vec!["jim.hill.r"]);
        assert!(hosts.get("gitlab-sandbox").is_err());
        assert!(h.max_writes <= 150);
        assert!(hosts.get("nope").is_err());
    }

    #[test]
    fn refuses_a_budget_over_the_hourly_cap() {
        let text = r#"
[[host]]
name = "x"
kind = "gitlab"
api = "a"
web = "w"
project = "p"
token_env = "T"
owners = ["jim"]
expected_ci = "c"
max_writes = 151
"#;
        assert!(Hosts::parse(text).is_err());
    }
}
