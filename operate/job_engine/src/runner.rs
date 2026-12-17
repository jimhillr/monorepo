//! Pure job command descriptors and dry-run / live dispatch helpers for
//! deterministic HTTP jobs executed by `operate/jobs`.

use crate::scheduler::{JobDef, RunRecord, Verdict};

/// Supported deterministic commands that run natively inside the Worker
/// (zero shell, zero containers).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommandKind {
    /// Self-check / liveness probe.
    HealthPing,
    /// Prune stale merged GitHub branches (replaces `all-delete-branches.yml`).
    GithubDeleteBranches,
    /// Prune old GitHub Actions caches (replaces `all-prune-actions-storage.yml`).
    GithubPruneCaches,
}

impl CommandKind {
    /// Parses a job's `command` string from `<project>/jobs/<name>.toml`.
    #[must_use]
    pub fn parse(cmd: &str) -> Option<Self> {
        match cmd.trim() {
            "health-ping" => Some(Self::HealthPing),
            "github-delete-branches" => Some(Self::GithubDeleteBranches),
            "github-prune-caches" => Some(Self::GithubPruneCaches),
            _ => None,
        }
    }
}

/// Evaluates a job in dry-run mode (or unknown-command failure) without
/// network I/O.
#[must_use]
pub fn dry_run(def: &JobDef, started_at_ms: i64, ended_at_ms: i64) -> RunRecord {
    match CommandKind::parse(&def.command) {
        Some(kind) => RunRecord {
            job: def.name.clone(),
            started_at_ms,
            ended_at_ms,
            verdict: Verdict::Ok,
            changed: false,
            summary: format!("dry-run ok ({kind:?})"),
        },
        None => RunRecord {
            job: def.name.clone(),
            started_at_ms,
            ended_at_ms,
            verdict: Verdict::Failed,
            changed: false,
            summary: format!("unknown job command `{}`", def.command),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_known_commands_and_rejects_unknown() {
        assert_eq!(
            CommandKind::parse("health-ping"),
            Some(CommandKind::HealthPing)
        );
        assert_eq!(
            CommandKind::parse("github-delete-branches"),
            Some(CommandKind::GithubDeleteBranches)
        );
        assert_eq!(
            CommandKind::parse("github-prune-caches"),
            Some(CommandKind::GithubPruneCaches)
        );
        assert_eq!(CommandKind::parse("shell-script"), None);
    }
}
