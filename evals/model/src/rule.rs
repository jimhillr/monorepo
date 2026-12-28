//! The rules a `rule` eval may name: an allow-list in code, never a command
//! (standards/docs/evals.md, "Rule evals"). `evals_cli` runs each one.

use serde::{Deserialize, Serialize};

/// A rule about the repo itself, checked every day on `main` as it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Rule {
    /// Every database a `wrangler.toml` names has a row with a recovery
    /// tier in reliability/docs/backups/inventory.md.
    BackupInventory,
    /// Every new commit on `main` names its pull request, who approved it
    /// and when, and the review roles that counted, and is signed.
    LandingRecord,
}

impl Rule {
    pub fn name(self) -> &'static str {
        match self {
            Rule::BackupInventory => "backup-inventory",
            Rule::LandingRecord => "landing-record",
        }
    }

    /// Whether the rule reads only the repo's files, so `evals check` can
    /// run it on a change before it lands (EVL-010).
    pub fn reads_only_files(self) -> bool {
        match self {
            Rule::BackupInventory => true,
            Rule::LandingRecord => false,
        }
    }
}
