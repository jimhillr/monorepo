//! Pure job command descriptors and dry-run / live dispatch helpers for
//! deterministic HTTP jobs executed by `operate/jobs`.

use crate::scheduler::{JobDef, RunRecord, Verdict};

/// Supported deterministic commands that run natively inside the Worker
/// (zero shell, zero containers, zero forge write credentials).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommandKind {
    /// Self-check / liveness probe.
    HealthPing,
    /// Daily Cloudflare free-tier usage check (`standards/jobs/free-tier-usage.toml`).
    FreeTierUsage,
    /// Daily read-only vendor billing audit (`standards/jobs/billing-check.toml`).
    BillingCheck,
    /// Weekly Cloudflare public-surfaces inventory and audit (`standards/jobs/public-surfaces.toml`).
    PublicSurfaces,
    /// Weekly Cloudflare Pages temporary deployment retirement (`standards/jobs/retire-resources.toml`).
    RetireResources,
    /// Daily OSV dependency vulnerability audit (`standards/jobs/dependency-audit.toml`).
    DependencyAudit,
}

impl CommandKind {
    /// Parses a job's `command` string from `<project>/jobs/<name>.toml`.
    #[must_use]
    pub fn parse(cmd: &str) -> Option<Self> {
        match cmd.trim() {
            "health-ping" => Some(Self::HealthPing),
            "free-tier-usage" => Some(Self::FreeTierUsage),
            "billing-check" => Some(Self::BillingCheck),
            "public-surfaces" => Some(Self::PublicSurfaces),
            "retire-resources" => Some(Self::RetireResources),
            "dependency-audit" => Some(Self::DependencyAudit),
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
            CommandKind::parse("free-tier-usage"),
            Some(CommandKind::FreeTierUsage)
        );
        assert_eq!(
            CommandKind::parse("billing-check"),
            Some(CommandKind::BillingCheck)
        );
        assert_eq!(
            CommandKind::parse("public-surfaces"),
            Some(CommandKind::PublicSurfaces)
        );
        assert_eq!(
            CommandKind::parse("retire-resources"),
            Some(CommandKind::RetireResources)
        );
        assert_eq!(
            CommandKind::parse("dependency-audit"),
            Some(CommandKind::DependencyAudit)
        );
        assert_eq!(CommandKind::parse("shell-script"), None);
    }
}
