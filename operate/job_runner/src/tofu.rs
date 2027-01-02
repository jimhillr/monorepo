//! What an `OpenTofu` step needs besides the checkout: the stack, its state
//! and the credentials it reads the live settings with. The Worker gathers
//! them for one run and hands them to the Container in the ask, never in the
//! image, an input or a log. The weekly drift check
//! ([`crate::infra_drift`]) is the first such step; plan and apply
//! (deploy/docs/issues/deploy-phase-3-tofu-dispatch.md) can use the same ask.

use std::collections::BTreeMap;
use std::fmt;

use serde::{Deserialize, Serialize};

/// The input that names the stack.
pub const STACK: &str = "stack";

/// The repository whose rulesets the `github` stack manages.
pub const REPOSITORY: &str = "jimhillr/monorepo";

/// The most bytes of a stack's state: the state Worker's own limit
/// (`tofu_state/src/backend.rs`).
pub const MAX_STATE: usize = 1_000_000;

/// The variable that carries the state's passphrase, for every stack
/// (`infra/src/synth.rs`).
pub const PASSPHRASE: &str = "TF_VAR_tofu_state_passphrase";

/// A stack under `infra/out/`. A test compares the list with the folder.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stack {
    Auth0,
    Cloudflare,
    Github,
}

impl Stack {
    pub const ALL: [Stack; 3] = [Stack::Auth0, Stack::Cloudflare, Stack::Github];

    #[must_use]
    pub fn named(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|stack| stack.name() == name)
    }

    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Stack::Auth0 => "auth0",
            Stack::Cloudflare => "cloudflare",
            Stack::Github => "github",
        }
    }

    /// The environment variables its provider reads, beside [`PASSPHRASE`]:
    /// what `infra/scripts/tofu.sh` sets on GitHub Actions.
    #[must_use]
    pub fn provider_env(self) -> &'static [&'static str] {
        match self {
            Stack::Auth0 => &["AUTH0_DOMAIN", "AUTH0_CLIENT_ID", "AUTH0_CLIENT_SECRET"],
            Stack::Cloudflare => &["CLOUDFLARE_API_TOKEN", "TF_VAR_cloudflare_account_id"],
            Stack::Github => &["GITHUB_TOKEN"],
        }
    }
}

/// A GitHub ruleset and when it last changed, as GitHub's list gives it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ruleset {
    pub name: String,
    #[serde(default)]
    pub updated_at: String,
}

/// What the Worker adds to an `OpenTofu` step's ask.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TofuAsk {
    /// The stack's state, as `OpenTofu` encrypted it.
    pub state: String,
    /// When the last apply wrote it, RFC 3339 UTC.
    pub written_at: String,
    /// The whole environment `OpenTofu` runs with, secrets included.
    pub env: BTreeMap<String, String>,
    /// The repository's rulesets, for the `github` stack only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rulesets: Option<Vec<Ruleset>>,
    /// Whether people can report a vulnerability privately, for the `github`
    /// stack only: the provider has no resource for the setting, so no plan
    /// shows it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub private_reporting: Option<bool>,
}

// Hand-written so a credential never reaches a log through `{:?}`.
impl fmt::Debug for TofuAsk {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TofuAsk")
            .field("state", &format_args!("{} bytes", self.state.len()))
            .field("written_at", &self.written_at)
            .field("env", &self.env.keys().collect::<Vec<_>>())
            .field("rulesets", &self.rulesets.as_ref().map(Vec::len))
            .field("private_reporting", &self.private_reporting)
            .finish()
    }
}

impl TofuAsk {
    /// Checks it is exactly what `stack` needs: no other variable, so the
    /// ask can't change how `OpenTofu` runs, and none missing or empty.
    ///
    /// # Errors
    ///
    /// Naming what is wrong, never a value.
    pub fn check(&self, stack: Stack) -> Result<(), String> {
        if self.state.is_empty() || self.state.len() > MAX_STATE {
            return Err(format!("the state is {} bytes", self.state.len()));
        }
        let expected = || stack.provider_env().iter().copied().chain([PASSPHRASE]);
        if let Some(name) = self.env.keys().find(|n| !expected().any(|e| e == *n)) {
            return Err(format!("{} takes no {name}", stack.name()));
        }
        if let Some(name) = expected().find(|n| self.env.get(*n).is_none_or(String::is_empty)) {
            return Err(format!("{name} isn't set"));
        }
        if self.rulesets.is_some() != (stack == Stack::Github) {
            return Err("the rulesets go with the github stack, and only with it".to_string());
        }
        if self.private_reporting.is_some() != (stack == Stack::Github) {
            return Err(
                "private reporting goes with the github stack, and only with it".to_string(),
            );
        }
        Ok(())
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// A complete ask for `stack`, each value `<name>-value`.
    pub(crate) fn ask(stack: Stack) -> TofuAsk {
        TofuAsk {
            state: r#"{"encrypted_data":"x"}"#.into(),
            written_at: "2026-12-20T10:00:00Z".into(),
            env: stack
                .provider_env()
                .iter()
                .copied()
                .chain([PASSPHRASE])
                .map(|name| (name.to_string(), format!("{name}-value")))
                .collect(),
            rulesets: (stack == Stack::Github).then(Vec::new),
            private_reporting: (stack == Stack::Github).then_some(true),
        }
    }

    #[test]
    #[expect(
        clippy::disallowed_methods,
        reason = "lists infra/out in the repository"
    )]
    fn every_stack_infra_synthesizes_is_checked() {
        let out = concat!(env!("CARGO_MANIFEST_DIR"), "/../../infra/out");
        let mut found: Vec<String> = std::fs::read_dir(out)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect();
        found.sort();
        assert_eq!(found, Stack::ALL.map(Stack::name));
        for stack in Stack::ALL {
            assert_eq!(Stack::named(stack.name()), Some(stack));
        }
        assert_eq!(Stack::named("../auth0"), None);
    }

    #[test]
    fn the_environment_is_exactly_what_the_stack_needs() {
        for stack in Stack::ALL {
            assert_eq!(ask(stack).check(stack), Ok(()));
            let mut missing = ask(stack);
            missing.env.insert(PASSPHRASE.into(), String::new());
            assert_eq!(missing.check(stack), Err(format!("{PASSPHRASE} isn't set")));
            for extra in ["TF_CLI_ARGS", "TF_CLI_CONFIG_FILE", "HTTPS_PROXY"] {
                let mut more = ask(stack);
                more.env.insert(extra.into(), "x".into());
                assert!(more.check(stack).is_err(), "{extra}");
            }
        }
        assert!(ask(Stack::Auth0).check(Stack::Cloudflare).is_err());
    }

    #[test]
    fn a_missing_state_or_github_setting_is_refused() {
        let mut empty = ask(Stack::Auth0);
        empty.state.clear();
        assert!(empty.check(Stack::Auth0).is_err());
        let mut blind = ask(Stack::Github);
        blind.rulesets = None;
        assert!(blind.check(Stack::Github).is_err());
        let mut unread = ask(Stack::Github);
        unread.private_reporting = None;
        assert!(unread.check(Stack::Github).is_err());
    }

    #[test]
    fn debug_shows_names_and_sizes_only() {
        let shown = format!("{:?}", ask(Stack::Auth0));
        assert!(shown.contains("AUTH0_CLIENT_SECRET"), "{shown}");
        assert!(!shown.contains("-value"), "{shown}");
        assert!(!shown.contains("encrypted_data"), "{shown}");
    }
}
