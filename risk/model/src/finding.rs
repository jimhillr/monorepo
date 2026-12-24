//! One problem the check found.

use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Code {
    /// No `docs/threat.toml`.
    Thr001,
    /// The file doesn't parse, or has an unknown field, a bad value or
    /// a file in the wrong place. An error even without `--strict`: the rest
    /// of the model isn't checked, here or in the scans that read it.
    Thr002,
    /// A surface serves non-public data publicly, or its previews don't
    /// match its access.
    Thr003,
    /// Drift: the project's files show a surface, secret, sign-in or risky
    /// construct the file doesn't account for.
    Thr004,
    /// A secret with no scope or setting, or a workflow passing a secret
    /// the project doesn't list.
    Thr005,
    /// `[auth]` breaks the sign-in rules.
    Thr006,
    /// A public web surface without the security headers.
    Thr007,
    /// A reachable surface with no threat, or a threat with no mitigation.
    Thr008,
    /// `reviewed` is old. Always a warning, even with `--strict`.
    Thr009,
    /// A reachable `worker` or `api` surface lists no endpoints.
    Thr010,
    /// An endpoint serves non-public data with `access = "public"`.
    Thr011,
    /// A host the IaC makes public (a `wrangler.toml` or an `infra` stack)
    /// that no surface claims.
    Thr012,
    /// A Worker `wrangler.toml` that leaves `workers_dev` or `preview_urls`
    /// to Cloudflare's open defaults.
    Thr013,
    /// `security.txt` (RFC 9116) is malformed, expired, points off our own
    /// domains, or a site's deploy won't pick up a change to it.
    Thr014,
    /// A threat ID, surface, secret or endpoint listed twice in one risk
    /// model. An error even without `--strict`: two changes picked one ID.
    Thr015,
}

impl Code {
    pub fn as_str(self) -> &'static str {
        match self {
            Code::Thr001 => "THR-001",
            Code::Thr002 => "THR-002",
            Code::Thr003 => "THR-003",
            Code::Thr004 => "THR-004",
            Code::Thr005 => "THR-005",
            Code::Thr006 => "THR-006",
            Code::Thr007 => "THR-007",
            Code::Thr008 => "THR-008",
            Code::Thr009 => "THR-009",
            Code::Thr010 => "THR-010",
            Code::Thr011 => "THR-011",
            Code::Thr012 => "THR-012",
            Code::Thr013 => "THR-013",
            Code::Thr014 => "THR-014",
            Code::Thr015 => "THR-015",
        }
    }

    /// Whether `--strict` (phase 4) turns this into a failure.
    pub fn can_fail(self) -> bool {
        self != Code::Thr009
    }

    /// Whether this fails the check without `--strict`.
    #[must_use]
    pub fn always_fails(self) -> bool {
        matches!(self, Code::Thr002 | Code::Thr015)
    }
}

/// Printed as `warning[THR-003] pane/docs/threat.toml: ...`, or `error` for a
/// code that always fails.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub code: Code,
    /// Repo-relative path of the file the finding is about.
    pub path: String,
    pub message: String,
}

impl fmt::Display for Finding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let level = if self.code.always_fails() {
            "error"
        } else {
            "warning"
        };
        write!(
            f,
            "{level}[{}] {}: {}",
            self.code.as_str(),
            self.path,
            self.message
        )
    }
}

#[cfg(test)]
mod tests {
    use super::{Code, Finding};

    fn shown(code: Code) -> String {
        Finding {
            code,
            path: "app/docs/threat.toml".to_string(),
            message: "x".to_string(),
        }
        .to_string()
    }

    #[test]
    fn test_an_unreadable_file_or_a_repeated_id_always_fails() {
        for (code, level) in [
            (Code::Thr001, "warning"),
            (Code::Thr002, "error"),
            (Code::Thr003, "warning"),
            (Code::Thr009, "warning"),
            (Code::Thr015, "error"),
        ] {
            assert_eq!(code.always_fails(), level == "error", "{}", code.as_str());
            assert!(shown(code).starts_with(&format!("{level}[{}]", code.as_str())));
        }
    }
}
